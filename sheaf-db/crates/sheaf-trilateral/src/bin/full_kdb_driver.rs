// Timestamp: 2026-12-20_16-38-26. Local time 16:38:26 +05:30.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 1d5d498624f31bc648561f4f4180c553484cd214
//
// Full Kdb+ versus ShelfDB time-series window comparison.
// This Rust driver generates one deterministic tick CSV, then runs one
// engine path at a time. It never starts two database processes together.
// The q path uses PyKX when a licensed interpreter is available. When it
// is absent, the driver records "unsupported" with the exact probe cause.

use chrono::Local;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const MIN_ROWS: usize = 100_000;
const DEFAULT_PASSES: usize = 25;
const DEFAULT_LICENSE: &str = "C:/Users/thela/.kx/kc.lic";

struct Args {
    out: PathBuf,
    rows: usize,
    passes: usize,
    tick_bench: PathBuf,
    python: Option<PathBuf>,
    license: PathBuf,
}

struct QueryCase {
    name: &'static str,
    label: &'static str,
    tql: &'static str,
    q: &'static str,
}

fn cases() -> Vec<QueryCase> {
    vec![
        QueryCase { name: "window", label: "Time window aggregation with one-minute buckets", tql: "MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 20261027090000 AND t.time < 20261027100000 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.price, t.size, SECTION_ENERGY };", q: "select avg price, sum size by 0D00:01:00 xbar time from quotes" },
        QueryCase { name: "slice", label: "One-hour range slice filter", tql: "MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time >= 20261027091500 AND t.time <= 20261027101500 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.price, t.size, SECTION_ENERGY };", q: "select avg price, sum size from quotes where time within (2026.10.27D09:15:00.000000000; 2026.10.27D10:15:00.000000000)" },
        QueryCase { name: "point", label: "Exact timestamp point lookup", tql: "MATCH HYPERCELL t: Tick OVER (s: Symbol) WHERE t.time == 20261027094215 SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.price, t.size, SECTION_ENERGY };", q: "select price, size from quotes where time = 2026.10.27D09:42:15.000000000" },
        QueryCase { name: "scan", label: "Full column average scan", tql: "MATCH HYPERCELL t: Tick OVER (s: Symbol) SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005) EMIT SECTION { AVG(t.price) };", q: "exec avg price from quotes" },
    ]
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut rows = MIN_ROWS;
    let mut passes = DEFAULT_PASSES;
    let mut tick_bench = None;
    let mut python = None;
    let mut license = PathBuf::from(DEFAULT_LICENSE);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--rows" => rows = value()?.parse().map_err(|_| "--rows needs an integer".to_string())?,
            "--passes" => passes = value()?.parse().map_err(|_| "--passes needs an integer".to_string())?,
            "--tick-bench" => tick_bench = Some(PathBuf::from(value()?)),
            "--python" => python = Some(PathBuf::from(value()?)),
            "--license" => license = PathBuf::from(value()?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if rows < MIN_ROWS {
        return Err(format!("--rows must be at least {MIN_ROWS}"));
    }
    if passes == 0 {
        return Err("--passes must be positive".into());
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        rows,
        passes,
        tick_bench: tick_bench.ok_or("--tick-bench is required")?,
        python,
        license,
    })
}

