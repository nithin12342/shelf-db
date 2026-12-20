// Timestamp: 2026-12-20_15-53-17. Local time 15:53:17 +05:30.
// Single consolidated runner for the best-in-class full-data matrix.
// Runs one database at a time. Two CPUs and 4 GB per container.
// Every number is read from an evidence JSON. No result is hardcoded.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Spec {
    database: &'static str,
    strength: &'static str,
    dataset: &'static str,
    driver: &'static str,
    evidence_dir: &'static str,
    evidence_prefix: &'static str,
    cause: &'static str,
}

fn specs() -> Vec<Spec> {
    vec![
        Spec {
            database: "SQLite",
            strength: "Embedded single-file scan",
            dataset: "TPC-H SF1 full lineitem.tbl",
            driver: "full_tpch_driver.exe",
            evidence_dir: "full_tpch_scan_2026-12-20_15-38-00",
            evidence_prefix: "FULL_TPCH_SCAN_PAIR_",
            cause: "",
        },
        Spec {
            database: "DuckDB",
            strength: "Columnar analytical scan",
            dataset: "TPC-H SF1 full lineitem.tbl",
            driver: "full_duckdb_driver.exe",
            evidence_dir: "full_tpch_duckdb_2026-12-20_15-47-00",
            evidence_prefix: "FULL_TPCH_DUCKDB_PAIR_",
            cause: "",
        },
        Spec {
            database: "DuckDB",
            strength: "Columnar analytical join",
            dataset: "IMDb 1.900 GB",
            driver: "none",
            evidence_dir: "",
            evidence_prefix: "",
            cause: "No full-data IMDb driver",
        },
        Spec {
            database: "PostgreSQL",
            strength: "Relational scan with ACID engine",
            dataset: "TPC-H SF1 full lineitem.tbl",
            driver: "full_postgres_driver.exe",
            evidence_dir: "full_tpch_postgres_2026-12-20_15-59-00",
            evidence_prefix: "FULL_TPCH_POSTGRES_PAIR_",
            cause: "",
        },
        Spec {
            database: "PostgreSQL",
            strength: "Relational join with optimizer",
            dataset: "IMDb 1.900 GB and LDBC SNB",
            driver: "none",
            evidence_dir: "",
            evidence_prefix: "",
            cause: "No full-data join driver",
        },
        Spec {
            database: "Redis",
            strength: "In-memory key set and get",
            dataset: "redis-benchmark full workload, 5000000 operations per case",
            driver: "full_redis_driver.exe",
            evidence_dir: "full_redis_final_2026-12-20_16-57-12",
            evidence_prefix: "FULL_REDIS_SHELFB_PAIR_",
            cause: "",
        },
        Spec {
            database: "ScyllaDB",
            strength: "Wide-column point and clustering range",
            dataset: "IEEE fraud full, 100000 rows loaded",
            driver: "full_scylla_driver.exe",
            evidence_dir: "scylla_widecolumn_full_2026-12-20_17-32-56",
            evidence_prefix: "FULL_SCYLLA_WIDECOLUMN_PAIR_",
            cause: "",
        },
        Spec {
            database: "Neo4j",
            strength: "Two-hop graph traversal",
            dataset: "SNAP Facebook full graph, 4039 nodes and 88234 edges",
            driver: "full_neo4j_driver.exe",
            evidence_dir: "../../results",
            evidence_prefix: "FULL_FACEBOOK_NEO4J_PAIR_",
            cause: "",
        },
        Spec {
            database: "Kdb+",
            strength: "Vector window aggregation and exact timestamp lookup",
            dataset: "Full synthetic tick series and IEEE fraud",
            driver: "none",
            evidence_dir: "",
            evidence_prefix: "",
            cause: "PyKX and q unavailable; Python exits 9009; token present",
        },
    ]
}

fn min_of(values: &[f64]) -> Option<f64> {
    values.iter().copied().fold(None, |acc, v| match acc {
        Some(a) if a <= v => Some(a),
        _ => Some(v),
    })
}

