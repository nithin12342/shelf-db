// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
//! The five assembly line stages and the manifest ledger.
//!
//! Stage 0 is ingress and the manifest ledger. Stage 1 is route and dispatch.
//! Stage 2 is the single writer domain engine. Stage 3 is the write ahead log
//! batcher. Stage 4 is emit and the egress pacer. Items move forward only.

use std::collections::VecDeque;
use std::sync::atomic::Ordering;
use std::time::Instant;

use crate::pipeline::metrics::{current_core_id, Metrics, STAGE_COUNT};
use crate::pipeline::ring::Ring;
use crate::pipeline::scheduler::Arena;
use crate::pipeline::work_item::{
    crc32, fnv1a32, fnv1a32_update, Manifest, WorkItem, FLAG_FINGERPRINT_CHECK, FLAG_LEDGERED,
    OP_COMMIT, OP_END, OP_INSERT, OP_READ, OP_ROW, OP_STATE_FRESH, OP_WAL,
};

/// A write ahead log block is one 4096 byte page.
pub const WAL_BLOCK_BYTES: usize = 4096;

/// The five pipeline stages.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Stage 0. Ingress and manifest ledger.
    Ingress = 0,
    /// Stage 1. Route and dispatch.
    Route = 1,
    /// Stage 2. Single writer domain engine.
    Domain = 2,
    /// Stage 3. Write ahead log batcher.
    Wal = 3,
    /// Stage 4. Emit and egress pacer.
    Egress = 4,
}

impl Stage {
    /// Every stage in pipeline order.
    pub const ALL: [Stage; STAGE_COUNT] = [Stage::Ingress, Stage::Route, Stage::Domain, Stage::Wal, Stage::Egress];

    /// The stage index.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The stage name.
    pub fn name(self) -> &'static str {
        match self {
            Stage::Ingress => "stage0-ingress",
            Stage::Route => "stage1-route",
            Stage::Domain => "stage2-domain",
            Stage::Wal => "stage3-wal",
            Stage::Egress => "stage4-egress",
        }
    }
}

/// The ingress fingerprint ledger. It is the single source of the current
/// program fingerprint, so a fresh read short circuits before storage.
pub struct ManifestLedger {
    manifest: Manifest,
}

impl ManifestLedger {
    /// An empty ledger.
    pub fn new() -> Self {
        let mut manifest = Manifest::default();
        manifest.state_fingerprint = crate::pipeline::work_item::Fnv1a32::OFFSET;
        Self { manifest }
    }

    /// The current state fingerprint.
    pub fn fingerprint(&self) -> u32 {
        self.manifest.state_fingerprint
    }

    /// Fold one statement into the ledger.
    pub fn fold(&mut self, bytes: &[u8], sequence: u32) {
        self.manifest.state_fingerprint = fnv1a32_update(self.manifest.state_fingerprint, bytes);
        self.manifest.base_sequence = sequence as u64;
        self.manifest.expected_payload_bytes = self.manifest.expected_payload_bytes.wrapping_add(bytes.len() as u32);
        self.manifest.burst_frame_count = self.manifest.burst_frame_count.saturating_add(1);
        self.manifest.manifest_crc32 = crc32(bytes, self.manifest.manifest_crc32);
    }

    /// True when the client fingerprint equals the ledger fingerprint.
    pub fn is_fresh(&self, fingerprint: u32) -> bool {
        fingerprint == self.manifest.state_fingerprint
    }

    /// A copy of the manifest.
    pub fn manifest(&self) -> Manifest {
        self.manifest
    }
}

impl Default for ManifestLedger {
    fn default() -> Self {
        Self::new()
    }
}

/// The stage 2 handle for the domain engine. It owns the arena writer and the
/// two forward rings. The engine pushes items forward and never reaches back.
pub struct DomainContext<'a> {
    /// The static arena. Only stage 2 writes the program region.
    pub arena: &'a mut Arena,
    wal: &'a Ring<WorkItem>,
    egress: &'a Ring<WorkItem>,
    wal_backlog: &'a mut VecDeque<WorkItem>,
    egress_backlog: &'a mut VecDeque<WorkItem>,
}

impl DomainContext<'_> {
    /// Borrow an item payload from the arena.
    pub fn payload(&self, item: &WorkItem) -> &[u8] {
        self.arena.span(item.payload_offset, item.payload_len)
    }

    /// Send one write ahead log record to stage 3.
    pub fn send_wal(&mut self, item: WorkItem) {
        push_or_backlog(self.wal, self.wal_backlog, item);
    }

    /// Send one response item to stage 4.
    pub fn send_egress(&mut self, item: WorkItem) {
        push_or_backlog(self.egress, self.egress_backlog, item);
    }

    fn flush(&mut self) {
        flush_backlog(self.wal_backlog, self.wal);
        flush_backlog(self.egress_backlog, self.egress);
    }
}