fn utc_now() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn stamp() -> String {
    Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

fn git(arguments: &[&str]) -> String {
    Command::new("git")
        .args(arguments)
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

/// Generate the full tick series. The formula is fixed and reproducible.
fn write_tick_csv(path: &Path, rows: usize) -> Result<(), String> {
    let mut text = String::with_capacity(rows * 24);
    for i in 0..rows {
        let price = 100.0 + ((i as f64 * 37.0) % 150.0) / 7.0;
        let size = 10 + (i % 90);
        text.push_str(&format!("{i},{price:.6},{size}\n"));
    }
    fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Deterministic 64-bit fingerprint of the generated CSV text.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ *byte as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Report the declared host basis and the measured logical CPU count.
fn hardware() -> Value {
    let logical = std::thread::available_parallelism().map(|count| count.get() as u64).unwrap_or(0);
    let detail = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "$c=Get-CimInstance Win32_Processor; $m=Get-CimInstance Win32_ComputerSystem; Write-Output $c.Name; Write-Output ([math]::Round($m.TotalPhysicalMemory/1GB,2))",
        ])
        .output()
        .ok()
        .map(|output| {
            let text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let cpu = detail.first().cloned().unwrap_or_else(|| "unknown".into());
    let memory = detail.get(1).cloned().unwrap_or_else(|| "unknown".into());
    json!({ "processor": cpu, "logical_cpus": logical, "physical_memory_gb": memory, "platform": std::env::consts::OS })
}

fn find_executable(name: &str) -> Option<PathBuf> {
    let variable = if std::env::consts::OS == "windows" { "Path" } else { "PATH" };
    let path = std::env::var_os(variable)?;
    for directory in std::env::split_paths(&path) {
        for suffix in ["", ".exe"] {
            let candidate = directory.join(format!("{name}{suffix}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

struct Candidate { label: String, exe: PathBuf, prefix: Vec<String> }

fn python_candidates(requested: Option<&PathBuf>) -> Vec<Candidate> {
    let mut list = Vec::new();
    if let Some(path) = requested {
        list.push(Candidate { label: "--python".into(), exe: path.clone(), prefix: Vec::new() });
    } else {
        for name in ["python", "python3"] {
            if let Some(path) = find_executable(name) {
                list.push(Candidate { label: name.into(), exe: path, prefix: Vec::new() });
            }
        }
    }
    if let Some(path) = find_executable("py") {
        list.push(Candidate { label: "py -3".into(), exe: path, prefix: vec!["-3".into()] });
    }
    list
}

struct Kdb { exe: PathBuf, version: String, licensed: String, q_version: String }

/// Probe every Python candidate for a working, licensed PyKX import.
fn probe_kdb(args: &Args) -> Result<Kdb, String> {
    let license_state = if args.license.exists() {
        let bytes = fs::metadata(&args.license).map(|meta| meta.len()).unwrap_or(0);
        format!("license file present at {} ({} bytes)", args.license.display(), bytes)
    } else {
        format!("license file absent at {}", args.license.display())
    };
    let q_state = find_executable("q")
        .map(|path| format!("q executable found at {}", path.display()))
        .unwrap_or_else(|| "no q executable on PATH".into());
    let mut causes = Vec::new();
    for candidate in python_candidates(args.python.as_ref()) {
        let interpreter = Command::new(&candidate.exe)
            .args(&candidate.prefix)
            .args(["-c", "import sys; print(sys.executable)"])
            .output();
        let interpreter = match interpreter {
            Ok(output) if output.status.success() => {
                let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if text.is_empty() { candidate.exe.clone() } else { PathBuf::from(text) }
            }
            Ok(output) => {
                let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
                let code = output.status.code().map(|value| value.to_string()).unwrap_or_else(|| "signal".into());
                causes.push(format!("{}: Python exited {code}: {}", candidate.label, error));
                continue;
            }
            Err(error) => {
                causes.push(format!("{}: cannot start Python: {error}", candidate.label));
                continue;
            }
        };
        let probe = Command::new(&interpreter)
            .args(["-c", "import pykx as kx; print(kx.__version__); print(kx.licensed); print(kx.q(\".z.K\"))"])
            .output();
        match probe {
            Ok(output) if output.status.success() => {
                let lines = String::from_utf8_lossy(&output.stdout)
                    .lines().map(str::trim).map(str::to_string).collect::<Vec<_>>();
                return Ok(Kdb {
                    exe: interpreter,
                    version: lines.first().cloned().unwrap_or_else(|| "unknown".into()),
                    licensed: lines.get(1).cloned().unwrap_or_else(|| "unknown".into()),
                    q_version: lines.get(2).cloned().unwrap_or_else(|| "unknown".into()),
                });
            }
            Ok(output) => {
                let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
                causes.push(format!("{}: PyKX import failed: {}", interpreter.display(), error));
            }
            Err(error) => causes.push(format!("{}: cannot start PyKX interpreter: {error}", interpreter.display())),
        }
    }
    let detail = if causes.is_empty() { "no Python candidate found".into() } else { causes.join(" | ") };
    Err(format!("PyKX unavailable; {license_state}; {q_state}; {detail}"))
}

/// Python runner. It loads the generated CSV into q, then times each query.
fn kdb_script() -> &'static str {
    r#"import sys, time, json
import pykx as kx

csv_path = sys.argv[1]
out_path = sys.argv[2]
passes = int(sys.argv[3])
qpath = csv_path.replace("\\", "/")
kx.q('rows: ("JFI"; enlist ",") 0: `:' + qpath)
kx.q("quotes: update time: 2026.10.27D09:00:00.000000000 + i*1000000000 from rows")

cases = [
    ("window", "select avg price, sum size by 0D00:01:00 xbar time from quotes"),
    ("slice", "select avg price, sum size from quotes where time within (2026.10.27D09:15:00.000000000; 2026.10.27D10:15:00.000000000)"),
    ("point", "select price, size from quotes where time = 2026.10.27D09:42:15.000000000"),
    ("scan", "exec avg price from quotes"),
]
internal = [
    ("window", r"\t do[100; select avg price, sum size by 0D00:01:00 xbar time from quotes]"),
    ("slice", r"\t do[100; select avg price, sum size from quotes where time within (2026.10.27D09:15:00.000000000; 2026.10.27D10:15:00.000000000)]"),
    ("point", r"\t do[100; select price, size from quotes where time = 2026.10.27D09:42:15.000000000]"),
    ("scan", r"\t do[100; exec avg price from quotes]"),
]

def median(values):
    ordered = sorted(values)
    return ordered[len(ordered) // 2]

out = {
    "source": "pykx-python-client",
    "q_version": str(kx.q(".z.K")),
    "licensed": bool(kx.licensed),
    "rows": int(kx.q("count quotes").py()),
    "queries": {},
}
for name, text in cases:
    kx.q(text)
    values = []
    for _ in range(passes):
        t0 = time.perf_counter()
        kx.q(text)
        values.append((time.perf_counter() - t0) * 1000000.0)
    out["queries"][name] = {
        "status": "measured",
        "engine": "kdb-plus-5f",
        "query": name,
        "q": text,
        "timer": "python-perf-counter",
        "elapsed_us_each": values,
        "median_us": median(values),
    }
for name, text in internal:
    millis = float(kx.q(text).py())
    out["queries"][name]["internal_timer_us"] = millis / 100.0 * 1000.0
with open(out_path, "w") as handle:
    json.dump(out, handle, indent=2)
print("kdb_run wrote " + out_path)
"#
}

/// Run all four q queries in one licensed PyKX process.
fn run_kdb(kdb: &Kdb, csv: &Path, out: &Path, passes: usize) -> Result<Value, String> {
    let script = out.join("kdb_run.py");
    let result = out.join("kdb_results.json");
    fs::write(&script, kdb_script()).map_err(|error| format!("cannot write runner: {error}"))?;
    let script_text = script.to_string_lossy().into_owned();
    let csv_text = csv.to_string_lossy().into_owned();
    let result_text = result.to_string_lossy().into_owned();
    let passes_text = passes.to_string();
    let status = Command::new(&kdb.exe)
        .arg(&script_text)
        .args([&csv_text, &result_text, &passes_text])
        .status()
        .map_err(|error| format!("cannot run PyKX: {error}"))?;
    if !status.success() {
        return Err(format!("PyKX runner exited with {status}"));
    }
    let text = fs::read_to_string(&result).map_err(|error| format!("cannot read q results: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("bad q results JSON: {error}"))
}

/// Run one ShelfDB query through the production tick_bench path.
fn run_shelfb(tick_bench: &Path, csv: &Path, rows: usize, case: &QueryCase, out: &Path) -> Value {
    let result = out.join(format!("tick_{}.json", case.name));
    let csv_text = csv.to_string_lossy().into_owned();
    let result_text = result.to_string_lossy().into_owned();
    let rows_text = rows.to_string();
    let arguments = ["--csv", &csv_text, "--rows", &rows_text, "--query", case.name, "--out", &result_text];
    let status = match Command::new(tick_bench).args(arguments).output() {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return json!({"status":"unsupported","cause":format!("tick_bench error: {error}")});
        }
        Err(error) => return json!({"status":"unsupported","cause":format!("cannot start tick_bench: {error}")}),
    };
    let note = String::from_utf8_lossy(&status.stdout).trim().to_string();
    let text = match fs::read_to_string(&result) {
        Ok(text) => text,
        Err(error) => return json!({"status":"unsupported","cause":format!("cannot read result: {error}")}),
    };
    let document: Value = match serde_json::from_str(&text) {
        Ok(document) => document,
        Err(error) => return json!({"status":"unsupported","cause":format!("bad result JSON: {error}")}),
    };
    let record = document.get("results").and_then(|value| value.get(0)).cloned().unwrap_or(json!({}));
    let backend = document.get("backend").and_then(Value::as_str).unwrap_or("unknown").to_string();
    let source = document.get("source_label").and_then(Value::as_str).unwrap_or("unknown").to_string();
    json!({
        "status": "measured",
        "engine": "shelfb",
        "query": case.name,
        "tql_path": "sheaf-app/src/bin/tick_bench.rs::queries",
        "backend": backend,
        "source_label": source,
        "fallback_observed": backend == "rust-fallback",
        "note": note,
        "load_us": document.get("load_us").cloned().unwrap_or(json!(0)),
        "elapsed_us": record.get("elapsed_us").cloned().unwrap_or(json!(0)),
        "scanned_rows": record.get("scanned_rows").cloned().unwrap_or(json!(0)),
        "output_rows": record.get("output_rows").cloned().unwrap_or(json!(0)),
        "checksum": record.get("checksum").cloned().unwrap_or(json!("")),
    })
}

fn main() {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("full_kdb_driver: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("full_kdb_driver: cannot create {}: {error}", args.out.display());
        std::process::exit(2);
    }
    if !args.tick_bench.exists() {
        eprintln!("full_kdb_driver: missing {}", args.tick_bench.display());
        std::process::exit(2);
    }
    let start = utc_now();
    let started = Instant::now();
    let csv = args.out.join("tick.csv");
    if let Err(error) = write_tick_csv(&csv, args.rows) {
        eprintln!("full_kdb_driver: {error}");
        std::process::exit(2);
    }
    let text = match fs::read_to_string(&csv) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("full_kdb_driver: cannot read {}: {error}", csv.display());
            std::process::exit(2);
        }
    };
    let generated = text.lines().filter(|line| !line.trim().is_empty()).count();
    if generated < MIN_ROWS {
        eprintln!("full_kdb_driver: generated only {generated} rows");
        std::process::exit(2);
    }
    let csv_bytes = fs::metadata(&csv).map(|meta| meta.len()).unwrap_or(0);
    let csv_hash = format!("{:016x}", fnv(text.as_bytes()));

    // Engine path one: q through PyKX. Run it to completion before ShelfDB.
    let probe = probe_kdb(&args);
    let kdb_run = match &probe {
        Ok(kdb) => match run_kdb(kdb, &csv, &args.out, args.passes) {
            Ok(value) => value,
            Err(cause) => json!({"status":"unsupported","cause":cause}),
        },
        Err(cause) => json!({"status":"unsupported","cause":cause}),
    };
    let kdb_meta = match probe {
        Ok(kdb) => json!({ "python": kdb.exe.to_string_lossy(), "pykx_version": kdb.version, "licensed": kdb.licensed, "q_version": kdb.q_version }),
        Err(_) => json!({"python": null, "pykx_version": null, "licensed": false, "q_version": null}),
    };

    // Engine path two: ShelfDB production tick runner, one query per process.
    let mut results = Vec::new();
    for case in cases() {
        let shelfb = run_shelfb(&args.tick_bench, &csv, args.rows, &case, &args.out);
        let kdb = kdb_run.get("queries")
            .and_then(|value| value.get(case.name))
            .cloned()
            .unwrap_or_else(|| kdb_run.clone());
        results.push(json!({
            "query": case.name,
            "label": case.label,
            "tql": case.tql,
            "q": case.q,
            "shelfb": shelfb,
            "kdb": kdb,
        }));
    }
    let end = utc_now();
    let document = json!({
        "artifact": format!("FULL_KDB_SHELFB_PAIR_{}.json", stamp()),
        "timestamp": format!("{} local UTC+05:30", stamp()),
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "orchestrator": "Rust full_kdb_driver",
        "build_command": "cargo +stable-x86_64-pc-windows-gnu build -p sheaf-trilateral --bin full_kdb_driver",
        "start_utc_offset": start,
        "end_utc_offset": end,
        "wall_ms": started.elapsed().as_millis(),
        "hardware": hardware(),
        "resource_limits": "one engine path at a time; declared 2 CPUs and 4096 MB; no containers",
        "reference_document": "docs/reports/KDB_TIMESERIES_COMPARISON_2026-10-27.md",
        "evidence_source": "results/KDB_TIMESERIES_RESULTS.json",
        "rows": generated,
        "requested_rows": args.rows,
        "passes": args.passes,
        "csv": {
            "path": csv.to_string_lossy(),
            "bytes": csv_bytes,
            "fnv1a64": csv_hash,
            "generator": "i,price,size where price=100+((i*37)%150)/7 and size=10+(i%90)",
            "deterministic": true,
        },
        "kdb": kdb_meta,
        "results": results,
    });
    let path = args.out.join(format!("FULL_KDB_SHELFB_PAIR_{}.json", stamp()));
    match fs::write(&path, serde_json::to_string_pretty(&document).unwrap_or_default()) {
        Ok(()) => println!("result={}", path.display()),
        Err(error) => {
            eprintln!("full_kdb_driver: cannot write {}: {error}", path.display());
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_series_is_full_and_deterministic() {
        let first = std::env::temp_dir().join("full_kdb_driver_a.csv");
        let second = std::env::temp_dir().join("full_kdb_driver_b.csv");
        write_tick_csv(&first, MIN_ROWS).expect("write first");
        write_tick_csv(&second, MIN_ROWS).expect("write second");
        assert_eq!(fs::read(&first).expect("read first"), fs::read(&second).expect("read second"));
        let text = fs::read_to_string(&first).expect("text");
        assert_eq!(text.lines().count(), MIN_ROWS);
        for i in [0usize, 900, 2535, MIN_ROWS - 1] {
            let fields = text.lines().nth(i).expect("row present").split(',').collect::<Vec<_>>();
            assert_eq!(fields.len(), 3);
            assert_eq!(fields[0].parse::<usize>().expect("i"), i);
            assert_eq!(fields[2].parse::<usize>().expect("size"), 10 + (i % 90));
        }
        let _ = fs::remove_file(first);
        let _ = fs::remove_file(second);
    }

    #[test]
    fn query_shapes_match_the_reference_report() {
        let list = cases();
        assert_eq!(list.len(), 4);
        assert!(list[0].q.contains("xbar time"));
        assert!(list[1].q.contains("time within"));
        assert!(list[2].q.contains("time = 2026.10.27D09:42:15"));
        assert!(list[3].q.contains("avg price"));
    }
}
