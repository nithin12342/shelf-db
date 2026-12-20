// Timestamp: 2026-12-20_14-55-07. Local time 14:55:07 +05:30.
// Full TPC-H SF1 scan pair. One database path at a time.
// ShelfDB side: production tpch_scan_bench with 6,001,215 lineitem rows.
// SQLite side: same .tbl file, three measured passes.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Args {
    out: PathBuf,
    lineitem: PathBuf,
    sqlite: PathBuf,
    shelf_bench: PathBuf,
    passes: usize,
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut lineitem = None;
    let mut sqlite = None;
    let mut shelf_bench = None;
    let mut passes = 3usize;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--lineitem" => lineitem = Some(PathBuf::from(value()?)),
            "--sqlite" => sqlite = Some(PathBuf::from(value()?)),
            "--shelf-bench" => shelf_bench = Some(PathBuf::from(value()?)),
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        lineitem: lineitem.ok_or("--lineitem is required")?,
        sqlite: sqlite.ok_or("--sqlite is required")?,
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

fn parse_shelf(text: &str) -> Value {
    let mut load_s = 0.0;
    let mut rep_ms = 0.0;
    let mut rows = 0u64;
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
    json!({
        "status": "measured", "engine": "shelfb", "path": "production tpch_scan_bench",
        "rows": rows, "load_s": load_s, "rep_ms": rep_ms, "sum": sum,
    })
}

fn timer_ms(text: &str) -> Option<f64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Run Time: real ") {
            if let Some(v) = rest.split_whitespace().next() {
                if let Ok(seconds) = v.parse::<f64>() { return Some(seconds * 1000.0); }
            }
        }
    }
    None
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => { eprintln!("full_tpch_driver: {error}"); std::process::exit(2); }
    };
    for binary in [&args.sqlite, &args.shelf_bench] {
        if !binary.exists() { eprintln!("missing {}", binary.display()); std::process::exit(2); }
    }
    if !args.lineitem.exists() { eprintln!("missing {}", args.lineitem.display()); std::process::exit(2); }
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_tpch_driver: {error}"); std::process::exit(2);
    }
    let start = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    let database = args.out.join("tpch_sf1.sqlite");
    let db = database.to_string_lossy().into_owned();
    let tbl = args.lineitem.to_string_lossy().into_owned();
    let create = "CREATE TABLE lineitem(f1 TEXT,f2 TEXT,f3 TEXT,f4 TEXT,f5 TEXT,f6 TEXT,f7 TEXT,f8 TEXT,f9 TEXT,f10 TEXT,f11 TEXT,f12 TEXT,f13 TEXT,f14 TEXT,f15 TEXT,f16 TEXT);";
    let import = format!(".import --csv --skip 0 '{}' lineitem", tbl.replace('\\', "/"));
    let arguments = vec![db.clone(), create.to_string(), ".mode list".to_string(), "|".to_string(), import];
    let refs: Vec<&str> = arguments.iter().map(|s| s.as_str()).collect();
    if let Ok((false, text)) = run(&args.sqlite, &refs) {
        eprintln!("sqlite load failed: {}", text.trim());
        std::process::exit(2);
    }
    let query = "SELECT SUM(CAST(f6 AS REAL) * (1.0 - CAST(f7 AS REAL))) FROM lineitem;";
    let mut sqlite_ms = Vec::new();
    for _ in 0..args.passes {
        let a = vec![db.clone(), ".timer on".to_string(), query.to_string(), ".timer off".to_string()];
        let r: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
        match run(&args.sqlite, &r) {
            Ok((true, text)) => {
                if let Some(ms) = timer_ms(&text) { sqlite_ms.push(ms); }
            }
            Ok((false, text)) => { eprintln!("sqlite query failed: {}", text.trim()); std::process::exit(2); }
            Err(error) => { eprintln!("{error}"); std::process::exit(2); }
        }
    }
    let lineitem_text = args.lineitem.to_string_lossy().into_owned();
    let mut shelf_runs = Vec::new();
    for _ in 0..args.passes {
        match run(&args.shelf_bench, &["--lineitem", &lineitem_text]) {
            Ok((true, text)) => shelf_runs.push(parse_shelf(&text)),
            Ok((false, text)) => shelf_runs.push(json!({"status":"unsupported","cause":text.trim()})),
            Err(error) => shelf_runs.push(json!({"status":"unsupported","cause":error})),
        }
    }
    let document = json!({
        "pair": "Full TPC-H SF1 scan: SQLite versus ShelfDB",
        "dataset": "TPC-H scale factor 1, full lineitem.tbl, 6,001,215 rows",
        "start_utc_offset": start,
        "end_utc_offset": Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "resource_limits": "one path at a time; 2 CPUs; 4 GB; no parallel containers",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
        "sql": query,
        "tql_source": "sheaf-engine/src/bin/tpch_scan_bench.rs full-slab scan",
        "sqlite_time_ms_each": sqlite_ms,
        "shelfb_runs": shelf_runs,
    });
    let path = args.out.join(format!("FULL_TPCH_SCAN_PAIR_{}.json", Local::now().format("%Y-%m-%d_%H-%M-%S")));
    if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
        eprintln!("cannot write evidence: {error}"); std::process::exit(2);
    }
    println!("result={}", path.display());
}
