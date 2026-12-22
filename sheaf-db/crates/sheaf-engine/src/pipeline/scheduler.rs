// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
//! The static arena and the one way pipeline driver.
//!
//! The driver runs the five stages in order on each tick: ingress, route,
//! domain, wal, egress. Every ring is single producer and single consumer, so
//! an item only moves forward. The domain engine is the only writer of domain
//! state.

use std::collections::VecDeque;

use crate::pipeline::metrics::{Metrics, STAGE_COUNT};
use crate::pipeline::ring::Ring;
use crate::pipeline::stages::{
    stage_domain, stage_egress, stage_ingress, stage_route, stage_wal, DomainEngine, EgressPacer,
    ManifestLedger, Stage, WalBatch,
};
use crate::pipeline::work_item::WorkItem;

/// A span of bytes inside the static arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Byte offset from the arena start.
    pub offset: u32,
    /// Byte length.
    pub len: u16,
}

/// A fixed backing buffer. The arena allocates once at startup and never
/// grows. A write that does not fit returns `None`, so there is no silent
/// fallback to the heap.
pub struct Arena {
    backing: Box<[u8]>,
    cursor: usize,
    heap_growths: u64,
}

impl Arena {
    /// Allocate the backing store once.
    pub fn new(bytes: usize) -> Self {
        Self { backing: vec![0u8; bytes].into_boxed_slice(), cursor: 0, heap_growths: 0 }
    }

    /// The fixed capacity in bytes.
    pub fn capacity(&self) -> usize {
        self.backing.len()
    }

    /// The number of bytes handed out.
    pub fn used(&self) -> usize {
        self.cursor
    }

    /// The number of times the arena had to grow on the heap. It is always
    /// zero because the arena never grows.
    pub fn allocations(&self) -> u64 {
        self.heap_growths
    }

    /// Copy bytes into the arena and return their span, or `None` when the
    /// arena is full.
    pub fn write(&mut self, bytes: &[u8]) -> Option<Span> {
        let end = self.cursor.checked_add(bytes.len())?;
        if end > self.backing.len() || bytes.len() > u16::MAX as usize {
            return None;
        }
        let offset = self.cursor;
        self.backing[offset..end].copy_from_slice(bytes);
        self.cursor = end;
        Some(Span { offset: offset as u32, len: bytes.len() as u16 })
    }

    /// Borrow a span written earlier.
    pub fn span(&self, offset: u32, len: u16) -> &[u8] {
        let start = offset as usize;
        let end = start + len as usize;
        &self.backing[start..end]
    }

    /// Reserve a 64 byte aligned block and return its offset.
    pub fn reserve_block(&mut self, bytes: usize) -> Option<usize> {
        let start = (self.cursor + 63) & !63;
        let end = start.checked_add(bytes)?;
        if end > self.backing.len() {
            return None;
        }
        self.cursor = end;
        Some(start)
    }

    /// Copy a span into a block. The source and the destination are both in
    /// the arena. Return false when either range is out of bounds.
    pub fn copy_within_block(&mut self, destination: usize, source: u32, len: u16) -> bool {
        let start = source as usize;
        let end = start + len as usize;
        let destination_end = destination + len as usize;
        if end > self.backing.len() || destination_end > self.backing.len() {
            return false;
        }
        self.backing.copy_within(start..end, destination);
        true
    }
}

/// Sizes for one pipeline.
#[derive(Clone, Copy, Debug)]
pub struct PipelineConfig {
    /// Ring capacity. It must be a power of two.
    pub ring_capacity: usize,
    /// Static arena size in bytes.
    pub arena_bytes: usize,
    /// Maximum queued ingress items.
    pub ingress_capacity: usize,
    /// Maximum egress items kept after a run.
    pub egress_capacity: usize,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self { ring_capacity: 1024, arena_bytes: 1 << 20, ingress_capacity: 4096, egress_capacity: 8192 }
    }
}

