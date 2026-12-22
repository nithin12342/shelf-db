// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
// t_horizontal_pipeline.rs - gates for the five stage horizontal pipeline.
//
// The pipeline module is compiled from the engine source with `#[path]` until
// lib.rs wires `pub mod pipeline;`. After that wiring the `#[path]` line can be
// replaced by `use sheaf_engine::pipeline::*;`.
//
// Every test calls the production code path with real input. The equivalence
// test compares the pipeline output against the existing single threaded
// executor `sheaf_app::topological::execute` over real frozen CSV rows.

#[path = "../../sheaf-engine/src/pipeline/mod.rs"]
mod pipeline;

use pipeline::*;

use sheaf_app::model::Value;
use sheaf_app::topological::execute;
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};

/// A counting global allocator. It advances the thread local counter only
/// while the current thread has counting enabled.
struct CountingAllocator;

// SAFETY: Every method forwards to the system allocator and records a count.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_allocation(layout.size());
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_allocation(new_size);
        System.realloc(ptr, layout, new_size)
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_allocation(layout.size());
        System.alloc_zeroed(layout)
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

const ROW_LIMIT: usize = 120;

fn tick_csv() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/matrix_sqlite_2026-12-20_13-45-40/data/tick.csv")
}

/// Build one text segment per program statement from the frozen CSV rows.
/// The segments concatenate to the same program that the oracle runs.
fn tick_segments() -> (Vec<String>, String) {
    let path = tick_csv();
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    let mut segments = vec![DDL.to_string()];
    let mut count = 0usize;
    for line in text.lines() {
        if count >= ROW_LIMIT {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split(',');
        let time: u64 = parts.next().expect("time column").trim().parse().expect("time is u64");
        let price: f64 = parts.next().expect("price column").trim().parse().expect("price is f64");
        let size: u64 = parts.next().expect("size column").trim().parse().expect("size is u64");
        let bucket = time / 60;
        segments.push(format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: {price}, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + count
        ));
        count += 1;
    }
    assert_eq!(count, ROW_LIMIT, "the frozen CSV must supply {ROW_LIMIT} rows");
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, AVG(t.price), SUM(t.size) } ORDER BY t.bucket;".to_string();
    (segments, query)
}

fn render_row(row: &[Value]) -> String {
    row.iter().map(Value::text).collect::<Vec<_>>().join(",")
}

fn rows_from(egress: &[WorkItem], arena: &Arena) -> Vec<String> {
    egress
        .iter()
        .filter(|item| item.op_code == OP_ROW)
        .map(|item| String::from_utf8(arena.span(item.payload_offset, item.payload_len).to_vec()).expect("row is utf8"))
        .collect()
}

/// The domain engine that wraps the existing executor. It appends each segment
/// to one program and executes on a read. It is the only writer of the program.
struct OracleEngine {
    program: String,
}

impl OracleEngine {
    fn new() -> Self {
        Self { program: String::with_capacity(64 * 1024) }
    }
}