/// The single writer domain engine. It owns all mutation state. It is the only
/// code that writes domain state, so no lock is needed on the data path.
pub trait DomainEngine {
    /// Apply one item.
    fn apply(&mut self, item: &WorkItem, ctx: &mut DomainContext<'_>);
    /// Finish the stream.
    fn finish(&mut self, ctx: &mut DomainContext<'_>);
}

fn push_or_backlog(ring: &Ring<WorkItem>, backlog: &mut VecDeque<WorkItem>, item: WorkItem) {
    if backlog.is_empty() {
        match ring.try_push(item) {
            Ok(()) => return,
            Err(back) => {
                backlog.push_back(back);
                return;
            }
        }
    }
    backlog.push_back(item);
}

fn flush_backlog(backlog: &mut VecDeque<WorkItem>, ring: &Ring<WorkItem>) {
    while let Some(&front) = backlog.front() {
        match ring.try_push(front) {
            Ok(()) => {
                backlog.pop_front();
            }
            Err(_) => break,
        }
    }
}

/// Stage 0. Ingress and manifest ledger.
///
/// For an insert the ledger folds the statement. For a read with the check flag
/// the ledger compares the state fingerprint. A fresh read goes straight to
/// stage 4 as `OP_STATE_FRESH` and never touches storage.
pub fn stage_ingress(
    ingress: &mut VecDeque<WorkItem>,
    ledger: &mut ManifestLedger,
    to_route: &Ring<WorkItem>,
    to_egress: &Ring<WorkItem>,
    arena: &Arena,
    metrics: &Metrics,
) {
    let started = Instant::now();
    let mut items = 0u64;
    while let Some(item) = ingress.pop_front() {
        match item.op_code {
            OP_INSERT => {
                ledger.fold(arena.span(item.payload_offset, item.payload_len), item.sequence_num);
                let mut routed = item;
                routed.stage_flags |= FLAG_LEDGERED;
                match to_route.try_push(routed) {
                    Ok(()) => items += 1,
                    Err(back) => {
                        ingress.push_front(back);
                        break;
                    }
                }
            }
            OP_READ if item.stage_flags & FLAG_FINGERPRINT_CHECK != 0 && ledger.is_fresh(item.state_fingerprint) => {
                let mut fresh = item;
                fresh.op_code = OP_STATE_FRESH;
                fresh.payload_len = 0;
                match to_egress.try_push(fresh) {
                    Ok(()) => {
                        metrics.fresh_hits.fetch_add(1, Ordering::Relaxed);
                        items += 1;
                    }
                    Err(_) => {
                        ingress.push_front(item);
                        break;
                    }
                }
            }
            _ => match to_route.try_push(item) {
                Ok(()) => items += 1,
                Err(back) => {
                    ingress.push_front(back);
                    break;
                }
            },
        }
    }
    metrics.stages[Stage::Ingress.index()].record(
        started.elapsed().as_nanos() as u64,
        items,
        to_route.len(),
        current_core_id(),
        Stage::Ingress as u32,
    );
}

/// Stage 1. Route and dispatch. It sets the routing tag to the payload hash.
pub fn stage_route(from: &Ring<WorkItem>, to: &Ring<WorkItem>, arena: &Arena, metrics: &Metrics) {
    let started = Instant::now();
    let mut items = 0u64;
    while let Some(mut item) = from.try_pop() {
        if item.payload_len > 0 {
            item.routing_tag = fnv1a32(arena.span(item.payload_offset, item.payload_len)) as u64;
        }
        // The downstream ring is empty at this point of the tick and has the
        // same capacity as this ring, so the push cannot block.
        to.push(item);
        items += 1;
    }
    metrics.stages[Stage::Route.index()].record(
        started.elapsed().as_nanos() as u64,
        items,
        to.len(),
        current_core_id(),
        Stage::Route as u32,
    );
}

/// Stage 2. Single writer domain engine.
///
/// The engine owns all mutation state. The stage counts a read that reaches it
/// as one storage load, because a fresh read was short circuited in stage 0.
#[allow(clippy::too_many_arguments)]
pub fn stage_domain<E: DomainEngine>(
    from: &Ring<WorkItem>,
    engine: &mut E,
    arena: &mut Arena,
    wal: &Ring<WorkItem>,
    egress: &Ring<WorkItem>,
    wal_backlog: &mut VecDeque<WorkItem>,
    egress_backlog: &mut VecDeque<WorkItem>,
    metrics: &Metrics,
) {
    let started = Instant::now();
    let mut items = 0u64;
    flush_backlog(wal_backlog, wal);
    flush_backlog(egress_backlog, egress);
    while let Some(item) = from.try_pop() {
        items += 1;
        if item.op_code == OP_READ {
            metrics.storage_reads.fetch_add(1, Ordering::Relaxed);
        }
        let mut ctx = DomainContext {
            arena: &mut *arena,
            wal,
            egress,
            wal_backlog: &mut *wal_backlog,
            egress_backlog: &mut *egress_backlog,
        };
        if item.op_code == OP_END {
            engine.finish(&mut ctx);
        } else {
            engine.apply(&item, &mut ctx);
        }
        ctx.flush();
    }
    metrics.stages[Stage::Domain.index()].record(
        started.elapsed().as_nanos() as u64,
        items,
        wal.len() + egress.len(),
        current_core_id(),
        Stage::Domain as u32,
    );
}

/// A write ahead log batcher. It copies records into 4096 byte aligned blocks
/// and emits one commit item per full block.
pub struct WalBatch {
    block_offset: usize,
    fill: usize,
    records: u32,
    base_sequence: u32,
    open: bool,
}

impl WalBatch {
    /// An empty batcher.
    pub fn new() -> Self {
        Self { block_offset: 0, fill: 0, records: 0, base_sequence: 0, open: false }
    }

    fn open_block(&mut self, arena: &mut Arena, sequence: u32) {
        if let Some(offset) = arena.reserve_block(WAL_BLOCK_BYTES) {
            self.block_offset = offset;
            self.fill = 0;
            self.records = 0;
            self.base_sequence = sequence;
            self.open = true;
        }
    }

    /// Append one payload. Return a commit item when a block closes.
    pub fn append(&mut self, item: &WorkItem, arena: &mut Arena) -> Option<WorkItem> {
        let length = item.payload_len as usize;
        if !self.open {
            self.open_block(arena, item.sequence_num);
        }
        let mut commit = None;
        if self.fill + length > WAL_BLOCK_BYTES {
            commit = self.flush();
            self.open_block(arena, item.sequence_num);
        }
        if self.open && arena.copy_within_block(self.block_offset + self.fill, item.payload_offset, item.payload_len) {
            self.fill += length;
            self.records += 1;
        }
        commit
    }

    /// Close the current block and return its commit item.
    pub fn flush(&mut self) -> Option<WorkItem> {
        if !self.open || self.records == 0 {
            self.open = false;
            return None;
        }
        let mut commit = WorkItem::payload(OP_COMMIT, self.base_sequence, self.block_offset as u32, self.fill as u16);
        commit.routing_tag = self.records as u64;
        self.open = false;
        Some(commit)
    }
}

impl Default for WalBatch {
    fn default() -> Self {
        Self::new()
    }
}

/// Stage 3. Write ahead log batcher.
pub fn stage_wal(
    from: &Ring<WorkItem>,
    to: &Ring<WorkItem>,
    commit_backlog: &mut VecDeque<WorkItem>,
    batch: &mut WalBatch,
    arena: &mut Arena,
    metrics: &Metrics,
) {
    let started = Instant::now();
    let mut items = 0u64;
    flush_backlog(commit_backlog, to);
    while let Some(item) = from.try_pop() {
        items += 1;
        match item.op_code {
            OP_WAL => {
                if let Some(commit) = batch.append(&item, arena) {
                    push_or_backlog(to, commit_backlog, commit);
                    metrics.wal_commits.fetch_add(1, Ordering::Relaxed);
                }
            }
            OP_END => {
                if let Some(commit) = batch.flush() {
                    push_or_backlog(to, commit_backlog, commit);
                    metrics.wal_commits.fetch_add(1, Ordering::Relaxed);
                }
                push_or_backlog(to, commit_backlog, item);
            }
            _ => {}
        }
    }
    metrics.stages[Stage::Wal.index()].record(
        started.elapsed().as_nanos() as u64,
        items,
        to.len(),
        current_core_id(),
        Stage::Wal as u32,
    );
}

/// A token budget pacer for the egress stage. It spends one token per item and
/// resets after the budget. It never sleeps, so it does not perturb a run.
pub struct EgressPacer {
    budget: u64,
    spent: u64,
}

impl EgressPacer {
    /// Create a pacer with a token budget.
    pub fn new(budget: u64) -> Self {
        Self { budget: budget.max(1), spent: 0 }
    }

    /// Admit one item.
    pub fn admit(&mut self) {
        self.spent += 1;
        if self.spent >= self.budget {
            self.spent = 0;
            std::hint::spin_loop();
        }
    }

    /// Tokens spent in the current window.
    pub fn spent(&self) -> u64 {
        self.spent
    }
}

/// Stage 4. Emit and egress pacer.
///
/// It drains read responses, then commits, then fingerprint replies. The
/// order inside each source ring is first in first out.
pub fn stage_egress(
    read_responses: &Ring<WorkItem>,
    commits: &Ring<WorkItem>,
    fresh_replies: &Ring<WorkItem>,
    egress: &mut Vec<WorkItem>,
    pacer: &mut EgressPacer,
    metrics: &Metrics,
) {
    let started = Instant::now();
    let mut items = 0u64;
    for ring in [read_responses, commits, fresh_replies] {
        while let Some(item) = ring.try_pop() {
            pacer.admit();
            egress.push(item);
            items += 1;
            metrics.emitted.fetch_add(1, Ordering::Relaxed);
        }
    }
    metrics.stages[Stage::Egress.index()].record(
        started.elapsed().as_nanos() as u64,
        items,
        egress.len(),
        current_core_id(),
        Stage::Egress as u32,
    );
}

/// True when the op code is a rendered row.
pub fn is_row(item: &WorkItem) -> bool {
    item.op_code == OP_ROW
}
