// Timestamp: 2026-12-20_14-11-00. Local time 14:11:00 +05:30.
// PostgreSQL versus ShelfDB pair driver. Runs one container at a time.
// The container runtime is youki, written in Rust. Podman is the client.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicU64, Ordering};

static UNIT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unit_name() -> String {
    format!("shelfbench-podman-{}-{}", std::process::id(), UNIT_SEQUENCE.fetch_add(1, Ordering::Relaxed))
}

const RUNTIME: &str = "/usr/local/bin/youki";
const IMAGE: &str = "docker.io/library/postgres:16-alpine";
const PORT: &str = "55432:5432";
const PASSWORD: &str = "shelfbench";

struct Args {
    out: PathBuf,
    rows: usize,
    tick_bench: PathBuf,
    passes: usize,
    pause: u64,
}

struct Case {
    name: &'static str,
    sql: &'static str,
}

fn cases() -> Vec<Case> {
    vec![
        Case { name: "window", sql: "SELECT i/60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i/60 ORDER BY bucket;" },
        Case { name: "slice", sql: "SELECT AVG(price), SUM(size) FROM Tick WHERE i >= 900 AND i < 4500;" },
        Case { name: "point", sql: "SELECT price, size FROM Tick WHERE i = 2535;" },
        Case { name: "scan", sql: "SELECT AVG(price) FROM Tick;" },
        Case { name: "single-groupby-1-1-1", sql: "SELECT i/60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i/60 ORDER BY bucket;" },
        Case { name: "lastpoint", sql: "SELECT i, price, size FROM Tick ORDER BY i DESC LIMIT 1;" },
    ]
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut rows = 5000usize;
    let mut tick_bench = None;
    let mut passes = 3usize;
    let mut pause = 0u64;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--rows" => rows = value()?.parse().map_err(|_| "bad rows".to_string())?,
            "--tick-bench" => tick_bench = Some(PathBuf::from(value()?)),
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            "--pause" => pause = value()?.parse().map_err(|_| "bad pause".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if rows == 0 || passes == 0 { return Err("rows and passes must be positive".into()); }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        rows,
        tick_bench: tick_bench.ok_or("--tick-bench is required")?,
        passes,
        pause,
    })
}

fn stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn write_csv(path: &Path, rows: usize) -> Result<(), String> {
    let mut text = String::with_capacity(rows * 24);
    for i in 0..rows {
        text.push_str(&format!("{i},{:.6},{}\n", 100.0 + ((i as f64 * 37.0) % 150.0) / 7.0, 10 + (i % 90)));
    }
    fs::write(path, text).map_err(|e| format!("cannot write csv: {e}"))
}

fn wsl(arguments: &[&str]) -> Result<(bool, String), String> {
    let mut command = Command::new("wsl");
    command.args(["-d", "Ubuntu-22.04", "--"]);
    command.args(arguments);
    let output = command.output().map_err(|e| format!("cannot run wsl: {e}"))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn podman(arguments: &[&str]) -> Result<(bool, String), String> {
    let unit = unit_name();
    let mut all = vec!["systemd-run", "--scope", "--collect", "--unit", &unit, "podman", "--runtime", RUNTIME];
    all.extend_from_slice(arguments);
    wsl(&all)
}

fn podman_stdin(arguments: &[&str], input: &str) -> Result<(bool, String), String> {
    let unit = unit_name();
    let mut all = vec!["systemd-run", "--scope", "--collect", "--unit", &unit, "podman", "--runtime", RUNTIME];
    all.extend_from_slice(arguments);
    let mut command = Command::new("wsl");
    command.args(["-d", "Ubuntu-22.04", "--"]);
    command.args(&all);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|e| format!("cannot spawn wsl: {e}"))?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(input.as_bytes()).map_err(|e| format!("cannot write stdin: {e}"))?;
    }
    let output = child.wait_with_output().map_err(|e| format!("cannot wait: {e}"))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn start_container(name: &str) -> Result<(), String> {
    let password = format!("POSTGRES_PASSWORD={PASSWORD}");
    let args = [
        "run", "-d", "--name", name, "--cpus", "2", "--memory", "4g",
        "-e", &password, "-p", PORT, IMAGE,
    ];
    let (ok, text) = podman(&args)?;
    if !ok { return Err(format!("container start failed: {}", text.trim())); }
    for _ in 0..180 {
        let (ready, _) = podman(&["exec", name, "pg_isready", "-U", "postgres"])
            .unwrap_or((false, String::new()));
        if ready { return Ok(()); }
        thread::sleep(Duration::from_millis(500));
    }
    Err("container did not become ready".into())
}

