// Timestamp: 2026-12-20_15-45-38. Local time 15:45:38 +05:30.
// Full TPC-H SF1 scan pair: DuckDB versus ShelfDB.
// Uses the complete 6,001,215-row lineitem.tbl. One path at a time.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Args {
    out: PathBuf,
    lineitem: PathBuf,
    duckdb: PathBuf,
    shelf_bench: PathBuf,
    passes: usize,
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut lineitem = None;
    let mut duckdb = None;
    let mut shelf_bench = None;
    let mut passes = 3usize;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--lineitem" => lineitem = Some(PathBuf::from(value()?)),
            "--duckdb" => duckdb = Some(PathBuf::from(value()?)),
            "--shelf-bench" => shelf_bench = Some(PathBuf::from(value()?)),
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        lineitem: lineitem.ok_or("--lineitem is required")?,
        duckdb: duckdb.ok_or("--duckdb is required")?,
        shelf_bench: shelf_bench.ok_or("--shelf-bench is required")?,
        passes,
    })
}

fn run(binary: &Path, arguments: &[&str]) -> Result<(bool, String), String> {
    let output = Command::new(binary).args(arguments).output()
        .map_err(|e| format!("cannot run {}: {e}", binary.display()))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn git(args: &[&str]) -> String {
    Command::new("git").args(args).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn timer_ms(text: &str) -> Option<f64> {
    for line in text.lines() {
        for prefix in ["Run Time: real ", "Run Time (s): real "] {
            if let Some(rest) = line.strip_prefix(prefix) {
                if let Some(v) = rest.split_whitespace().next() {
                    if let Ok(seconds) = v.parse::<f64>() { return Some(seconds * 1000.0); }
                }
            }
        }
    }
    None
}

fn shelf(text: &str) -> Value {
    let mut rows = 0u64;
    let mut load_s = 0.0;
    let mut rep_ms = 0.0;
    let mut sum = 0.0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("scan_load:") {
            for part in rest.split_whitespace() {
                if let Some(v) = part.strip_prefix("rows=") { rows = v.parse().unwrap_or(0); }
                if let Some(v) = part.strip_prefix("load_s=") { load_s = v.parse().unwrap_or(0.0); }
            }
        }
        if let Some(rest) = line.strip_prefix("scan_sum:") {
            for part in rest.split_whitespace() {
                if let Some(v) = part.strip_prefix("rep_ms=") { rep_ms = v.parse().unwrap_or(0.0); }
                if let Some(v) = part.strip_prefix("sum=") { sum = v.parse().unwrap_or(0.0); }
            }
        }
    }
    json!({"status":"measured","rows":rows,"load_s":load_s,"rep_ms":rep_ms,"sum":sum})
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => { eprintln!("full_duckdb_driver: {error}"); std::process::exit(2); }
    };
    for binary in [&args.duckdb, &args.shelf_bench] {
        if !binary.exists() { eprintln!("missing {}", binary.display()); std::process::exit(2); }
    }
    if !args.lineitem.exists() { eprintln!("missing {}", args.lineitem.display()); std::process::exit(2); }
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_duckdb_driver: {error}"); std::process::exit(2);
    }
    let start = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    let db = args.out.join("tpch_sf1.duckdb").to_string_lossy().into_owned();
    let tbl = args.lineitem.to_string_lossy().replace('\\', "/");
    let columns = "{'f1':'VARCHAR','f2':'VARCHAR','f3':'VARCHAR','f4':'VARCHAR','f5':'VARCHAR','f6':'VARCHAR','f7':'VARCHAR','f8':'VARCHAR','f9':'VARCHAR','f10':'VARCHAR','f11':'VARCHAR','f12':'VARCHAR','f13':'VARCHAR','f14':'VARCHAR','f15':'VARCHAR','f16':'VARCHAR'}";
    let create = format!("CREATE TABLE lineitem AS SELECT * FROM read_csv('{tbl}', delim='|', header=false, columns={columns});");
    match run(&args.duckdb, &["-no-agent", &db, &create]) {
        Ok((true, _)) => {}
        Ok((false, text)) => { eprintln!("duckdb load failed: {}", text.trim()); std::process::exit(2); }
        Err(error) => { eprintln!("{error}"); std::process::exit(2); }
    }
    let query = "SELECT SUM(CAST(f6 AS DOUBLE) * (1.0 - CAST(f7 AS DOUBLE))), COUNT(*) FROM lineitem;";
    let mut duckdb_ms = Vec::new();
    let mut duckdb_out = String::new();
    for _ in 0..args.passes {
        let on = ".timer on";
        let off = ".timer off";
        let mode = ".mode csv";
        match run(&args.duckdb, &["-no-agent", &db, "-c", mode, "-c", on, "-c", query, "-c", off]) {
            Ok((true, text)) => {
                duckdb_out = text.clone();
                if let Some(ms) = timer_ms(&text) { duckdb_ms.push(ms); }
            }
            Ok((false, text)) => { eprintln!("duckdb query failed: {}", text.trim()); std::process::exit(2); }
            Err(error) => { eprintln!("{error}"); std::process::exit(2); }
        }
    }
    let lineitem_text = args.lineitem.to_string_lossy().into_owned();
    let mut shelf_runs = Vec::new();
    for _ in 0..args.passes {
        match run(&args.shelf_bench, &["--lineitem", &lineitem_text]) {
            Ok((true, text)) => shelf_runs.push(shelf(&text)),
            Ok((false, text)) => shelf_runs.push(json!({"status":"unsupported","cause":text.trim()})),
            Err(error) => shelf_runs.push(json!({"status":"unsupported","cause":error})),
        }
    }
    let document = json!({
        "pair": "Full TPC-H SF1 scan: DuckDB versus ShelfDB",
        "dataset": "TPC-H scale factor 1, full lineitem.tbl, 6,001,215 rows",
        "start_utc_offset": start,
        "end_utc_offset": Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "resource_limits": "one path at a time; 2 CPUs; 4 GB; no parallel engines",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
        "sql": query,
        "tql_source": "sheaf-engine/src/bin/tpch_scan_bench.rs full-slab scan",
        "duckdb_time_ms_each": duckdb_ms,
        "duckdb_output": duckdb_out.lines().filter(|l| !l.starts_with("Run Time")).take(3).collect::<Vec<_>>(),
        "shelfb_runs": shelf_runs,
    });
    let path = args.out.join(format!("FULL_TPCH_DUCKDB_PAIR_{}.json", Local::now().format("%Y-%m-%d_%H-%M-%S")));
    if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
        eprintln!("cannot write evidence: {error}"); std::process::exit(2);
    }
    println!("result={}", path.display());
}
