// Timestamp: 2026-12-20_15-57-00. Local time 15:57:00 +05:30.
// Full TPC-H SF1 scan pair: PostgreSQL versus ShelfDB.
// One container at a time. youki OCI runtime. 2 CPUs and 4 GB.

use chrono::Local;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

const RUNTIME: &str = "/usr/local/bin/youki";
const IMAGE: &str = "docker.io/library/postgres:16-alpine";
const PORT: &str = "55433:5432";

static UNIT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unit_name() -> String {
    format!("shelfbench-fullpg-{}-{}", std::process::id(), UNIT_SEQUENCE.fetch_add(1, Ordering::Relaxed))
}

struct Args {
    out: PathBuf,
    lineitem: PathBuf,
    shelf_bench: PathBuf,
    passes: usize,
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut lineitem = None;
    let mut shelf_bench = None;
    let mut passes = 3usize;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--lineitem" => lineitem = Some(PathBuf::from(value()?)),
            "--shelf-bench" => shelf_bench = Some(PathBuf::from(value()?)),
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        lineitem: lineitem.ok_or("--lineitem is required")?,
        shelf_bench: shelf_bench.ok_or("--shelf-bench is required")?,
        passes,
    })
}

fn wsl(arguments: &[&str], stdin_file: Option<&Path>) -> Result<(bool, String), String> {
    let mut command = Command::new("wsl");
    command.args(["-d", "Ubuntu-22.04", "--"]);
    command.args(arguments);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(path) = stdin_file {
        command.stdin(Stdio::from(File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?));
    } else {
        command.stdin(Stdio::null());
    }
    let output = command.output().map_err(|e| format!("cannot run wsl: {e}"))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

fn podman(arguments: &[&str], stdin_file: Option<&Path>) -> Result<(bool, String), String> {
    let unit = unit_name();
    let mut all = vec!["systemd-run", "--scope", "--collect", "--unit", &unit, "podman", "--runtime", RUNTIME];
    all.extend_from_slice(arguments);
    wsl(&all, stdin_file)
}

fn start_container(name: &str) -> Result<(), String> {
    let password = "POSTGRES_PASSWORD=shelfbench";
    let args = [
        "run", "-d", "--name", name, "--cpus", "2", "--memory", "4g",
        "-e", password, "-p", PORT, IMAGE,
    ];
    let (ok, text) = podman(&args, None)?;
    if !ok { return Err(format!("container start failed: {}", text.trim())); }
    for _ in 0..180 {
        let (ready, _) = podman(&["exec", name, "pg_isready", "-U", "postgres"], None)
            .unwrap_or((false, String::new()));
        if ready { return Ok(()); }
        thread::sleep(Duration::from_millis(500));
    }
    Err("container did not become ready".into())
}

fn load_data(name: &str, table: &Path) -> Result<(), String> {
    let ddl = "CREATE TABLE lineitem(f1 text,f2 text,f3 text,f4 text,f5 text,f6 text,f7 text,f8 text,f9 text,f10 text,f11 text,f12 text,f13 text,f14 text,f15 text,f16 text);";
    let (ok, text) = podman(&["exec", name, "psql", "-U", "postgres", "-c", ddl], None)?;
    if !ok { return Err(format!("ddl failed: {}", text.trim())); }
    let copy = "COPY lineitem FROM STDIN WITH (FORMAT csv, DELIMITER '|');";
    let (ok, text) = podman(&["exec", "-i", name, "psql", "-U", "postgres", "-c", copy], Some(table))?;
    if !ok { return Err(format!("copy failed: {}", text.trim())); }
    let (ok, text) = podman(&["exec", name, "psql", "-U", "postgres", "-At", "-c", "SELECT COUNT(*) FROM lineitem;"], None)?;
    if !ok { return Err(format!("count failed: {}", text.trim())); }
    let loaded = text.trim().split_whitespace().next().unwrap_or("");
    if loaded != "6001215" { return Err(format!("row count {} is not the full SF1 set", loaded)); }
    Ok(())
}

fn timing_us(text: &str) -> Option<f64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Time: ") {
            if let Some(v) = rest.split_whitespace().next() {
                if let Ok(ms) = v.parse::<f64>() { return Some(ms * 1000.0); }
            }
        }
    }
    None
}

