// 2026-12-20_17-12-18
// Platform helpers for the full ScyllaDB wide-column driver.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 360e3d9002ede38dfb36f6f41655273de0504add
// Container pattern: crates/sheaf-trilateral/src/bin/full_postgres_driver.rs

use chrono::Local;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

pub const RUNTIME: &str = "/usr/local/bin/youki";
pub const IMAGE: &str = "docker.io/scylladb/scylla:latest";
pub const PORT: &str = "59048:9042";
pub const KEYSPACE: &str = "shelfbench";
pub const TABLE: &str = "wide_rows";
// Seastar reports about 1.1 GiB available on this WSL host. 900M fits that floor.
pub const SEASTAR_MEMORY: &str = "900M";

static UNIT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub fn unit_name() -> String {
    format!(
        "shelfb-scylla-{}-{}",
        std::process::id(),
        UNIT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    )
}

pub struct Args {
    pub out: PathBuf,
    pub raw_csv: PathBuf,
    pub shelf_app: PathBuf,
    pub passes: usize,
    pub shelf_rows: usize,
}

pub fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut raw_csv = None;
    let mut shelf_app = None;
    let mut passes = 3usize;
    let mut shelf_rows = 200usize;
    let mut iter = std::env::args().skip(1);
    while let Some(flag) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{flag} requires a value"));
        match flag.as_str() {
            "--out" => out = Some(PathBuf::from(value()?)),
            "--raw-csv" => raw_csv = Some(PathBuf::from(value()?)),
            "--shelf-app" => shelf_app = Some(PathBuf::from(value()?)),
            "--passes" => passes = value()?.parse().map_err(|_| "bad passes".to_string())?,
            "--shelf-rows" => shelf_rows = value()?.parse().map_err(|_| "bad shelf rows".to_string())?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if passes == 0 || shelf_rows == 0 {
        return Err("passes and shelf rows must be positive".into());
    }
    Ok(Args {
        out: out.ok_or("--out is required")?,
        raw_csv: raw_csv.ok_or("--raw-csv is required")?,
        shelf_app: shelf_app.ok_or("--shelf-app is required")?,
        passes,
        shelf_rows,
    })
}

pub fn wsl(arguments: &[&str], stdin_file: Option<&Path>) -> Result<(bool, String), String> {
    let mut command = Command::new("wsl");
    command.args(["-d", "Ubuntu-22.04", "--"]);
    command.args(arguments);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(path) = stdin_file {
        command.stdin(Stdio::from(
            File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?,
        ));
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

pub fn podman(arguments: &[&str], stdin_file: Option<&Path>) -> Result<(bool, String), String> {
    let unit = unit_name();
    let mut all = vec![
        "systemd-run",
        "--scope",
        "--collect",
        "--unit",
        &unit,
        "podman",
        "--runtime",
        RUNTIME,
    ];
    all.extend_from_slice(arguments);
    wsl(&all, stdin_file)
}

pub fn git(args: &[&str]) -> String {
    Command::new("git")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

pub fn stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

pub fn median_us(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted[sorted.len() / 2]
}

pub fn count_from_cql(text: &str) -> Option<u64> {
    for line in text.lines() {
        let part = line.trim();
        if !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(value) = part.parse::<u64>() {
                return Some(value);
            }
        }
    }
    None
}