fn load_data(name: &str, csv_text: &str) -> Result<(), String> {
    let ddl = "CREATE TABLE Tick(i INTEGER, price DOUBLE PRECISION, size INTEGER);";
    let (ok, text) = podman(&["exec", name, "psql", "-U", "postgres", "-c", ddl])?;
    if !ok { return Err(format!("ddl failed: {}", text.trim())); }
    let copy = "COPY Tick FROM STDIN WITH (FORMAT csv);";
    let args = ["exec", "-i", name, "psql", "-U", "postgres", "-c", copy];
    let (ok, text) = podman_stdin(&args, csv_text)?;
    if !ok { return Err(format!("copy failed: {}", text.trim())); }
    Ok(())
}

fn row_count(name: &str) -> Result<String, String> {
    let sql = "SELECT COUNT(*) FROM Tick;";
    let (ok, text) = podman(&["exec", name, "psql", "-U", "postgres", "-At", "-c", sql])?;
    if !ok { return Err(format!("count failed: {}", text.trim())); }
    Ok(text.trim().to_string())
}

fn timing_us(text: &str) -> Option<f64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Time: ") {
            let value = rest.split_whitespace().next().unwrap_or("");
            if let Ok(ms) = value.parse::<f64>() { return Some(ms * 1000.0); }
        }
    }
    None
}

fn run_query(name: &str, case: &Case, passes: usize) -> Value {
    let on = "\\timing on";
    let off = "\\timing off";
    let mut measured = Vec::new();
    let mut last = String::new();
    for _ in 0..passes {
        let args = [
            "exec", name, "psql", "-U", "postgres", "-P", "pager=off",
            "-c", on, "-c", case.sql, "-c", off,
        ];
        match podman(&args) {
            Ok((true, text)) => {
                last = text.clone();
                if let Some(us) = timing_us(&text) { measured.push(us); }
            }
            Ok((false, text)) => return json!({"status":"unsupported","cause":format!("psql error: {}", text.trim())}),
            Err(error) => return json!({"status":"unsupported","cause":error}),
        }
    }
    if measured.is_empty() { return json!({"status":"unsupported","cause":"no psql timing"}); }
    let lines = last.lines().filter(|line| {
        !line.starts_with("Time:") && !line.starts_with("Timing") && !line.trim().is_empty()
    }).count();
    let mut sorted = measured.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    json!({
        "status": "measured", "engine": "postgresql", "query": case.name,
        "sql": case.sql, "elapsed_us_each": measured,
        "median_us": sorted[sorted.len() / 2], "output_lines": lines,
    })
}