impl DomainEngine for OracleEngine {
    fn apply(&mut self, item: &WorkItem, ctx: &mut DomainContext<'_>) {
        let segment = std::str::from_utf8(ctx.payload(item)).expect("segment is utf8");
        self.program.push_str(segment);
        match item.op_code {
            OP_INSERT => {
                let mut wal = *item;
                wal.op_code = OP_WAL;
                ctx.send_wal(wal);
            }
            OP_READ => {
                let output = execute(&self.program).expect("the oracle executes the assembled program");
                for row in &output.rows {
                    let rendered = render_row(row);
                    let span = ctx.arena.write(rendered.as_bytes()).expect("arena space for a row");
                    let mut emit = WorkItem::payload(OP_ROW, item.sequence_num, span.offset, span.len);
                    emit.routing_tag = row.len() as u64;
                    ctx.send_egress(emit);
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, ctx: &mut DomainContext<'_>) {
        ctx.send_wal(WorkItem::control(OP_END, 0));
    }
}

/// The read mode for one driven pipeline.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadMode {
    /// The read carries the true fingerprint and must short circuit.
    Fresh,
    /// The read carries a wrong fingerprint and must reach the engine.
    Stale,
    /// The read carries no check flag and must reach the engine.
    Forced,
}

fn drive(segments: &[String], query: &str, mode: ReadMode) -> Pipeline<OracleEngine> {
    let mut pipeline = Pipeline::new(OracleEngine::new(), PipelineConfig::default());
    for (index, segment) in segments.iter().enumerate() {
        let span = pipeline.write_payload(segment.as_bytes()).expect("arena space for a segment");
        pipeline.submit(WorkItem::payload(OP_INSERT, index as u32, span.offset, span.len)).expect("ingress space");
    }
    let mut prefix = Fnv1a32::new();
    for segment in segments {
        prefix.write(segment.as_bytes());
    }
    let span = pipeline.write_payload(query.as_bytes()).expect("arena space for the query");
    let mut read = WorkItem::payload(OP_READ, segments.len() as u32, span.offset, span.len);
    match mode {
        ReadMode::Fresh => {
            read.state_fingerprint = prefix.finish();
            read.stage_flags = FLAG_FINGERPRINT_CHECK;
        }
        ReadMode::Stale => {
            read.state_fingerprint = prefix.finish() ^ 0xffff_ffff;
            read.stage_flags = FLAG_FINGERPRINT_CHECK;
        }
        ReadMode::Forced => {}
    }
    pipeline.submit(read).expect("ingress space");
    pipeline.submit(WorkItem::control(OP_END, u32::MAX)).expect("ingress space");
    pipeline
}

#[test]
fn work_item_is_one_cache_line() {
    assert_eq!(std::mem::size_of::<WorkItem>(), 64, "work item is one cache line");
    assert_eq!(std::mem::align_of::<WorkItem>(), 64, "work item is cache line aligned");
    assert_eq!(std::mem::size_of::<Manifest>(), 32, "manifest is 32 bytes");
    let item = WorkItem::payload(OP_INSERT, 1, 2, 3);
    assert_eq!(item.op_code, OP_INSERT);
    assert_eq!(item.payload_offset, 2);
    assert_eq!(item.payload_len, 3);
}

#[test]
fn ring_is_bounded_and_keeps_items() {
    let ring: Ring<u32> = Ring::with_capacity(4);
    assert_eq!(ring.capacity(), 4);
    for value in 0..4 {
        assert!(ring.try_push(value).is_ok());
    }
    assert_eq!(ring.len(), 4);
    assert!(ring.is_full());
    assert_eq!(ring.try_push(9), Err(9), "a full ring returns the item back");
    assert_eq!(ring.pop(), Some(0));
    assert!(ring.try_push(9).is_ok());
    let drained: Vec<u32> = std::iter::from_fn(|| ring.pop()).collect();
    assert_eq!(drained, vec![1, 2, 3, 9]);
    assert!(ring.is_empty());
}

#[test]
fn singleflight_collapses_concurrent_cold_reads() {
    let flight = Arc::new(Singleflight::<u64>::with_capacity(64));
    let loads = Arc::new(AtomicUsize::new(0));
    let barrier = Arc::new(Barrier::new(8));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let flight = Arc::clone(&flight);
        let loads = Arc::clone(&loads);
        let barrier = Arc::clone(&barrier);
        handles.push(std::thread::spawn(move || {
            barrier.wait();
            flight.get(7, || {
                loads.fetch_add(1, Ordering::SeqCst);
                7 * 3
            })
        }));
    }
    let values: Vec<u64> = handles.into_iter().map(|handle| handle.join().expect("caller thread")).collect();
    assert_eq!(loads.load(Ordering::SeqCst), 1, "eight callers must collapse to one storage load");
    assert_eq!(flight.loads(), 1, "the table records one loader");
    assert!(values.iter().all(|&value| value == 21), "every caller sees the loaded value");
}

#[test]
fn fingerprint_short_circuits_fresh_and_reloads_stale() {
    let (segments, query) = tick_segments();

    let mut fresh = drive(&segments, &query, ReadMode::Fresh);
    let fresh_egress: Vec<WorkItem> = fresh.run().to_vec();
    assert_eq!(fresh.metrics().storage_reads.load(Ordering::Relaxed), 0, "a fresh read must not touch storage");
    assert_eq!(fresh.metrics().fresh_hits.load(Ordering::Relaxed), 1, "the fast path records one hit");
    assert!(fresh_egress.iter().any(|item| item.op_code == OP_STATE_FRESH), "the fast path replies with a fresh marker");
    assert!(!fresh_egress.iter().any(|item| item.op_code == OP_ROW), "the fast path emits no row");
    assert_eq!(fresh.engine().program, segments.concat(), "the engine never saw the query");

    let mut stale = drive(&segments, &query, ReadMode::Stale);
    let stale_egress: Vec<WorkItem> = stale.run().to_vec();
    assert_eq!(stale.metrics().storage_reads.load(Ordering::Relaxed), 1, "a stale read reaches the engine once");
    assert_eq!(stale.metrics().fresh_hits.load(Ordering::Relaxed), 0);
    assert!(stale_egress.iter().any(|item| item.op_code == OP_ROW), "a stale read emits rows");
    assert!(!stale_egress.iter().any(|item| item.op_code == OP_STATE_FRESH));
}

#[test]
fn pipeline_output_equals_single_threaded_execution() {
    let (segments, query) = tick_segments();
    let direct = format!("{}{}", segments.concat(), query);
    let oracle = execute(&direct).expect("the oracle executes the direct program");
    let expected: Vec<String> = oracle.rows.iter().map(|row| render_row(row)).collect();
    assert!(!expected.is_empty(), "the oracle must return rows");

    let mut pipeline = drive(&segments, &query, ReadMode::Forced);
    let egress: Vec<WorkItem> = pipeline.run().to_vec();
    let actual = rows_from(&egress, pipeline.arena());

    assert_eq!(pipeline.engine().program, direct, "the assembly line assembles the direct program");
    assert_eq!(actual, expected, "the pipeline rows equal the oracle rows");
    assert_eq!(pipeline.metrics().storage_reads.load(Ordering::Relaxed), 1);
    assert!(pipeline.metrics().wal_commits.load(Ordering::Relaxed) >= 1, "the WAL batcher commits");
    pipeline.print_metrics();
}

/// A minimal engine for the allocation test. It forwards each item to the WAL
/// stage and never allocates.
#[derive(Default)]
struct CountingEngine {
    applied: u64,
}

impl DomainEngine for CountingEngine {
    fn apply(&mut self, item: &WorkItem, ctx: &mut DomainContext<'_>) {
        let mut wal = *item;
        wal.op_code = OP_WAL;
        ctx.send_wal(wal);
        self.applied += 1;
    }

