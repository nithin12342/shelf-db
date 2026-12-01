// tick_bench.rs - trusted bulk Tick hypercell benchmark.
//
// Timestamp: 2026-12-01_20-14-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
//
// This binary reads persisted quote rows through the production Table Query
// Language (TQL) row path, builds one self-contained hypercell program, and
// executes it through `topological::execute_bulk`. The bulk limits are
// declared by that function and reported in its plan.

use sheaf_app::model::{QueryOutput, Value};
use sheaf_app::topological::execute_bulk;
use sheaf_app::Database;
use std::fmt::Write as _;
use std::fs;
use std::time::Instant;

const DDL: &str = "DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n\
DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n\
DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n\
INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n";

const SOLVE: &str = "SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005)";

/// Slice bounds are seconds from the first tick: 09:15:00 to 10:15:00.
const SLICE_START: u64 = 900;
const SLICE_STOP: u64 = 4_500;
/// Point time is 09:42:15 from the first tick.
const POINT_TIME: u64 = 2_535;
/// Single-groupby covers the first hour.
const GROUP_STOP: u64 = 3_600;

struct Row {
    i: u64,
    price: f64,
    size: u64,
}

struct Arguments {
    database: String,
    rows: usize,
    query: String,
    out: String,
    dump: Option<String>,
    mode: String,
    reps: usize,
}

fn parse() -> Result<Arguments, String> {
    let mut database = None;
    let mut rows = 100_000usize;
    let mut query = "all".to_string();
    let mut out = None;
    let mut dump = None;
    let mut mode = "hypercell".to_string();
    let mut reps = 5usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} requires a value"));
        match arg.as_str() {
            "--db" => database = Some(value()?),
            "--rows" => rows = value()?.parse().map_err(|_| "--rows requires an integer")?,
            "--query" => query = value()?,
            "--out" => out = Some(value()?),
            "--dump" => dump = Some(value()?),
            "--mode" => mode = value()?,
            "--reps" => reps = value()?.parse().map_err(|_| "--reps requires an integer")?,
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    if mode != "hypercell" && mode != "compat" && mode != "export" { return Err("--mode must be hypercell, compat, or export".into()); }
    if reps == 0 { return Err("--reps must be greater than zero".into()); }
    Ok(Arguments {
        database: database.ok_or("--db is required")?,
        rows,
        query,
        out: out.ok_or("--out is required")?,
        dump,
        mode,
        reps,
    })
}

/// The Structured Query Language (SQL) form of each query on the persistent
/// `quotes` table. These are the queries the compatibility layer translates.
fn sql_queries() -> Vec<(&'static str, &'static str)> {
    vec![
        ("window", "SELECT i / 60 AS bucket, AVG(price), SUM(size) FROM quotes GROUP BY i / 60"),
        ("slice", "SELECT AVG(price), SUM(size) FROM quotes WHERE i >= 900 AND i < 4500"),
        ("point", "SELECT price, size FROM quotes WHERE i = 2535"),
        ("scan", "SELECT AVG(price) FROM quotes"),
        ("single-groupby-1-1-1", "SELECT i / 60 AS bucket, AVG(price) FROM quotes WHERE i >= 0 AND i < 3600 GROUP BY i / 60"),
        ("lastpoint", "SELECT i, price, size FROM quotes ORDER BY i DESC LIMIT 1"),
    ]
}