fn run_shelf(binary: &Path, csv: &Path, rows: usize, case: &Case, out: &Path) -> Value {
    let result = out.join(format!("pg_shelf_{}.json", case.name.replace('-', "_")));
    let csv_text = csv.to_string_lossy().into_owned();
    let result_text = result.to_string_lossy().into_owned();
    let rows_text = rows.to_string();
    let args = ["--csv", &csv_text, "--rows", &rows_text, "--query", case.name, "--out", &result_text];
    let output = Command::new(binary).args(args).output();
    let output = match output {
        Ok(output) => output,
        Err(error) => return json!({"status":"unsupported","cause":format!("cannot run tick_bench: {error}")}),
    };
    if !output.status.success() {
        return json!({"status":"unsupported","cause":String::from_utf8_lossy(&output.stderr).trim().to_string()});
    }
    let text = match fs::read_to_string(&result) {
        Ok(text) => text,
        Err(error) => return json!({"status":"unsupported","cause":format!("cannot read result: {error}")}),
    };
    let doc: Value = match serde_json::from_str(&text) {
        Ok(doc) => doc,
        Err(error) => return json!({"status":"unsupported","cause":format!("bad json: {error}")}),
    };
    let record = doc.get("results").and_then(|v| v.get(0)).cloned().unwrap_or(json!({}));
    let backend = doc.get("backend").and_then(Value::as_str).unwrap_or("unknown");
    json!({
        "status": "measured", "engine": "shelfb", "query": case.name,
        "backend": backend, "fallback_observed": backend == "rust-fallback",
        "elapsed_us": record.get("elapsed_us").cloned().unwrap_or(json!(0)),
        "output_rows": record.get("output_rows").cloned().unwrap_or(json!(0)),
        "checksum": record.get("checksum").cloned().unwrap_or(json!("")),
    })
}

fn git(args: &[&str]) -> String {
    Command::new("git").args(args).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => { eprintln!("postgres_driver: {error}"); std::process::exit(2); }
    };
    if !args.tick_bench.exists() {
        eprintln!("postgres_driver: missing {}", args.tick_bench.display());
        std::process::exit(2);
    }
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("postgres_driver: {error}");
        std::process::exit(2);
    }
    let csv = args.out.join("tick.csv");
    if let Err(error) = write_csv(&csv, args.rows) {
        eprintln!("postgres_driver: {error}");
        std::process::exit(2);
    }
    let csv_text = match fs::read_to_string(&csv) {
        Ok(text) => text,
        Err(error) => { eprintln!("postgres_driver: {error}"); std::process::exit(2); }
    };
    let name = format!("shelfbench_pg_{}_{}", Local::now().format("%H%M%S"), std::process::id());
    let mut results = Vec::new();
    let start = stamp();
    let started = Instant::now();
    let mut run_error = None;
    match start_container(&name).and_then(|_| load_data(&name, &csv_text)).and_then(|_| row_count(&name)) {
        Ok(loaded) => {
            for case in cases() {
                let case_start = stamp();
                let postgres = run_query(&name, &case, args.passes);
                let shelf = run_shelf(&args.tick_bench, &csv, args.rows, &case, &args.out);
                results.push(json!({
                    "query": case.name, "start_utc_offset": case_start,
                    "end_utc_offset": stamp(), "postgres": postgres, "shelfb": shelf,
                }));
                if args.pause > 0 { thread::sleep(Duration::from_secs(args.pause)); }
            }
            let document = json!({
                "pair": "PostgreSQL versus ShelfDB", "loaded_rows": loaded,
                "start_utc_offset": start, "end_utc_offset": stamp(),
                "wall_ms": started.elapsed().as_millis(),
                "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
                "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
                "top_commit": git(&["rev-parse", "HEAD"]),
                "orchestrator": "Rust postgres_driver, youki runtime",
                "resource_limits": "one container; 2 CPUs; 4096 MB; youki OCI runtime",
                "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
                "rows": args.rows, "passes": args.passes, "results": results,
            });
            let path = args.out.join(format!("POSTGRES_SHELFB_PAIR_{}.json", Local::now().format("%Y-%m-%d_%H-%M-%S")));
            if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
                eprintln!("postgres_driver: cannot write evidence: {error}");
            } else {
                println!("result={}", path.display());
            }
        }
        Err(error) => run_error = Some(error),
    }
    let _ = podman(&["rm", "-f", &name]);
    if let Some(error) = run_error {
        eprintln!("postgres_driver: {error}");
        std::process::exit(2);
    }
}
