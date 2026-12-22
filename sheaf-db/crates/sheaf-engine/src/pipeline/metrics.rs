// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
//! Per stage metrics and thread local allocation accounting.
//!
//! Each stage records its elapsed time, its item count, its queue depth, the
//! physical core id, and the logical core that the stage pins to. The records
//! are atomics in cache line padded cells, so two stages never share a line.
//!
//! The allocation counter is thread local. A counting global allocator calls
//! `record_allocation` on every heap request. The counter only advances while
//! the current thread has counting enabled. The hot path test enables counting
//! around one pipeline run and expects a zero delta.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// The number of assembly line stages.
pub const STAGE_COUNT: usize = 5;

thread_local! {
    static ALLOC_ENABLED: Cell<bool> = const { Cell::new(false) };
    static ALLOC_COUNT: Cell<u64> = const { Cell::new(0) };
}

/// Start counting heap requests on the current thread and reset the count.
pub fn begin_allocation_counting() {
    let _ = ALLOC_ENABLED.try_with(|enabled| enabled.set(true));
    let _ = ALLOC_COUNT.try_with(|count| count.set(0));
}

/// Stop counting and return the request count for the current thread.
pub fn end_allocation_counting() -> u64 {
    let _ = ALLOC_ENABLED.try_with(|enabled| enabled.set(false));
    ALLOC_COUNT.try_with(|count| count.get()).unwrap_or(0)
}

/// Record one heap request. The global allocator calls this. It is a no-op
/// unless the current thread has counting enabled.
pub fn record_allocation(_bytes: usize) {
    let _ = ALLOC_ENABLED.try_with(|enabled| {
        if enabled.get() {
            let _ = ALLOC_COUNT.try_with(|count| count.set(count.get() + 1));
        }
    });
}

/// The physical processor id of the current thread.
///
/// On x86-64 the id is the initial APIC id from CPUID leaf 1, EBX bits 24..32.
/// Other targets report 0.
pub fn current_core_id() -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        let info = core::arch::x86_64::__cpuid(1);
        info.ebx >> 24
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        0
    }
}

/// A frozen copy of one stage's counters.
#[derive(Clone, Copy, Debug, Default)]
pub struct StageSnapshot {
    /// Total elapsed time in nanoseconds.
    pub elapsed_ns: u64,
    /// Total items processed.
    pub items: u64,
    /// Maximum observed queue depth.
    pub depth_max: u64,
    /// Last observed queue depth.
    pub depth_last: u64,
    /// Physical core id.
    pub core_id: u32,
    /// Logical core that the stage pins to.
    pub logical_core: u32,
}

/// The counters for one stage. It occupies its own cache line.
#[repr(align(64))]
#[derive(Debug, Default)]
pub struct StageMetrics {
    /// Total elapsed time in nanoseconds.
    pub elapsed_ns: AtomicU64,
    /// Total items processed.
    pub items: AtomicU64,
    /// Maximum observed queue depth.
    pub depth_max: AtomicU64,
    /// Last observed queue depth.
    pub depth_last: AtomicU64,
    /// Physical core id.
    pub core_id: AtomicU32,
    /// Logical core that the stage pins to.
    pub logical_core: AtomicU32,
}

impl StageMetrics {
    /// Add one stage observation.
    pub fn record(&self, elapsed_ns: u64, items: u64, depth: usize, core_id: u32, logical_core: u32) {
        self.elapsed_ns.fetch_add(elapsed_ns, Ordering::Relaxed);
        self.items.fetch_add(items, Ordering::Relaxed);
        self.depth_last.store(depth as u64, Ordering::Relaxed);
        self.depth_max.fetch_max(depth as u64, Ordering::Relaxed);
        self.core_id.store(core_id, Ordering::Relaxed);
        self.logical_core.store(logical_core, Ordering::Relaxed);
    }

    /// Take a frozen copy.
    pub fn snapshot(&self) -> StageSnapshot {
        StageSnapshot {
            elapsed_ns: self.elapsed_ns.load(Ordering::Relaxed),
            items: self.items.load(Ordering::Relaxed),
            depth_max: self.depth_max.load(Ordering::Relaxed),
            depth_last: self.depth_last.load(Ordering::Relaxed),
            core_id: self.core_id.load(Ordering::Relaxed),
            logical_core: self.logical_core.load(Ordering::Relaxed),
        }
    }
}

/// All pipeline counters.
#[derive(Debug, Default)]
pub struct Metrics {
    /// One cell per stage.
    pub stages: [StageMetrics; STAGE_COUNT],
    /// Reads that reached the domain engine and loaded storage.
    pub storage_reads: AtomicU64,
    /// Reads that the fingerprint fast path short circuited.
    pub fresh_hits: AtomicU64,
    /// Write ahead log blocks that were committed.
    pub wal_commits: AtomicU64,
    /// Items that left the egress stage.
    pub emitted: AtomicU64,
}

impl Metrics {
    /// Zero counters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a printable summary table. This allocates, so call it only after
    /// the measured window.
    pub fn summary(&self, names: &[&str; STAGE_COUNT]) -> String {
        use std::fmt::Write as _;
        let mut out = String::new();
        let _ = writeln!(out, "stage | time (ns) | items | queue depth max | core id | logical core");
        for (index, name) in names.iter().enumerate() {
            let snap = self.stages[index].snapshot();
            let _ = writeln!(
                out,
                "{name} | {} | {} | {} | {} | {}",
                snap.elapsed_ns, snap.items, snap.depth_max, snap.core_id, snap.logical_core
            );
        }
        let _ = writeln!(
            out,
            "storage reads: {} | fresh hits: {} | wal commits: {} | emitted: {}",
            self.storage_reads.load(Ordering::Relaxed),
            self.fresh_hits.load(Ordering::Relaxed),
            self.wal_commits.load(Ordering::Relaxed),
            self.emitted.load(Ordering::Relaxed)
        );
        out
    }
}