fn run_compat(arguments: &Arguments) -> Result<(), String> {
    let started = Instant::now();
    let mut database = Database::open(std::path::Path::new(&arguments.database))
        .map_err(|error| format!("cannot open database: {error}"))?;
    let open_us = started.elapsed().as_micros();
    let all = sql_queries();
    let selected: Vec<&(&str, &str)> = if arguments.query == "all" { all.iter().collect() }
        else { all.iter().filter(|(name, _)| *name == arguments.query).collect() };
    if selected.is_empty() { return Err(format!("unknown query '{}'", arguments.query)); }
    let mut results = Vec::new();
    for (name, text) in selected {
        let mut samples = Vec::new();
        let mut last: Option<QueryOutput> = None;
        let mut error = None;
        for _ in 0..arguments.reps {
            match database.run_sql(text, true) {
                Ok(mut outputs) if outputs.len() == 1 => {
                    let output = outputs.pop().expect("length checked");
                    samples.push(output.stats.elapsed_us);
                    last = Some(output);
                }
                Ok(_) => { error = Some("SQL batch must return exactly one result".to_string()); break; }
                Err(message) => { error = Some(message); break; }
            }
        }
        let mut record = serde_json::json!({ "query": name, "sql": text, "reps": samples.len() });
        match (error, last) {
            (None, Some(output)) => {
                let mut sorted = samples.clone();
                sorted.sort_unstable();
                let median = sorted[sorted.len() / 2];
                record["ok"] = serde_json::json!(true);
                record["samples_us"] = serde_json::json!(samples);
                record["median_us"] = serde_json::json!(median);
                record["min_us"] = serde_json::json!(sorted.first().copied().unwrap_or(0));
                record["output_rows"] = serde_json::json!(output.rows.len());
                record["scanned_rows"] = serde_json::json!(output.stats.scanned_rows);
                record["pages_total"] = serde_json::json!(output.stats.pages_total);
                record["pages_skipped"] = serde_json::json!(output.stats.pages_skipped);
                record["columns"] = serde_json::json!(output.columns);
                record["checksum"] = serde_json::json!(checksum(&output));
                record["rendered_tql"] = serde_json::json!(output.tql);
                record["plan"] = serde_json::json!(output.plan);
                record["first_rows"] = serde_json::json!(output.rows.iter().take(3)
                    .map(|row| row.iter().map(Value::text).collect::<Vec<_>>()).collect::<Vec<_>>());
            }
            (Some(message), _) => {
                record["ok"] = serde_json::json!(false);
                record["error"] = serde_json::json!(message);
            }
            (None, None) => {
                record["ok"] = serde_json::json!(false);
                record["error"] = serde_json::json!("no result");
            }
        }
        results.push(record);
    }
    let document = serde_json::json!({
        "command": "tick_bench",
        "mode": "compat",
        "database": arguments.database,
        "open_us": open_us,
        "backend": if sheaf_native::native_storage_linked() { "zig" } else { "rust-fallback" },
        "source_label": sheaf_native::source_label(if sheaf_native::native_storage_linked() { "zig-native" } else { "rust" }),
        "results": results,
    });
    write_document(&arguments.out, &document)
}

/// Write the persisted rows as comma separated values so that every engine
/// loads byte-identical input. The checksum covers the written text.
fn run_export(arguments: &Arguments) -> Result<(), String> {
    let started = Instant::now();
    let mut database = Database::open(std::path::Path::new(arguments.database.as_str()))
        .map_err(|error| format!("cannot open database: {error}"))?;
    let open_us = started.elapsed().as_micros();
    let rows = load_rows(&mut database, arguments.rows)?;
    let mut text = String::with_capacity(rows.len() * 32);
    for row in &rows {
        text.push_str(&format!("{},{},{}\n", row.i, row.price, row.size));
    }
    if let Some(parent) = std::path::Path::new(arguments.out.as_str()).parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(arguments.out.as_str(), &text).map_err(|error| format!("cannot write rows: {error}"))?;
    let total_size: u64 = rows.iter().map(|row| row.size).sum();
    let document = serde_json::json!({
        "command": "tick_bench",
        "mode": "export",
        "database": arguments.database,
        "rows": rows.len(),
        "open_us": open_us,
        "first": rows.first().map(|row| (row.i, row.price, row.size)),
        "last": rows.last().map(|row| (row.i, row.price, row.size)),
        "price_sum": rows.iter().map(|row| row.price).sum::<f64>(),
        "size_sum": total_size,
        "csv_fnv1a": format!("{:016x}", fnv(text.as_bytes())),
        "csv_bytes": text.len(),
    });
    write_document(&arguments.out.replace(".csv", ".json"), &document)?;
    println!("tick_bench export wrote {} ({} rows, csv_fnv1a={})",
        arguments.out, rows.len(), document["csv_fnv1a"]);
    Ok(())
}