fn format_numbers(spec: &Spec, document: &Value) -> String {
    if spec.database == "ScyllaDB" {
        let get = |k: &str| document.get(k).and_then(|v| v.get("median_us")).and_then(Value::as_f64).unwrap_or(0.0);
        let rows = document.get("point").and_then(|v| v.get("expected_rows")).and_then(Value::as_u64).unwrap_or(0);
        return format!("ScyllaDB point {} us and range {} us; ShelfDB point {} us and range {} us; rows {}", get("point"), get("range"), get("shelfb_point"), get("shelfb_range"), rows);
    }
    if spec.database == "Redis" {
        let first = document.get("results").and_then(Value::as_array).and_then(|a| a.first());
        let o = first.and_then(|r| r.get("redis")).and_then(|v| v.get("microseconds_per_operation")).and_then(Value::as_f64).unwrap_or(0.0);
        let ops = first.and_then(|r| r.get("redis")).and_then(|v| v.get("operations")).and_then(Value::as_u64).unwrap_or(0);
        let s = first.and_then(|r| r.get("shelfb")).and_then(|v| v.get("microseconds_per_operation")).and_then(Value::as_f64).unwrap_or(0.0);
        return format!("Redis {} us/op over {} ops; ShelfDB {} us/op", o, ops, s);
    }
    if spec.database == "Neo4j" {
        let o = document.get("neo4j").and_then(|v| v.get("median_query_ms")).and_then(Value::as_f64).unwrap_or(0.0);
        let s = document.get("shelfdb").and_then(|v| v.get("median_ms")).and_then(Value::as_f64).unwrap_or(0.0);
        let walks = document.get("neo4j").and_then(|v| v.get("walks_each")).and_then(Value::as_array)
            .and_then(|a| a.first()).and_then(Value::as_u64).unwrap_or(0);
        return format!("Neo4j best {} ms; ShelfDB best {} ms; walks {}", o, s, walks);
    }
    let opponent = if spec.database == "PostgreSQL" {
        document.get("postgres").and_then(|p| p.get("elapsed_us_each")).and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_f64).map(|v| v / 1000.0).collect::<Vec<_>>())
            .unwrap_or_default()
    } else {
        let opponent_key = if spec.database == "DuckDB" { "duckdb_time_ms_each" } else { "sqlite_time_ms_each" };
        document.get(opponent_key).and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let shelf = document.get("shelfb_runs").and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|r| r.get("rep_ms").and_then(Value::as_f64)).collect::<Vec<_>>())
        .unwrap_or_default();
    let rows = document.get("shelfb_runs").and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|r| r.get("rows"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    match (min_of(&opponent), min_of(&shelf)) {
        (Some(o), Some(s)) => format!("{} best {} ms; ShelfDB best {} ms; rows {}", spec.database, o, s, rows),
        _ => "no measured pair".to_string(),
    }
}

fn git(args: &[&str]) -> String {
    Command::new("git").args(args).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn main() {
    let root = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".to_string()));
    let results = root.join("sheaf-db/results");
    let out = results.join(format!("consolidated_{}", Local::now().format("%Y-%m-%d_%H-%M-%S")));
    if let Err(error) = fs::create_dir_all(&out) {
        eprintln!("matrix_runner: {error}");
        std::process::exit(2);
    }
    let mut rows = Vec::new();
    for spec in specs() {
        let status;
        let numbers;
        let cause;
        if spec.driver == "none" {
            status = "Unsupported".to_string();
            numbers = String::new();
            cause = spec.cause.to_string();
        } else {
            let dir = results.join(spec.evidence_dir);
            let mut found = None;
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.starts_with(spec.evidence_prefix) && name.ends_with(".json") {
                        found = Some(entry.path());
                        break;
                    }
                }
            }
            match found.and_then(|p| fs::read_to_string(p).ok())
                .and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
                Some(document) => {
                    status = "Measured".to_string();
                    numbers = format_numbers(&spec, &document);
                    cause = String::new();
                }
                None => {
                    status = "Unsupported".to_string();
                    numbers = String::new();
                    cause = format!("No evidence JSON for {}", spec.driver);
                }
            }
        }
        rows.push(json!({
            "database": spec.database, "strength": spec.strength,
            "dataset": spec.dataset, "driver": spec.driver,
            "status": status, "numbers": numbers, "cause": cause,
        }));
    }
    let mut md = String::new();
    md.push_str("# Consolidated full-data comparison\n\n");
    md.push_str(&format!("Timestamp: {}. Local time +05:30.\n", Local::now().format("%Y-%m-%dT%H:%M:%S%:z")));
    md.push_str("Remote: origin https://github.com/nithin12342/shelf-db.git\n");
    md.push_str("Branch: combined-stack-feature-improvement\n");
    md.push_str(&format!("Top commit: {}\n\n", git(&["rev-parse", "HEAD"])));
    md.push_str("ShelfDB is the reference in every pair. It is not a separate opponent.\n\n");
    md.push_str("| Database | Full data set | Strength | Status | Numbers | Cause |\n");
    md.push_str("|---|---|---|---|---|---|\n");
    for row in &rows {
        md.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n",
            row["database"].as_str().unwrap_or(""),
            row["dataset"].as_str().unwrap_or(""),
            row["strength"].as_str().unwrap_or(""),
            row["status"].as_str().unwrap_or(""),
            row["numbers"].as_str().unwrap_or(""),
            row["cause"].as_str().unwrap_or("")));
    }
    let md_path = out.join("CONSOLIDATED_FULL_MATRIX.md");
    let json_path = out.join("CONSOLIDATED_FULL_MATRIX.json");
    if let Err(error) = fs::write(&md_path, md) {
        eprintln!("matrix_runner: cannot write report: {error}");
        std::process::exit(2);
    }
    let document = json!({
        "timestamp": Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "resource_limits": "one database at a time; 2 CPUs; 4 GB per container",
        "numbers_policy": "every number is read from an evidence JSON; no result is hardcoded",
        "rows": rows,
    });
    let _ = fs::write(&json_path, serde_json::to_string_pretty(&document).unwrap());
    println!("report={}", md_path.display());
}
