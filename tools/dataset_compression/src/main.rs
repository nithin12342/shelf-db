// 2026-12-12_19-56-03
// Rust Arrow/Parquet dataset compression tool. Entry point.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 40ff61d9bf7fdaa98d15cf1f21971c9735ea4a5d

mod convert;
mod manifest;
mod spec;

use convert::convert_spec;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use spec::build_specs;

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn stage_unconverted_assets(
    raw: &Path,
    out: &Path,
) -> Result<Vec<(String, String)>, String> {
    let assets = out.join("unconverted_assets");
    fs::create_dir_all(&assets).map_err(|e| e.to_string())?;
    let main = raw.join("shelf_db_all_datasets");
    let attached = raw.join("attached_datasets_full_2026-11-29_18-43-00");

    let groups: Vec<(&Path, &[(&str, &str)])> = vec![
        (
            &main,
            &[
                ("tree_json_olap/ClickBench-main.zip", "Benchmark result JSON and SQL query metadata. No tabular dataset inside."),
                ("redis_kv/memtier_benchmark-master.zip", "Tooling source and command JSON specifications. No data table inside."),
                ("timeseries_tsbs/tsbs-master.zip", "Tooling source. Its one data file is a test fixture, not a dataset."),
                ("tpch/tpch-kit-master.zip", "SQL query definitions and generator source. No data table inside."),
                ("nosql_ycsb/ycsb-0.17.0.tar.gz", "Tooling source. No data table inside."),
                ("graph_production/ldbc_snb_interactive_v1_impls-main.zip", "Duplicate of the attached LDBC archive, already extracted and converted."),
                ("README.md", "Documentation, not a tabular dataset."),
            ],
        ),
        (
            &attached,
            &[
                ("graph_production/soc-LiveJournal1.txt.gz", "Byte-identical duplicate of the graph dataset in the main archive."),
                ("graph/facebook_combined.txt.gz", "Byte-identical duplicate of the graph dataset in the main archive."),
                ("graph_production/ldbc_snb_interactive_v1_impls-main.zip", "Duplicate of the nested LDBC archive, already extracted and converted."),
            ],
        ),
    ];

    let mut logged = Vec::new();
    for (base, items) in groups {
        for (relative, reason) in items {
            let source = base.join(relative);
            if !source.is_file() {
                continue;
            }
            let name = Path::new(relative)
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or("asset")
                .to_string();
            let destination = assets.join(&name);
            if !destination.exists() {
                fs::copy(&source, &destination).map_err(|e| e.to_string())?;
            }
            logged.push((name, reason.to_string()));
        }
    }
    Ok(logged)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let raw = PathBuf::from(arg_value(&args, "--raw").unwrap_or_else(|| "_old_dataset_copies_manual_review/extracted_raw".to_string()));
    let out = PathBuf::from(arg_value(&args, "--out").unwrap_or_else(|| "datasets_parquet".to_string()));
    let manifest = PathBuf::from(arg_value(&args, "--manifest").unwrap_or_else(|| "datasets_parquet/conversion_manifest_2026-12-12_19-56-03.json".to_string()));

    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let specs = build_specs(&raw);
    println!("Dataset specs discovered: {}", specs.len());

    let mut results = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for (index, item) in specs.iter().enumerate() {
        println!("[{}/{}] converting {}", index + 1, specs.len(), item.output);
        match convert_spec(item, &raw, &out) {
            Ok(result) => {
                println!(
                    "    rows={} parquet_rows={} ratio={:.2}x status={}",
                    result.source_rows,
                    result.parquet_rows,
                    if result.parquet_bytes == 0 { 0.0 } else { result.source_bytes as f64 / result.parquet_bytes as f64 },
                    result.status
                );
                results.push(result);
            }
            Err(error) => {
                eprintln!("    FAILED {}: {error}", item.output);
                failures.push(format!("{}: {error}", item.output));
            }
        }
    }

    let skipped = stage_unconverted_assets(&raw, &out)?;
    if let Some(parent) = manifest.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    manifest::write_manifest(&manifest, &results, &skipped)?;
    println!("Manifest written: {}", manifest.display());
    println!("Converted: {}, failed: {}, unconverted assets: {}", results.len(), failures.len(), skipped.len());

    if !failures.is_empty() {
        return Err(format!("{} conversion(s) failed", failures.len()));
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR: {error}");
        std::process::exit(1);
    }
}