fn write_document(path: &str, document: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, serde_json::to_string_pretty(document).unwrap_or_default())
        .map_err(|error| format!("cannot write output: {error}"))?;
    println!("tick_bench wrote {path}");
    Ok(())
}

fn load_rows(database: &mut Database, limit: usize) -> Result<Vec<Row>, String> {
    let text = format!(
        "MATCH ROWS (\"q\": \"quotes\") EMIT ROWS {{ \"q\".\"i\", \"q\".\"price\", \"q\".\"size\" }} LIMIT {limit};"
    );
    let outputs = database.run_tql(&text, true)?;
    let output = outputs.into_iter().next().ok_or("row query returned no result")?;
    let mut rows = Vec::with_capacity(output.rows.len());
    for row in output.rows {
        let [i, price, size] = row.as_slice() else { return Err("quote row width must be three".into()) };
        let i = match i { Value::Int(v) if *v >= 0 => *v as u64, _ => return Err("i must be a nonnegative integer".into()) };
        let price = match price { Value::Float(v) => *v, Value::Int(v) => *v as f64, _ => return Err("price must be numeric".into()) };
        let size = match size { Value::Int(v) if *v >= 0 => *v as u64, _ => return Err("size must be a nonnegative integer".into()) };
        rows.push(Row { i, price, size });
    }
    Ok(rows)
}

fn program(rows: &[Row], query: &Query) -> String {
    let mut text = String::with_capacity(DDL.len() + rows.len() * 150 + query.text.len() + 8);
    text.push_str(DDL);
    for row in rows {
        let _ = writeln!(
            text,
            "INSERT HYPERCELL Tick({}) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: {}, bucket: {}, price: {:?}, size: {} }} CONTINUOUS [1.0, 0.0];",
            1_000 + row.i, row.i, row.i / 60, row.price, row.size
        );
    }
    text.push_str(&query.text);
    text
}

struct Query {
    name: &'static str,
    text: String,
}

