// Timestamp: 2026-12-20_16-44-45. Local time 16:44:45 +05:30.
// Full Redis workload pair: Redis versus ShelfDB key-value storage.
// One container at a time. youki OCI runtime. 2 CPUs and 4 GB.
// Java and Maven are absent, so YCSB cannot build. redis-benchmark runs the workload.

use chrono::Local;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

const RUNTIME: &str = "/usr/local/bin/youki";
const IMAGE: &str = "docker.io/library/redis:7-alpine";
const PORT: &str = "56379:6379";

static UNIT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unit_name() -> String {
    format!(
        "shelfbench-fullredis-{}-{}",
        std::process::id(),
        UNIT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    )
}

struct Args {
    out: PathBuf,
    keys: usize,
    operations: usize,
    shelf_app: PathBuf,
    pause: u64,
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut keys = 100usize;
    let mut operations = 1_000_000usize;
    let mut shelf_app = None;
    let mut pause = 0u64;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--keys" => keys = value()?.parse().map_err(|_| "bad keys".to_string())?,
            "--operations" => {
                operations = value()?.parse().map_err(|_| "bad operations".to_string())?
            }
            "--shelf-app" => shelf_app = Some(PathBuf::from(value()?)),
            "--pause" => pause = value()?.parse().map_err(|_| "bad pause".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if keys == 0 || operations == 0 {
        return Err("keys and operations must be positive".into());
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        keys,
        operations,
        shelf_app: shelf_app.ok_or("--shelf-app is required")?,
        pause,
    })
}

fn stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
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
    let mut all = vec![
        "systemd-run", "--scope", "--collect", "--unit", &unit, "podman", "--runtime", RUNTIME,
    ];
    all.extend_from_slice(arguments);
    wsl(&all)
}

fn start_container(name: &str) -> Result<(), String> {
    let args = [
        "run", "-d", "--name", name, "--cpus", "2", "--memory", "4g", "-p", PORT, IMAGE,
    ];
    let (ok, text) = podman(&args)?;
    if !ok {
        return Err(format!("container start failed: {}", text.trim()));
    }
    for _ in 0..240 {
        let (ready, _) =
            podman(&["exec", name, "redis-cli", "PING"]).unwrap_or((false, String::new()));
        if ready {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(250));
    }
    Err("container did not become ready".into())
}

fn redis_benchmark(name: &str, kind: &str, operations: usize) -> Value {
    let operations_text = operations.to_string();
    let args = [
        "exec", name, "redis-benchmark", "-t", kind, "-n", &operations_text, "-q",
    ];
    match podman(&args) {
        Ok((true, text)) => {
            // redis-benchmark 7.4 writes progress with carriage returns, so
            // split on both CR and LF. It emits transient "rps=0.0" segments
            // and a final "<rate> requests per second" segment. Keep the last
            // positive rate from either form.
            let label = format!("{}:", kind.to_uppercase());
            let segments: Vec<&str> = text
                .split(|c| c == '\r' || c == '\n')
                .map(str::trim)
                .collect();
            let mut rps = None;
            for segment in &segments {
                let rest = match segment.strip_prefix(&label) {
                    Some(rest) => rest.trim(),
                    None => continue,
                };
                let rate = if let Some(value) = rest.strip_prefix("rps=") {
                    value
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<f64>().ok())
                } else if rest.contains("requests per second") {
                    rest.split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<f64>().ok())
                } else {
                    None
                };
                if let Some(rate) = rate {
                    if rate > 0.0 {
                        rps = Some(rate);
                    }
                }
            }
            let summary = segments
                .iter()
                .rev()
                .find(|s| s.contains("requests per second"))
                .map(|s| s.to_string())
                .unwrap_or_default();
            match rps {
                Some(rate) if rate > 0.0 => json!({
                    "status": "measured",
                    "engine": "redis",
                    "workload": kind,
                    "command": format!("redis-benchmark -t {kind} -n {operations} -q"),
                    "native_fallback_source": "native redis-benchmark CLI in redis:7-alpine",
                    "operations": operations,
                    "requests_per_second": rate,
                    "microseconds_per_operation": 1_000_000.0 / rate,
                    "summary": summary,
                    "raw_output_bytes": text.len(),
                }),
                _ => json!({
                    "status": "unsupported",
                    "cause": format!("no rate in output: {}", text.trim()),
                }),
            }
        }
        Ok((false, text)) => json!({
            "status": "unsupported",
            "cause": format!("redis-benchmark error: {}", text.trim()),
        }),
        Err(error) => json!({"status": "unsupported", "cause": error}),
    }
}

