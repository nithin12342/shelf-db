// Timestamp: 2026-12-22_15-20-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 4ed826346db22959411629674054f397bd877426
//
// tql_file_cmd.rs - production TQL file runner for the installed binary.
// The runner reads one TQL source file, or one inline TQL program, and
// executes it through the production bulk topological executor. It reports
// measured elapsed time and the real row count as JSON. No fallback path.

use serde_json::{json, Map, Value};
use sheaf_app::model::QueryOutput;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Instant;

const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;
const USAGE: &str = "usage: tql-file <PATH> [--rows-only] | tql <PROGRAM>";

/// Execute a TQL file or inline program and return the measured JSON report.
/// Argument forms: `tql-file <PATH>`, `tql-file <PATH> --rows-only`, and
/// `tql <PROGRAM>`. Every execution error returns an explicit Err.
pub fn run_from(args: &[OsString]) -> Result<Value, String> {
    let command = args
        .first()
        .ok_or_else(|| format!("missing command. {USAGE}"))?
        .to_str()
        .ok_or_else(|| "command is not valid Unicode text".to_owned())?;
    match command {
        "tql-file" => run_file(args),
        "tql" => run_inline(args),
        other => Err(format!("unknown command: {other}. {USAGE}")),
    }
}

fn run_file(args: &[OsString]) -> Result<Value, String> {
    if args.len() < 2 || args.len() > 3 {
        return Err(format!(
            "tql-file expects one path and an optional --rows-only flag. {USAGE}"
        ));
    }
    let path = PathBuf::from(&args[1]);
    let rows_only = match args.get(2) {
        None => false,
        Some(flag) if flag.to_str() == Some("--rows-only") => true,
        Some(other) => {
            return Err(format!(
                "unexpected tql-file argument: {}. {USAGE}",
                other.to_string_lossy()
            ))
        }
    };
    let bytes = std::fs::read(&path)
        .map_err(|error| format!("cannot read TQL file {}: {error}", path.display()))?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(format!(
            "TQL file {} is {} bytes and exceeds the 64 MiB ({} byte) limit",
            path.display(),
            bytes.len(),
            MAX_FILE_BYTES
        ));
    }
    let program = String::from_utf8(bytes)
        .map_err(|error| format!("TQL file {} is not valid UTF-8: {error}", path.display()))?;
    report(&program, "file", Some(&path), rows_only)
}

fn run_inline(args: &[OsString]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!("tql expects exactly one inline program argument. {USAGE}"));
    }
    let program = args[1]
        .to_str()
        .ok_or_else(|| "inline TQL program is not valid Unicode text".to_owned())?;
    report(program, "inline", None, false)
}

fn report(
    program: &str,
    source: &str,
    path: Option<&Path>,
    rows_only: bool,
) -> Result<Value, String> {
    let start = Instant::now();
    let output = sheaf_app::topological::execute_bulk(program)
        .map_err(|error| format!("TQL execution failed: {error}"))?;
    let elapsed_ns = start.elapsed().as_nanos() as u64;
    let mut report = Map::new();
    report.insert("status".into(), json!("PASS"));
    report.insert("source".into(), json!(source));
    if let Some(path) = path {
        report.insert("path".into(), json!(path.to_string_lossy()));
    }
    report.insert("bytes".into(), json!(program.len()));
    report.insert("elapsed_ns".into(), json!(elapsed_ns));
    report.insert("rows".into(), json!(output.rows.len()));
    if !rows_only {
        report.insert("columns".into(), json!(output.columns.len()));
        report.insert("first_row".into(), first_row(&output));
    }
    Ok(Value::Object(report))
}

fn first_row(output: &QueryOutput) -> Value {
    match output.rows.first() {
        None => Value::Null,
        Some(row) => Value::Array(row.iter().map(|cell| json!(cell.text())).collect()),
    }
}
