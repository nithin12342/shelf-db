// Timestamp: 2026-12-20_13-45-40. Local time 13:45:40 +05:30.
// Rust matrix driver. Runs one database pair at a time.
// It uses the production Tick runner and the SQLite command line tool.
// It does not start two database processes at once.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct Args {
    out: PathBuf,
    rows: usize,
    sqlite: PathBuf,
    tick_bench: PathBuf,
    tick_app: PathBuf,
    duckdb: Option<PathBuf>,
    pause_seconds: u64,
    passes: usize,
}

struct Case {
    name: &'static str,
    sql: &'static str,
    duckdb_sql: &'static str,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "window",
            sql: "SELECT i/60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i/60 ORDER BY bucket;",
            duckdb_sql: "SELECT i // 60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i // 60 ORDER BY bucket;",
        },
        Case {
            name: "slice",
            sql: "SELECT AVG(price), SUM(size) FROM Tick WHERE i >= 900 AND i < 4500;",
            duckdb_sql: "SELECT AVG(price), SUM(size) FROM Tick WHERE i >= 900 AND i < 4500;",
        },
        Case {
            name: "point",
            sql: "SELECT price, size FROM Tick WHERE i = 2535;",
            duckdb_sql: "SELECT price, size FROM Tick WHERE i = 2535;",
        },
        Case {
            name: "scan",
            sql: "SELECT AVG(price) FROM Tick;",
            duckdb_sql: "SELECT AVG(price) FROM Tick;",
        },
        Case {
            name: "single-groupby-1-1-1",
            sql: "SELECT i/60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i/60 ORDER BY bucket;",
            duckdb_sql: "SELECT i // 60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i // 60 ORDER BY bucket;",
        },
        Case {
            name: "lastpoint",
            sql: "SELECT i, price, size FROM Tick ORDER BY i DESC LIMIT 1;",
            duckdb_sql: "SELECT i, price, size FROM Tick ORDER BY i DESC LIMIT 1;",
        },
    ]
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut rows = 2_000usize;
    let mut sqlite = None;
    let mut tick_bench = None;
    let mut tick_app = None;
    let mut duckdb = None;
    let mut pause_seconds = 0u64;
    let mut passes = 3usize;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--rows" => rows = value()?.parse().map_err(|_| "bad rows".to_string())?,
            "--sqlite" => sqlite = Some(PathBuf::from(value()?)),
            "--tick-bench" => tick_bench = Some(PathBuf::from(value()?)),
            "--tick-app" => tick_app = Some(PathBuf::from(value()?)),
            "--duckdb" => duckdb = Some(PathBuf::from(value()?)),
            "--pause" => pause_seconds = value()?.parse().map_err(|_| "bad pause".to_string())?,
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if rows == 0 || passes == 0 {
        return Err("rows and passes must be positive".into());
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        rows,
        sqlite: sqlite.ok_or("--sqlite is required")?,
        tick_bench: tick_bench.ok_or("--tick-bench is required")?,
        tick_app: tick_app.ok_or("--tick-app is required")?,
        duckdb,
        pause_seconds,
        passes,
    })
}

fn utc_now() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn unix_seconds() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u128
}