fn tql_program(keys: usize, kind: &str, index: usize) -> String {
    let mut text = String::new();
    text.push_str("DEFINE CELL TYPE KeySpace (dim: 0, discrete: { keyspace_id: u64 }, continuous: Float32[2]);\n");
    text.push_str("DEFINE HYPERCELL TYPE KeyValue (dim: 2, discrete: { bucket: u64, key: string, value: string }, continuous: Float32[2]);\n");
    text.push_str("DEFINE MORPHISM SpaceToKeyValue: KeySpace -> KeyValue USING PROJECTION { keyspace_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n");
    text.push_str("INSERT CELL KeySpace(1) DISCRETE { keyspace_id: 1 } CONTINUOUS [1.0, 0.0];\n");
    for i in 0..keys {
        text.push_str(&format!(
            "INSERT HYPERCELL KeyValue({}) OVER BOUNDARY [KeySpace(1)] DISCRETE {{ bucket: 1, key: \"user:{i}\", value: \"payload:{i}\" }} CONTINUOUS [1.0, 0.0];\n",
            1_000 + i
        ));
    }
    if kind == "get" {
        text.push_str(&format!(
            "MATCH HYPERCELL k: KeyValue OVER (s: KeySpace) WHERE k.key == \"user:{index}\" SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION {{ k.key, k.value }};\n"
        ));
    } else {
        text.push_str("MATCH HYPERCELL k: KeyValue OVER (s: KeySpace) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION { k.key };\n");
    }
    text
}

fn native_source(record: &Value) -> String {
    if let Some(plan) = record.get("plan").and_then(Value::as_array) {
        for entry in plan {
            if let Some(text) = entry.as_str() {
                if text.starts_with("native C++") || text.starts_with("Rust fallback") {
                    return text.to_string();
                }
            }
        }
    }
    "unknown".to_string()
}

