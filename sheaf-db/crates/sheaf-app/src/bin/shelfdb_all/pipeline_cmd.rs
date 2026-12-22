// Timestamp: 2026-12-22_12-17-34 +05:30

use serde_json::{json, Value};
use sheaf_app::model::Value as TqlValue;
use sheaf_app::topological::execute;
use sheaf_engine::pipeline::*;
use std::path::PathBuf;

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

const ROW_LIMIT: usize = 120;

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
        if item.op_code == OP_INSERT {
            let mut wal = *item;
            wal.op_code = OP_WAL;
            ctx.send_wal(wal);
        }
        if item.op_code == OP_READ {
            let output = execute(&self.program).expect("the oracle executes the assembled program");
            for row in &output.rows {
                let rendered = row.iter().map(TqlValue::text).collect::<Vec<_>>().join(",");
                let span = ctx.arena.write(rendered.as_bytes()).expect("arena space for a row");
                let mut emit = WorkItem::payload(OP_ROW, item.sequence_num, span.offset, span.len);
                emit.routing_tag = row.len() as u64;
                ctx.send_egress(emit);
            }
        }
    }

    fn finish(&mut self, ctx: &mut DomainContext<'_>) {
        ctx.send_wal(WorkItem::control(OP_END, 0));
    }
}

fn segments_and_query() -> Result<(Vec<String>, String), String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/matrix_sqlite_2026-12-20_13-45-40/data/tick.csv");
    let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let mut segments = vec![DDL.to_string()];
    let mut count = 0usize;
    for line in text.lines() {
        if count >= ROW_LIMIT {
            break;
        }
        let fields: Vec<&str> = line.trim().split(',').collect();
        if fields.len() < 3 || fields[0].trim().is_empty() {
            continue;
        }
        let time: u64 = fields[0].trim().parse::<u64>().map_err(|error| error.to_string())?;
        let price: f64 = fields[1].trim().parse::<f64>().map_err(|error| error.to_string())?;
        let size: u64 = fields[2].trim().parse::<u64>().map_err(|error| error.to_string())?;
        let bucket = time / 60;
        segments.push(format!(
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {time}, bucket: {bucket}, price: {price}, size: {size} }} CONTINUOUS [1.0, 0.0];\n",
            1000 + count
        ));
        count += 1;
    }
    if count != ROW_LIMIT {
        return Err(format!("the frozen tick CSV supplied {count} rows, expected {ROW_LIMIT}"));
    }
    let query = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, AVG(t.price), SUM(t.size) } ORDER BY t.bucket;".to_string();
    Ok((segments, query))
}

fn drive(segments: &[String], query: &str) -> Result<Pipeline<OracleEngine>, String> {
    let mut pipeline = Pipeline::new(OracleEngine::new(), PipelineConfig::default());
    for (index, segment) in segments.iter().enumerate() {
        let span = pipeline.write_payload(segment.as_bytes()).ok_or("arena space for segment")?;
        pipeline
            .submit(WorkItem::payload(OP_INSERT, index as u32, span.offset, span.len))
            .map_err(|_| "ingress space for segment")?;
    }
    let span = pipeline.write_payload(query.as_bytes()).ok_or("arena space for query")?;
    pipeline
        .submit(WorkItem::payload(OP_READ, segments.len() as u32, span.offset, span.len))
        .map_err(|_| "ingress space for query")?;
    pipeline
        .submit(WorkItem::control(OP_END, u32::MAX))
        .map_err(|_| "ingress space for end")?;
    Ok(pipeline)
}

/// Run the one way five stage assembly line on real frozen rows.
pub fn run() -> Result<Value, String> {
    let (segments, query) = segments_and_query()?;
    let direct = format!("{}{}", segments.concat(), query);
    let oracle = execute(&direct).map_err(|error| error.to_string())?;
    let expected: Vec<String> = oracle
        .rows
        .iter()
        .map(|row| row.iter().map(TqlValue::text).collect::<Vec<_>>().join(","))
        .collect();

    let mut pipeline = drive(&segments, &query)?;
    let emitted = pipeline.run().to_vec();
    let actual: Vec<String> = emitted
        .iter()
        .filter(|item| item.op_code == OP_ROW)
        .map(|item| {
            String::from_utf8(pipeline.arena().span(item.payload_offset, item.payload_len).to_vec())
                .expect("row is utf8")
        })
        .collect();
    if actual != expected {
        return Err("pipeline rows differ from the single threaded oracle".into());
    }

    Ok(json!({
        "work_item_bytes": std::mem::size_of::<WorkItem>(),
        "work_item_alignment": std::mem::align_of::<WorkItem>(),
        "manifest_bytes": std::mem::size_of::<Manifest>(),
        "rows": actual.len(),
        "equal_to_oracle": true,
        "arena_heap_growths": pipeline.arena().allocations(),
        "storage_reads": pipeline.metrics().storage_reads.load(std::sync::atomic::Ordering::Relaxed),
        "wal_commits": pipeline.metrics().wal_commits.load(std::sync::atomic::Ordering::Relaxed),
        "ticks": pipeline.ticks()
    }))
}