fn run_query(name: &str, passes: usize) -> Value {
    let sql = "SELECT SUM(CAST(f6 AS DOUBLE PRECISION) * (1 - CAST(f7 AS DOUBLE PRECISION))), COUNT(*) FROM lineitem;";
    let on = "\\timing on";
    let off = "\\timing off";
    let mut measured = Vec::new();
    let mut last = String::new();
    for _ in 0..passes {
        let args = ["exec", name, "psql", "-U", "postgres", "-P", "pager=off", "-c", on, "-c", sql, "-c", off];
        match podman(&args, None) {
            Ok((true, text)) => {
                last = text.clone();
                if let Some(us) = timing_us(&text) { measured.push(us); }
            }
            Ok((false, text)) => return json!({"status":"unsupported","cause":format!("psql error: {}", text.trim())}),
            Err(error) => return json!({"status":"unsupported","cause":error}),
        }
    }
    if measured.is_empty() { return json!({"status":"unsupported","cause":"no psql timing"}); }
    let mut sorted = measured.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    json!({
        "status": "measured", "engine": "postgresql", "sql": sql,
        "elapsed_us_each": measured, "median_us": sorted[sorted.len() / 2],
        "output": last.lines().filter(|l| !l.starts_with("Time:")).take(4).collect::<Vec<_>>(),
    })
}

fn shelf(text: &str) -> Value {
    let mut rows = 0u64;
    let mut rep_ms = 0.0;
    let mut sum = 0.0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("scan_load:") {
            for part in rest.split_whitespace() {
                if let Some(v) = part.strip_prefix("rows=") { rows = v.parse().unwrap_or(0); }
            }
        }
        if let Some(rest) = line.strip_prefix("scan_sum:") {
            for part in rest.split_whitespace() {
                if let Some(v) = part.strip_prefix("rep_ms=") { rep_ms = v.parse().unwrap_or(0.0); }
                if let Some(v) = part.strip_prefix("sum=") { sum = v.parse().unwrap_or(0.0); }
            }
        }
    }
    json!({"status":"measured","rows":rows,"rep_ms":rep_ms,"sum":sum})
}

fn git(args: &[&str]) -> String {
    Command::new("git").args(args).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => { eprintln!("full_postgres_driver: {error}"); std::process::exit(2); }
    };
    if !args.lineitem.exists() || !args.shelf_bench.exists() {
        eprintln!("full_postgres_driver: missing input or binary");
        std::process::exit(2);
    }
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_postgres_driver: {error}");
        std::process::exit(2);
    }
    let start = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    let name = format!("shelfbench_fullpg_{}_{}", Local::now().format("%H%M%S"), std::process::id());
    let mut error_text = None;
    let mut postgres = json!({});
    let mut shelf_runs = Vec::new();
    match start_container(&name).and_then(|_| load_data(&name, &args.lineitem)) {
        Ok(()) => {
            postgres = run_query(&name, args.passes);
            let table = args.lineitem.to_string_lossy().into_owned();
            for _ in 0..args.passes {
                match Command::new(&args.shelf_bench).args(["--lineitem", &table]).output() {
                    Ok(output) if output.status.success() => shelf_runs.push(shelf(&String::from_utf8_lossy(&output.stdout))),
                    Ok(output) => shelf_runs.push(json!({"status":"unsupported","cause":String::from_utf8_lossy(&output.stderr).trim()})),
                    Err(error) => shelf_runs.push(json!({"status":"unsupported","cause":error.to_string()})),
                }
            }
        }
        Err(error) => error_text = Some(error),
    }
    let _ = podman(&["rm", "-f", &name], None);
    if let Some(error) = error_text {
        eprintln!("full_postgres_driver: {error}");
        std::process::exit(2);
    }
    let document = json!({
        "pair": "Full TPC-H SF1 scan: PostgreSQL versus ShelfDB",
        "dataset": "TPC-H scale factor 1, full lineitem.tbl, 6,001,215 rows",
        "start_utc_offset": start,
        "end_utc_offset": Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "resource_limits": "one container; 2 CPUs; 4 GB; youki OCI runtime",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
        "postgres": postgres, "shelfb_runs": shelf_runs,
    });
    let path = args.out.join(format!("FULL_TPCH_POSTGRES_PAIR_{}.json", Local::now().format("%Y-%m-%d_%H-%M-%S")));
    if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
        eprintln!("cannot write evidence: {error}");
        std::process::exit(2);
    }
    println!("result={}", path.display());
}
