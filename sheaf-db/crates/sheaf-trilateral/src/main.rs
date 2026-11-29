//! sheaf-trilateral - Rust-only trilateral benchmark orchestrator.
//! Timestamp: 2026-11-29_17-12-16 +05:30.
//! Remote: origin https://github.com/nithin12342/shelf-db.git
//! Branch: combined-stack-feature-improvement.
//! This crate replaces all Python orchestration. No Python runs here.

mod checksum;
mod external;
mod queries;

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const TIMESTAMP: &str = "2026-11-29_17-12-16 +05:30";
const REMOTE: &str = "origin https://github.com/nithin12342/shelf-db.git";
const BRANCH: &str = "combined-stack-feature-improvement";
const TOP_COMMIT: &str = "c24b9595c01d845b4c77b8646f714b18b5fd76b5";
const DB: &str = "data/shelf_synthetic";

struct RunResult {
    ok: bool,
    error: Option<String>,
    rows: usize,
    canonical: String,
    hash: String,
    rendered_tql: Option<String>,
    elapsed_us: u64,
    wall_us: f64,
    backends: Value,
    stats: Value,
}

/// Run one ShelfDB command and capture every metric it reports.
fn run(binary: &Path, language: &str, text: &str) -> RunResult {
    let started = Instant::now();
    let output = Command::new(binary)
        .args(["--db", DB, language, text])
        .output()
        .expect("spawn ShelfDB");
    let wall_us = started.elapsed().as_secs_f64() * 1e6;
    if !output.status.success() {
        return RunResult {
            ok: false,
            error: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            rows: 0,
            canonical: String::new(),
            hash: String::new(),
            rendered_tql: None,
            elapsed_us: 0,
            wall_us,
            backends: Value::Null,
            stats: Value::Null,
        };
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let doc: Value = serde_json::from_str(&stdout).expect("parse ShelfDB JSON");
    if doc["ok"].as_bool() != Some(true) {
        return RunResult {
            ok: false,
            error: doc["error"].as_str().map(|s| s.to_string()),
            rows: 0,
            canonical: String::new(),
            hash: String::new(),
            rendered_tql: None,
            elapsed_us: 0,
            wall_us,
            backends: doc["backends"].clone(),
            stats: Value::Null,
        };
    }
    let result = &doc["results"][0];
    let (canonical, hash) = checksum::of_rows(&result["rows"]);
    RunResult {
        ok: true,
        error: None,
        rows: result["rows"].as_array().map_or(0, |a| a.len()),
        canonical,
        hash,
        rendered_tql: result["tql"].as_str().map(|s| s.to_string()),
        elapsed_us: result["stats"]["elapsed_us"].as_u64().unwrap_or(0),
        wall_us,
        backends: doc["backends"].clone(),
        stats: result["stats"].clone(),
    }
}

/// Build one result record for a query, variant, and mode.
fn record(query: &str, variant: &str, mode: &str, result: &RunResult) -> Value {
    json!({
        "query": query,
        "side": variant,
        "mode": mode,
        "status": if result.ok { "pass" } else { "unsupported" },
        "error": result.error,
        "rows": result.rows,
        "checksum_blake3": result.hash,
        "canonical": result.canonical,
        "rendered_tql": result.rendered_tql,
        "elapsed_us": result.elapsed_us,
        "wall_us": result.wall_us,
        "backends": result.backends,
        "stats": result.stats,
    })
}

fn main() {
    let cwd = std::env::current_dir().expect("current directory");
    let out_dir: PathBuf = cwd.join("results").join("trilateral_2026-11-29_17-12-16");
    fs::create_dir_all(&out_dir).expect("create output directory");
    let binaries = [
        ("pure_rust", out_dir.join("bin/shelfb_pure_rust.exe")),
        ("multistack", out_dir.join("bin/shelfb_multistack.exe")),
    ];

    let mut records: Vec<Value> = Vec::new();
    let mut completed = 0usize;
    let mut failed = 0usize;

    for (variant, binary) in &binaries {
        assert!(binary.exists(), "missing binary {}", binary.display());
        for query in queries::all() {
            let sql_run = run(binary, "sql", query.sql);
            if sql_run.ok {
                completed += 1;
            } else {
                failed += 1;
            }
            records.push(record(query.id, variant, "SQL compatibility layer", &sql_run));

            if let Some(tql) = &sql_run.rendered_tql {
                let dql_run = run(binary, "tql", tql);
                if dql_run.ok {
                    completed += 1;
                } else {
                    failed += 1;
                }
                let mut rec = record(query.id, variant, "native DQL", &dql_run);
                let parity = dql_run.ok && dql_run.hash == sql_run.hash;
                rec["parity"] = json!(parity);
                rec["sql_checksum_blake3"] = json!(sql_run.hash);
                records.push(rec);
            }
        }
    }

    let external = external::collect(&cwd.join("results"));
    for row in &external {
        records.push(external::to_json(row));
    }

    let doc = json!({
        "pair": "Trilateral comparison, current benchmark corpus",
        "timestamp": TIMESTAMP,
        "remote": REMOTE,
        "branch": BRANCH,
        "top_commit": TOP_COMMIT,
        "orchestrator": "Rust only, no Python",
        "entities": [
            "pure Rust ShelfDB, force-fallback build",
            "multi-stack ShelfDB, native Zig, C11, C++23 build",
            "external databases from the current benchmark cycle"
        ],
        "counts": {
            "shelfb_completed": completed,
            "shelfb_failed": failed,
            "external_rows": external.len(),
            "total_records": records.len()
        },
        "measurement_note": "ShelfDB elapsed_us is in-process. wall_us is process wall time. External elapsed_us includes process startup. The setups are not identical.",
        "results": records,
    });
    let path = out_dir.join("result_rust_2026-11-29_17-12-16.json");
    fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).expect("write result");
    println!("completed={completed} failed={failed} external={} records={}", external.len(), records.len());
    println!("result={}", path.display());
}