fn shelf_bench(app: &Path, out: &Path, keys: usize, kind: &str) -> Value {
    let count = if kind == "get" { keys } else { 1 };
    let mut total_us = 0f64;
    let mut output_rows = 0usize;
    let mut sources = BTreeSet::new();
    for index in 0..count {
        let program = out.join(format!("kv_{}_{}.tql", kind, index));
        let source = tql_program(keys, kind, index);
        if let Err(error) = fs::write(&program, source) {
            return json!({
                "status": "unsupported",
                "cause": format!("cannot write program: {error}"),
            });
        }
        let program_text = program.to_string_lossy().into_owned();
        let output = match Command::new(app).args(["tql-file", &program_text]).output() {
            Ok(output) => output,
            Err(error) => {
                return json!({
                    "status": "unsupported",
                    "cause": format!("cannot run app: {error}"),
                })
            }
        };
        if !output.status.success() {
            return json!({
                "status": "unsupported",
                "cause": String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        let document: Value = match serde_json::from_slice(&output.stdout) {
            Ok(document) => document,
            Err(error) => {
                return json!({
                    "status": "unsupported",
                    "cause": format!("bad app json: {error}"),
                })
            }
        };
        let record = document
            .get("results")
            .and_then(|v| v.get(0))
            .cloned()
            .unwrap_or(json!({}));
        let stats = record.get("stats").cloned().unwrap_or(json!({}));
        total_us += stats.get("elapsed_us").and_then(Value::as_f64).unwrap_or(0.0);
        output_rows += stats.get("output_rows").and_then(Value::as_u64).unwrap_or(0) as usize;
        sources.insert(native_source(&record));
    }
    json!({
        "status": "measured",
        "engine": "shelfb",
        "workload": kind,
        "operations": count,
        "keys": keys,
        "output_rows": output_rows,
        "elapsed_us_total": total_us,
        "microseconds_per_operation": if count == 0 { 0.0 } else { total_us / count as f64 },
        "native_fallback_source": sources.into_iter().collect::<Vec<_>>(),
        "structure": "KeySpace 0-cell and KeyValue hypercell with lowercase string fields; one MATCH per program",
    })
}

fn git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("full_redis_driver: {error}");
            std::process::exit(2);
        }
    };
    if !args.shelf_app.exists() {
        eprintln!("full_redis_driver: missing {}", args.shelf_app.display());
        std::process::exit(2);
    }
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_redis_driver: {error}");
        std::process::exit(2);
    }
    let name = format!(
        "shelfbench_fullredis_{}_{}",
        Local::now().format("%H%M%S"),
        std::process::id()
    );
    let start = stamp();
    let mut records = Vec::new();
    let mut error_text = None;
    match start_container(&name) {
        Ok(()) => {
            for kind in ["set", "get"] {
                let case_start = stamp();
                let redis = redis_benchmark(&name, kind, args.operations);
                let shelf = shelf_bench(&args.shelf_app, &args.out, args.keys, kind);
                records.push(json!({
                    "workload": kind,
                    "start_utc_offset": case_start,
                    "end_utc_offset": stamp(),
                    "redis": redis,
                    "shelfb": shelf,
                }));
                if args.pause > 0 {
                    thread::sleep(Duration::from_secs(args.pause));
                }
            }
        }
        Err(error) => error_text = Some(error),
    }
    let _ = podman(&["rm", "-f", &name]);
    if let Some(error) = error_text {
        eprintln!("full_redis_driver: {error}");
        std::process::exit(2);
    }
    let mut shelf_sources = BTreeSet::new();
    for record in &records {
        if let Some(values) = record
            .get("shelfb")
            .and_then(|s| s.get("native_fallback_source"))
            .and_then(Value::as_array)
        {
            for value in values {
                if let Some(text) = value.as_str() {
                    shelf_sources.insert(text.to_string());
                }
            }
        }
    }
    let document = json!({
        "pair": "Full Redis workload: Redis versus ShelfDB key-value storage",
        "dataset": format!("redis-benchmark -t set/get -n {} -q; {} operations per workload", args.operations, args.operations),
        "build_note": "YCSB not used: Java and Maven are absent, so redis-benchmark runs the workload",
        "start_utc_offset": start,
        "end_utc_offset": stamp(),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "orchestrator": "Rust full_redis_driver, youki OCI runtime",
        "resource_limits": "one container; 2 CPUs; 4096 MB; youki OCI runtime",
        "hardware_basis": "AMD Ryzen 3 7320U, 8 logical cores, 5.7 GB RAM",
        "native_fallback_source": {
            "redis": "native redis-benchmark CLI in redis:7-alpine",
            "shelfb": shelf_sources.into_iter().collect::<Vec<_>>(),
        },
        "keys": args.keys,
        "operations": args.operations,
        "structure": "KeySpace 0-cell and KeyValue hypercell with lowercase string fields; one MATCH per program",
        "results": records,
    });
    let path = args.out.join(format!(
        "FULL_REDIS_SHELFB_PAIR_{}.json",
        Local::now().format("%Y-%m-%d_%H-%M-%S")
    ));
    if let Err(error) = fs::write(&path, serde_json::to_string_pretty(&document).unwrap()) {
        eprintln!("full_redis_driver: cannot write evidence: {error}");
        std::process::exit(2);
    }
    println!("result={}", path.display());
}
