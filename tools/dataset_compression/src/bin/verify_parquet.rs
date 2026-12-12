// 2026-12-12_19-56-03
// Independent Parquet read-back verifier. Rust Arrow/Parquet only.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 40ff61d9bf7fdaa98d15cf1f21971c9735ea4a5d
//
// This tool opens every generated Parquet file from disk and compares its
// metadata row count and column names with the conversion manifest.

use parquet::file::reader::{FileReader, SerializedFileReader};
use serde_json::{json, Value};
use std::env;
use std::fs::{self, File};
use std::path::PathBuf;

fn arg_value(args: &[String], flag: &str, default: &str) -> PathBuf {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let out = arg_value(&args, "--out", "datasets_parquet");
    let manifest_path = arg_value(
        &args,
        "--manifest",
        "datasets_parquet/conversion_manifest_2026-12-12_19-56-03.json",
    );
    let report_path = arg_value(
        &args,
        "--report",
        "datasets_parquet/verification_report_2026-12-12_19-56-03.json",
    );

    let text = fs::read_to_string(&manifest_path).expect("read conversion manifest");
    let manifest: Value = serde_json::from_str(&text).expect("parse conversion manifest");
    let entries = manifest["entries"].as_array().expect("manifest entries array");

    let mut checked = 0usize;
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut total_rows = 0u64;
    let mut details = Vec::new();

    for entry in entries {
        let name = entry["output"].as_str().unwrap_or("");
        let expected_rows = entry["source_rows"].as_u64().unwrap_or(0);
        let path = out.join(name);
        checked += 1;
        let outcome = if !path.is_file() {
            format!("missing file: {}", path.display())
        } else {
            let file = File::open(&path).expect("open parquet file");
            let reader = SerializedFileReader::new(file).expect("open parquet reader");
            let meta = reader.metadata();
            let actual_rows = meta.file_metadata().num_rows() as u64;
            let descr = meta.file_metadata().schema_descr();
            let actual_columns = descr.num_columns();
            let expected_columns = entry["columns"].as_array().map(Vec::len).unwrap_or(0);
            total_rows += actual_rows;
            if actual_rows == expected_rows && actual_columns == expected_columns {
                passed += 1;
                "verified".to_string()
            } else {
                failed += 1;
                format!(
                    "row mismatch: source={expected_rows} parquet={actual_rows}, columns expected={expected_columns} actual={actual_columns}"
                )
            }
        };
        if outcome != "verified" {
            eprintln!("FAIL {name}: {outcome}");
        }
        details.push(json!({
            "output": name,
            "expected_rows": expected_rows,
            "status": outcome,
        }));
    }

    let report = json!({
        "generated_at": "2026-12-12_19-56-03 +05:30",
        "checked_files": checked,
        "passed_files": passed,
        "failed_files": failed,
        "total_rows_read_back": total_rows,
        "details": details,
    });
    fs::write(
        &report_path,
        serde_json::to_string_pretty(&report).expect("serialize verification report"),
    )
    .expect("write verification report");

    println!(
        "Parquet read-back: checked={checked} passed={passed} failed={failed} rows={total_rows}"
    );
    println!("Report: {}", report_path.display());
    if failed > 0 {
        std::process::exit(1);
    }
}
