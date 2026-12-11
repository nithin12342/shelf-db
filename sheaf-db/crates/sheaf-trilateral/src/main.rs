// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// sheaf-trilateral - Rust-only orchestrator for the Topological Query
// Language (TQL) hypercell benchmark. It runs the `tick_bench` binary for
// every named query and every named binary, then writes one evidence
// document. The database speaks TQL only. There is no Structured Query
// Language (SQL) path and no Python orchestration.

mod queries;

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Args {
    csv: PathBuf,
    rows: usize,
    out: PathBuf,
    binaries: Vec<(String, PathBuf)>,
    timestamp: String,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut csv = None;
    let mut rows = 100_000usize;
    let mut out = None;
    let mut binaries = Vec::new();
    let mut timestamp = None;
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--csv" => csv = Some(PathBuf::from(value()?)),
            "--rows" => {
                rows = value()?
                    .parse()
                    .map_err(|_| "--rows requires a positive integer".to_string())?
            }
            "--out" => out = Some(PathBuf::from(value()?)),
            "--binary" => {
                let pair = value()?;
                let (label, path) = pair
                    .split_once('=')
                    .ok_or("--binary requires LABEL=PATH")?;
                if label.is_empty() || path.is_empty() {
                    return Err("--binary requires LABEL=PATH".into());
                }
                binaries.push((label.to_string(), PathBuf::from(path)));
            }
            "--timestamp" => timestamp = Some(value()?.to_string()),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    if rows == 0 {
        return Err("--rows must be greater than zero".into());
    }
    if binaries.is_empty() {
        return Err("at least one --binary LABEL=PATH is required".into());
    }
    Ok(Args {
        csv: csv.ok_or("--csv is required")?,
        rows,
        out: out.ok_or("--out is required")?,
        binaries,
        timestamp: timestamp.unwrap_or_else(local_timestamp),
    })
}

fn local_timestamp() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S %:z").to_string()
}

/// Read one provenance value from git. A missing value is reported, not guessed.
fn git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn command(binary: &Path, args: &Args, query: &str, result: &Path) -> Command {
    let mut command = Command::new(binary);
    command
        .arg("--csv")
        .arg(&args.csv)
        .arg("--rows")
        .arg(args.rows.to_string())
        .arg("--query")
        .arg(query)
        .arg("--out")
        .arg(result);
    command
}

/// Build one evidence record from one `tick_bench` document.
fn record_from(label: &str, query: &str, document: &Value) -> Value {
    let result = &document["results"][0];
    let ok = result["ok"].as_bool().unwrap_or(false);
    json!({
        "query": query,
        "side": label,
        "mode": "TQL hypercell",
        "status": if ok { "pass" } else { "unsupported" },
        "error": if ok { Value::Null } else { result["error"].clone() },
        "rows": result["output_rows"].as_u64().unwrap_or(0),
        "checksum": result["checksum"],
        "program_fnv1a": result["program_fnv1a"],
        "elapsed_us": result["elapsed_us"].as_u64().unwrap_or(0),
        "backend": document["backend"],
        "source_label": document["source_label"],
        "tql": result["tql"],
        "plan": result["plan"].clone(),
    })
}

fn run_one(binary: &Path, args: &Args, query: &str, result_path: &Path) -> Value {
    let output = match command(binary, args, query, result_path).output() {
        Ok(output) => output,
        Err(error) => {
            return json!({
                "query": query,
                "side": binary.display().to_string(),
                "mode": "TQL hypercell",
                "status": "unsupported",
                "error": format!("cannot run {}: {error}", binary.display()),
            })
        }
    };
    if !output.status.success() {
        return json!({
            "query": query,
            "side": binary.display().to_string(),
            "mode": "TQL hypercell",
            "status": "unsupported",
            "error": String::from_utf8_lossy(&output.stderr).trim(),
        });
    }
    let text = match fs::read_to_string(result_path) {
        Ok(text) => text,
        Err(error) => {
            return json!({
                "query": query,
                "side": binary.display().to_string(),
                "mode": "TQL hypercell",
                "status": "unsupported",
                "error": format!("cannot read {}: {error}", result_path.display()),
            })
        }
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(document) => {
            let label = binary.display().to_string();
            record_from(&label, query, &document)
        }
        Err(error) => json!({
            "query": query,
            "side": binary.display().to_string(),
            "mode": "TQL hypercell",
            "status": "unsupported",
            "error": format!("cannot parse {}: {error}", result_path.display()),
        }),
    }
}