fn queries() -> Vec<Query> {
    vec![
        Query { name: "window", text: format!("MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket {SOLVE} EMIT SECTION {{ t.bucket, AVG(t.price), SUM(t.size) }};\n") },
        Query { name: "slice", text: format!("MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= {SLICE_START} AND t.time < {SLICE_STOP} {SOLVE} EMIT SECTION {{ AVG(t.price), SUM(t.size) }};\n") },
        Query { name: "point", text: format!("MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time == {POINT_TIME} {SOLVE} EMIT SECTION {{ t.price, t.size }};\n") },
        Query { name: "scan", text: format!("MATCH HYPERCELL t: Tick OVER (s: Symbol) {SOLVE} EMIT SECTION {{ AVG(t.price) }};\n") },
        Query { name: "single-groupby-1-1-1", text: format!("MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 0 AND t.time < {GROUP_STOP} GROUP BY t.bucket {SOLVE} EMIT SECTION {{ t.bucket, AVG(t.price) }};\n") },
        Query { name: "lastpoint", text: format!("MATCH HYPERCELL t: Tick OVER (s: Symbol) {SOLVE} EMIT SECTION {{ LAST(t.time), LAST(t.price), LAST(t.size) }};\n") },
    ]
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn checksum(output: &QueryOutput) -> String {
    let mut text = String::new();
    for row in &output.rows {
        for value in row {
            text.push_str(&value.text());
            text.push('\u{1f}');
        }
        text.push('\n');
    }
    format!("{:016x}", fnv(text.as_bytes()))
}

fn main() {
    let arguments = match parse() {
        Ok(arguments) => arguments,
        Err(error) => { eprintln!("tick_bench: {error}"); std::process::exit(2); }
    };
    let outcome = match arguments.mode.as_str() {
        "compat" => run_compat(&arguments),
        "export" => run_export(&arguments),
        _ => run_hypercell(&arguments),
    };
    if let Err(error) = outcome {
        eprintln!("tick_bench: {error}");
        std::process::exit(2);
    }
}

fn run_hypercell(arguments: &Arguments) -> Result<(), String> {
    let started = Instant::now();
    let mut database = Database::open(std::path::Path::new(arguments.database.as_str()))
        .map_err(|error| format!("cannot open database: {error}"))?;
    let open_us = started.elapsed().as_micros();
    let read = Instant::now();
    let rows = load_rows(&mut database, arguments.rows)?;
    let load_us = read.elapsed().as_micros();
    let all = queries();
    let selected: Vec<&Query> = if arguments.query == "all" { all.iter().collect() }
        else { all.iter().filter(|q| q.name == arguments.query.as_str()).collect() };
    if selected.is_empty() {
        return Err(format!("unknown query '{}'", arguments.query));
    }
    let mut results = Vec::new();
    for query in selected {
        let build = Instant::now();
        let text = program(&rows, query);
        let build_us = build.elapsed().as_micros();
        let source_sha = format!("{:016x}", fnv(text.as_bytes()));
        let outcome = execute_bulk(&text);
        let mut record = serde_json::json!({
            "query": query.name,
            "build_us": build_us,
            "program_bytes": text.len(),
            "program_fnv1a": source_sha,
            "tick_rows": rows.len(),
        });
        match outcome {
            Ok(output) => {
                record["ok"] = serde_json::json!(true);
                record["elapsed_us"] = serde_json::json!(output.stats.elapsed_us);
                record["scanned_rows"] = serde_json::json!(output.stats.scanned_rows);
                record["candidate_rows"] = serde_json::json!(output.stats.candidate_rows);
                record["output_rows"] = serde_json::json!(output.rows.len());
                record["columns"] = serde_json::json!(output.columns);
                record["checksum"] = serde_json::json!(checksum(&output));
                record["plan"] = serde_json::json!(output.plan);
                record["first_rows"] = serde_json::json!(output.rows.iter().take(3)
                    .map(|row| row.iter().map(Value::text).collect::<Vec<_>>()).collect::<Vec<_>>());
                if let Some(directory) = &arguments.dump {
                    let _ = fs::create_dir_all(directory);
                    let head = format!("{DDL}INSERT HYPERCELL Tick(1000) OVER BOUNDARY [Symbol(1)] DISCRETE {{ time: 0, bucket: 0, price: 150.0, size: 100 }} CONTINUOUS [1.0, 0.0];\n-- {} further Tick inserts follow the same shape --\n{}",
                        rows.len().saturating_sub(1), query.text);
                    let path = std::path::Path::new(directory).join(format!("{}.tql", query.name));
                    let _ = fs::write(path, head);
                }
            }
            Err(error) => {
                record["ok"] = serde_json::json!(false);
                record["elapsed_us"] = serde_json::json!(0);
                record["output_rows"] = serde_json::json!(0);
                record["error"] = serde_json::json!(error);
            }
        }
        results.push(record);
    }
    let document = serde_json::json!({
        "command": "tick_bench",
        "mode": "hypercell",
        "database": arguments.database,
        "rows": rows.len(),
        "open_us": open_us,
        "load_us": load_us,
        "backend": if sheaf_native::native_kernel_linked() { "cpp23" } else { "rust-fallback" },
        "source_label": sheaf_native::source_label(if sheaf_native::native_kernel_linked() { "cpp23-native" } else { "rust" }),
        "results": results,
    });
    write_document(&arguments.out, &document)?;
    println!("tick_bench hypercell wrote {} ({} rows)", arguments.out, rows.len());
    Ok(())
}