/// The five stage assembly line.
pub struct Pipeline<E> {
    engine: E,
    ingress: VecDeque<WorkItem>,
    r01: Ring<WorkItem>,
    r12: Ring<WorkItem>,
    r23: Ring<WorkItem>,
    r34: Ring<WorkItem>,
    r24: Ring<WorkItem>,
    r04: Ring<WorkItem>,
    ledger: ManifestLedger,
    arena: Arena,
    metrics: Metrics,
    egress: Vec<WorkItem>,
    wal_batch: WalBatch,
    wal_backlog: VecDeque<WorkItem>,
    egress_backlog: VecDeque<WorkItem>,
    commit_backlog: VecDeque<WorkItem>,
    pacer: EgressPacer,
    ticks: u64,
}

impl<E: DomainEngine> Pipeline<E> {
    /// Build a pipeline with the given engine and sizes.
    pub fn new(engine: E, config: PipelineConfig) -> Self {
        let capacity = config.ring_capacity;
        assert!(capacity > 0 && capacity.is_power_of_two(), "ring capacity must be a nonzero power of two");
        Self {
            engine,
            ingress: VecDeque::with_capacity(config.ingress_capacity),
            r01: Ring::with_capacity(capacity),
            r12: Ring::with_capacity(capacity),
            r23: Ring::with_capacity(capacity),
            r34: Ring::with_capacity(capacity),
            r24: Ring::with_capacity(capacity),
            r04: Ring::with_capacity(capacity),
            ledger: ManifestLedger::new(),
            arena: Arena::new(config.arena_bytes),
            metrics: Metrics::new(),
            egress: Vec::with_capacity(config.egress_capacity),
            wal_batch: WalBatch::new(),
            wal_backlog: VecDeque::with_capacity(capacity),
            egress_backlog: VecDeque::with_capacity(capacity),
            commit_backlog: VecDeque::with_capacity(capacity),
            pacer: EgressPacer::new(capacity as u64),
            ticks: 0,
        }
    }

    /// Queue one item. Return it back when the ingress queue is full.
    pub fn submit(&mut self, item: WorkItem) -> Result<(), WorkItem> {
        if self.ingress.len() >= self.ingress.capacity() {
            return Err(item);
        }
        self.ingress.push_back(item);
        Ok(())
    }

    /// Copy a payload into the static arena and return its span.
    pub fn write_payload(&mut self, bytes: &[u8]) -> Option<Span> {
        self.arena.write(bytes)
    }

    /// Run every stage until the ingress queue and every ring are empty.
    /// Return the egress items of this run.
    pub fn run(&mut self) -> &[WorkItem] {
        self.egress.clear();
        loop {
            stage_ingress(&mut self.ingress, &mut self.ledger, &self.r01, &self.r04, &self.arena, &self.metrics);
            stage_route(&self.r01, &self.r12, &self.arena, &self.metrics);
            stage_domain(
                &self.r12,
                &mut self.engine,
                &mut self.arena,
                &self.r23,
                &self.r24,
                &mut self.wal_backlog,
                &mut self.egress_backlog,
                &self.metrics,
            );
            stage_wal(&self.r23, &self.r34, &mut self.commit_backlog, &mut self.wal_batch, &mut self.arena, &self.metrics);
            stage_egress(&self.r24, &self.r34, &self.r04, &mut self.egress, &mut self.pacer, &self.metrics);
            self.ticks += 1;
            if self.ingress.is_empty()
                && self.r01.is_empty()
                && self.r12.is_empty()
                && self.r23.is_empty()
                && self.r34.is_empty()
                && self.r24.is_empty()
                && self.r04.is_empty()
                && self.wal_backlog.is_empty()
                && self.egress_backlog.is_empty()
            {
                break;
            }
            assert!(self.ticks < 1_000_000, "pipeline did not quiesce");
        }
        &self.egress
    }

    /// The domain engine.
    pub fn engine(&self) -> &E {
        &self.engine
    }

    /// The mutable domain engine.
    pub fn engine_mut(&mut self) -> &mut E {
        &mut self.engine
    }

    /// The static arena.
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    /// The metrics.
    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }

    /// The manifest ledger.
    pub fn ledger(&self) -> &ManifestLedger {
        &self.ledger
    }

    /// The number of driver ticks in the last run.
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Print a metrics summary. This allocates, so call it after the run.
    pub fn print_metrics(&self) {
        let names: [&str; STAGE_COUNT] = Stage::ALL.map(Stage::name);
        print!("{}", self.metrics.summary(&names));
    }
}