    fn finish(&mut self, ctx: &mut DomainContext<'_>) {
        ctx.send_wal(WorkItem::control(OP_END, 0));
    }
}

#[test]
fn hot_path_has_zero_heap_allocations() {
    let mut pipeline = Pipeline::new(
        CountingEngine::default(),
        PipelineConfig { ring_capacity: 1024, arena_bytes: 1 << 16, ingress_capacity: 2048, egress_capacity: 2048 },
    );
    let submit = |pipeline: &mut Pipeline<CountingEngine>, base: u32| {
        for index in 0..256 {
            pipeline.submit(WorkItem::control(OP_INSERT, base + index)).expect("ingress space");
        }
        pipeline.submit(WorkItem::control(OP_END, base + 999)).expect("ingress space");
    };

    submit(&mut pipeline, 0);
    let _warm = pipeline.run().len();

    submit(&mut pipeline, 1000);
    begin_allocation_counting();
    let emitted = pipeline.run().len();
    let allocations = end_allocation_counting();

    assert_eq!(allocations, 0, "the hot path must not allocate on the heap");
    assert!(emitted > 0, "the run emits items");
    assert_eq!(pipeline.arena().allocations(), 0, "the static arena never grows on the heap");
    assert_eq!(pipeline.engine().applied, 512, "both batches reached the engine");
}