fn main() {
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("sheaf-trilateral: {error}");
            std::process::exit(2);
        }
    };
    if let Err(error) = fs::create_dir_all(&args.out) {
        eprintln!("sheaf-trilateral: cannot create {}: {error}", args.out.display());
        std::process::exit(2);
    }
    let names = queries::all();
    let mut results = Vec::new();
    for (label, binary) in &args.binaries {
        if !binary.exists() {
            eprintln!("sheaf-trilateral: missing binary {}", binary.display());
            std::process::exit(2);
        }
        for query in names {
            let result_path = args.out.join(format!("{label}_{query}.json"));
            let record = run_one(binary, &args, query, &result_path);
            results.push(record);
        }
    }
    let document = json!({
        "pair": "TQL hypercell comparison",
        "timestamp": args.timestamp,
        "remote": format!("origin {}", git(&["config", "--get", "remote.origin.url"])),
        "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]),
        "top_commit": git(&["rev-parse", "HEAD"]),
        "orchestrator": "Rust only, no SQL, no Python",
        "csv": args.csv.display().to_string(),
        "rows": args.rows,
        "queries": names,
        "results": results,
    });
    let stamp = args
        .timestamp
        .replace([':', ' ', '+'], "-");
    let path = args.out.join(format!("TRILATERAL_TQL_{stamp}.json"));
    let text = serde_json::to_string_pretty(&document).expect("serialize evidence");
    if let Err(error) = fs::write(&path, text) {
        eprintln!("sheaf-trilateral: cannot write {}: {error}", path.display());
        std::process::exit(2);
    }
    println!("result={}", path.display());
}

#[cfg(test)]
mod tests {
    use super::{parse, record_from};
    use serde_json::json;

    #[test]
    fn parse_reads_the_required_flags_and_every_binary() {
        let args = parse(
            [
                "--csv", "quotes.csv", "--rows", "10", "--out", "results",
                "--binary", "native=a.exe", "--binary", "fallback=b.exe",
                "--timestamp", "2026-12-05_12-23-57 +05:30",
            ]
            .iter()
            .map(|item| item.to_string()),
        )
        .expect("valid arguments");
        assert_eq!(args.csv, std::path::Path::new("quotes.csv"));
        assert_eq!(args.rows, 10);
        assert_eq!(args.binaries.len(), 2);
        assert_eq!(args.binaries[0].0, "native");
        assert_eq!(args.binaries[1].1, std::path::Path::new("b.exe"));
    }

    #[test]
    fn parse_rejects_missing_and_malformed_flags() {
        for words in [
            vec![],
            vec!["--csv", "q.csv"],
            vec!["--csv", "q.csv", "--out", "r"],
            vec!["--csv", "q.csv", "--out", "r", "--binary", "nopath"],
            vec!["--csv", "q.csv", "--out", "r", "--binary", "=a.exe"],
            vec!["--csv", "q.csv", "--out", "r", "--binary", "n=a.exe", "--rows", "0"],
            vec!["--csv", "q.csv", "--out", "r", "--binary", "n=a.exe", "--rows", "many"],
            vec!["--csv", "q.csv", "--out", "r", "--binary", "n=a.exe", "--mystery"],
        ] {
            let words: Vec<String> = words.iter().map(|item| item.to_string()).collect();
            assert!(parse(words.clone()).is_err(), "accepted {words:?}");
        }
    }

    #[test]
    fn record_keeps_the_measured_fields_and_reports_a_failure() {
        let pass = json!({
            "backend": "cpp23",
            "source_label": "cpp23-native",
            "results": [{
                "query": "window",
                "ok": true,
                "output_rows": 1667,
                "checksum": "5b1d7a4c53dd7bd6",
                "program_fnv1a": "abc",
                "elapsed_us": 671727,
                "tql": "MATCH HYPERCELL t: Tick;",
                "plan": ["Rust aggregate fold"],
            }],
        });
        let record = record_from("native", "window", &pass);
        assert_eq!(record["status"], "pass");
        assert_eq!(record["rows"], 1667);
        assert_eq!(record["elapsed_us"], 671727);
        assert_eq!(record["backend"], "cpp23");
        assert_eq!(record["tql"], "MATCH HYPERCELL t: Tick;");

        let fail = json!({ "results": [{ "ok": false, "error": "cell limit" }] });
        let record = record_from("native", "scan", &fail);
        assert_eq!(record["status"], "unsupported");
        assert_eq!(record["error"], "cell limit");
    }
}
