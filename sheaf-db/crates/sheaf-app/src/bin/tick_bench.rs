// tick_bench.rs - trusted bulk Tick hypercell benchmark over a CSV file.
//
// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// The input is a three-column CSV file: i, price, size. This binary builds
// one self-contained Topological Query Language (TQL) hypercell program from
// the rows and runs it through `topological::execute_bulk`. The bulk limits
// are declared by that function and reported in its plan. There is no SQL
// path and no relational table read.

use sheaf_app::model::{QueryOutput, Value};
use sheaf_app::topological::execute_bulk;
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
    csv: String,
    rows: usize,
    query: String,
    out: String,
    dump: Option<String>,
}

fn parse() -> Result<Arguments, String> {
    let mut csv = None;
    let mut rows = 100_000usize;
    let mut query = "all".to_string();
    let mut out = None;
    let mut dump = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} requires a value"));
        match arg.as_str() {
            "--csv" => csv = Some(value()?),
            "--rows" => rows = value()?.parse().map_err(|_| "--rows requires an integer")?,
            "--query" => query = value()?,
            "--out" => out = Some(value()?),
            "--dump" => dump = Some(value()?),
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    Ok(Arguments {
        csv: csv.ok_or("--csv is required")?,
        rows,
        query,
        out: out.ok_or("--out is required")?,
        dump,
    })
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

/// Read the first `limit` rows of `i,price,size` CSV text.
fn load_rows(path: &str, limit: usize) -> Result<Vec<Row>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let mut rows = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if rows.len() >= limit { break; }
        let line = line.trim_end_matches('\r');
        if line.is_empty() { continue; }
        let fields: Vec<&str> = line.split(',').collect();
        let [i, price, size] = fields.as_slice() else {
            return Err(format!("row {} must hold three fields", number + 1));
        };
        let i: u64 = i.trim().parse().map_err(|_| format!("row {} has a bad i", number + 1))?;
        let price: f64 = price.trim().parse().map_err(|_| format!("row {} has a bad price", number + 1))?;
        let size: u64 = size.trim().parse().map_err(|_| format!("row {} has a bad size", number + 1))?;
        rows.push(Row { i, price, size });
    }
    if rows.is_empty() { return Err("the CSV file holds no rows".into()); }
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

fn run(arguments: &Arguments) -> Result<(), String> {
    let read = Instant::now();
    let rows = load_rows(&arguments.csv, arguments.rows)?;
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
                record["tql"] = serde_json::json!(output.tql);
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
        "csv": arguments.csv,
        "rows": rows.len(),
        "load_us": load_us,
        "backend": if sheaf_native::native_kernel_linked() { "cpp23" } else { "rust-fallback" },
        "source_label": sheaf_native::source_label(if sheaf_native::native_kernel_linked() { "cpp23-native" } else { "rust" }),
        "results": results,
    });
    write_document(&arguments.out, &document)?;
    println!("tick_bench hypercell wrote {} ({} rows)", arguments.out, rows.len());
    Ok(())
}

fn main() {
    let arguments = match parse() {
        Ok(arguments) => arguments,
        Err(error) => { eprintln!("tick_bench: {error}"); std::process::exit(2); }
    };
    if let Err(error) = run(&arguments) {
        eprintln!("tick_bench: {error}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_rows_parse_and_the_program_holds_every_row() {
        let path = std::env::temp_dir().join("tick_bench_rows_test.csv");
        fs::write(&path, "0,150.0,100\n1,150.0,101\n2,150.0,102\n").expect("write");
        let rows = load_rows(path.to_str().unwrap(), 2).expect("two rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].i, 1);
        assert_eq!(rows[1].size, 101);
        let query = &queries()[3];
        let text = program(&rows, query);
        assert_eq!(text.matches("INSERT HYPERCELL Tick(").count(), 2);
        assert!(text.contains("AVG(t.price)"));
        let _ = fs::remove_file(path);
    }
}