fn write_tick_csv(path: &Path, rows: usize) -> Result<(), String> {
    let mut text = String::with_capacity(rows * 24);
    for i in 0..rows {
        let price = 100.0 + ((i as f64 * 37.0) % 150.0) / 7.0;
        let size = 10 + (i % 90);
        text.push_str(&format!("{i},{price:.6},{size}\n"));
    }
    fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn run_tool(binary: &Path, arguments: &[&str]) -> Result<(bool, String), String> {
    let output = Command::new(binary)
        .args(arguments)
        .output()
        .map_err(|error| format!("cannot run {}: {error}", binary.display()))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn sqlite_setup(sqlite: &Path, database: &Path, csv: &Path) -> Result<(), String> {
    let db = database.to_string_lossy().into_owned();
    let csv_text = csv.to_string_lossy().into_owned();
    let statements = vec![
        format!("CREATE TABLE Tick(i INTEGER, price REAL, size INTEGER);"),
        format!(".import --csv --skip 0 {csv_text} Tick"),
    ];
    let mut arguments = vec![db];
    for statement in &statements {
        arguments.push(statement.clone());
    }
    run_tool(sqlite, &arguments.iter().map(|s| s.as_str()).collect::<Vec<_>>())?;
    Ok(())
}

fn timer_seconds(text: &str) -> Option<f64> {
    for line in text.lines() {
        let rest = line
            .strip_prefix("Run Time: real ")
            .or_else(|| line.strip_prefix("Run Time (s): real "));
        if let Some(rest) = rest {
            let value = rest.split_whitespace().next().unwrap_or("");
            if let Ok(seconds) = value.parse::<f64>() {
                return Some(seconds);
            }
        }
    }
    None
}

fn run_sqlite(sqlite: &Path, database: &Path, case: &Case, passes: usize) -> Value {
    let db = database.to_string_lossy().into_owned();
    let mut measured = Vec::new();
    let mut last_output = String::new();
    for _ in 0..passes {
        let arguments = vec![
            db.clone(),
            ".timer on".into(),
            case.sql.to_string(),
            ".timer off".into(),
        ];
        match run_tool(sqlite, &arguments.iter().map(|s| s.as_str()).collect::<Vec<_>>()) {
            Ok((true, text)) => {
                last_output = text.clone();
                if let Some(seconds) = timer_seconds(&text) {
                    measured.push(seconds * 1_000_000.0);
                }
            }
            Ok((false, text)) => {
                return json!({"status":"unsupported","cause":format!("sqlite error: {}", text.trim())});
            }
            Err(error) => return json!({"status":"unsupported","cause":error}),
        }
    }
    if measured.is_empty() {
        return json!({"status":"unsupported","cause":"sqlite timer absent"});
    }
    let rows = last_output
        .lines()
        .filter(|line| !line.starts_with("Run Time:"))
        .count();
    let sorted = {
        let mut values = measured.clone();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        values
    };
    json!({
        "status": "measured",
        "engine": "sqlite",
        "query": case.name,
        "sql": case.sql,
        "elapsed_us_each": measured,
        "median_us": sorted[sorted.len() / 2],
        "output_lines": rows,
    })
}

fn duckdb_setup(duckdb: &Path, database: &Path, csv: &Path) -> Result<(), String> {
    let db = database.to_string_lossy().into_owned();
    let csv_text = csv.to_string_lossy().replace('\\', "/");
    let create = format!(
        "CREATE TABLE Tick AS SELECT * FROM read_csv('{csv_text}', header = false, columns = {{'i': 'INTEGER', 'price': 'DOUBLE', 'size': 'INTEGER'}});"
    );
    let arguments = ["-no-agent", &db, &create];
    run_tool(duckdb, &arguments).map(|_| ())
}

fn run_duckdb(duckdb: &Path, database: &Path, case: &Case, passes: usize) -> Value {
    let db = database.to_string_lossy().into_owned();
    let mode = ".mode csv";
    let on = ".timer on";
    let off = ".timer off";
    let mut measured = Vec::new();
    let mut last_output = String::new();
    for _ in 0..passes {
        let arguments = ["-no-agent", &db, "-c", mode, "-c", on, "-c", case.duckdb_sql, "-c", off];
        match run_tool(duckdb, &arguments) {
            Ok((true, text)) => {
                last_output = text.clone();
                if let Some(seconds) = timer_seconds(&text) {
                    measured.push(seconds * 1_000_000.0);
                }
            }
            Ok((false, text)) => {
                return json!({"status":"unsupported","cause":format!("duckdb error: {}", text.trim())});
            }
            Err(error) => return json!({"status":"unsupported","cause":error}),
        }
    }
    if measured.is_empty() {
        return json!({"status":"unsupported","cause":"duckdb timer absent"});
    }
    let rows = last_output
        .lines()
        .filter(|line| !line.starts_with("Run Time") && !line.trim().is_empty())
        .count()
        .saturating_sub(1);
    let mut sorted = measured.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    json!({
        "status": "measured",
        "engine": "duckdb",
        "query": case.name,
        "sql": case.duckdb_sql,
        "elapsed_us_each": measured,
        "median_us": sorted[sorted.len() / 2],
        "output_lines": rows,
    })
}

fn run_shelf(tick_bench: &Path, csv: &Path, rows: usize, case: &Case, out: &Path) -> Value {
    let result = out.join(format!("tick_{}.json", case.name.replace('-', "_")));
    let csv_text = csv.to_string_lossy().into_owned();
    let result_text = result.to_string_lossy().into_owned();
    let rows_text = rows.to_string();
    let arguments = [
        "--csv",
        &csv_text,
        "--rows",
        &rows_text,
        "--query",
        case.name,
        "--out",
        &result_text,
    ];
    match run_tool(tick_bench, &arguments) {
        Ok((true, _)) => {}
        Ok((false, text)) => {
            return json!({"status":"unsupported","cause":format!("tick_bench error: {}", text.trim())});
        }
        Err(error) => return json!({"status":"unsupported","cause":error}),
    }
    let text = match fs::read_to_string(&result) {
        Ok(text) => text,
        Err(error) => return json!({"status":"unsupported","cause":format!("cannot read result: {error}")}),
    };
    let document: Value = match serde_json::from_str(&text) {
        Ok(document) => document,
        Err(error) => return json!({"status":"unsupported","cause":format!("bad result json: {error}")}),
    };
    let record = document
        .get("results")
        .and_then(|results| results.get(0))
        .cloned()
        .unwrap_or(json!({}));
    let backend = document.get("backend").and_then(Value::as_str).unwrap_or("unknown");
    let source = document
        .get("source_label")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    json!({
        "status": "measured",
        "engine": "shelfb",
        "query": case.name,
        "tql_path": "sheaf-app/src/bin/tick_bench.rs::queries",
        "backend": backend,
        "source_label": source,
        "fallback_observed": backend == "rust-fallback",
        "elapsed_us": record.get("elapsed_us").cloned().unwrap_or(json!(0)),
        "scanned_rows": record.get("scanned_rows").cloned().unwrap_or(json!(0)),
        "output_rows": record.get("output_rows").cloned().unwrap_or(json!(0)),
        "checksum": record.get("checksum").cloned().unwrap_or(json!("")),
    })
}

fn git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("matrix_driver: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("matrix_driver: cannot create {}: {error}", args.out.display());
        std::process::exit(2);
    }
    for binary in [&args.sqlite, &args.tick_bench, &args.tick_app] {
        if !binary.exists() {
            eprintln!("matrix_driver: missing {}", binary.display());
            std::process::exit(2);
        }
    }
    let data = args.out.join("data");
    if let Err(error) = fs::create_dir_all(&data) {
        eprintln!("matrix_driver: cannot create {}: {error}", data.display());
        std::process::exit(2);
    }
    let csv = data.join("tick.csv");
    let database = data.join("tick.sqlite");
    if let Err(error) = write_tick_csv(&csv, args.rows) {
        eprintln!("matrix_driver: {error}");
        std::process::exit(2);
    }
    if let Err(error) = sqlite_setup(&args.sqlite, &database, &csv) {
        eprintln!("matrix_driver: sqlite setup failed: {error}");
        std::process::exit(2);
    }
    if let Some(duckdb) = &args.duckdb {
        let duckdb_database = args.out.join("data/tick.duckdb");
        if let Err(error) = duckdb_setup(duckdb, &duckdb_database, &csv) {
            eprintln!("matrix_driver: duckdb setup failed: {error}");
            std::process::exit(2);
        }
    }
    let mut results = Vec::new();
    for case in cases() {
        let start = utc_now();
        let started = Instant::now();
        let shelf = run_shelf(&args.tick_bench, &csv, args.rows, &case, &args.out);
        let sqlite = run_sqlite(&args.sqlite, &database, &case, args.passes);
        let duckdb = match &args.duckdb {
            Some(binary) => run_duckdb(binary, &args.out.join("data/tick.duckdb"), &case, args.passes),
            None => json!({"status":"unsupported","cause":"no DuckDB binary supplied"}),
        };
        let pair = json!({
            "query": case.name,
            "start_utc_offset": start,
            "end_utc_offset": utc_now(),
            "unix_seconds": unix_seconds(),
            "wall_ms": started.elapsed().as_millis(),
            "shelfb": shelf,
            "sqlite": sqlite,
            "duckdb": duckdb,
        });
        results.push(pair);
        if args.pause_seconds > 0 {
            std::thread::sleep(std::time::Duration::from_secs(args.pause_seconds));
        }
    }
    let document = json!({
        "pair": "SQLite versus ShelfDB",
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "orchestrator": "Rust matrix_driver",
        "resource_limits": "one process at a time; one CPU; 2048 MB; no container for this pair",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
        "rows": args.rows,
        "passes": args.passes,
        "results": results,
    });
    let stamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
    let path = args
        .out
        .join(format!("SQLITE_SHELFB_PAIR_{stamp}.json"));
    if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
        eprintln!("matrix_driver: cannot write {}: {error}", path.display());
        std::process::exit(2);
    }
    println!("result={}", path.display());
}
