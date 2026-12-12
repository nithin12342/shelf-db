// 2026-12-12_19-56-03
// Manifest writer for the Rust Arrow/Parquet dataset converter.
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Provenance commit at task start: 40ff61d9bf7fdaa98d15cf1f21971c9735ea4a5d

use serde_json::json;
use std::fs;
use std::path::Path;

use crate::convert::ConvResult;

pub fn write_manifest(
    path: &Path,
    results: &[ConvResult],
    skipped: &[(String, String)],
) -> Result<(), String> {
    let mut source_bytes = 0u64;
    let mut parquet_bytes = 0u64;
    let mut source_rows = 0u64;
    let mut verified = 0usize;

    let entries: Vec<_> = results
        .iter()
        .map(|r| {
            source_bytes += r.source_bytes;
            parquet_bytes += r.parquet_bytes;
            source_rows += r.source_rows;
            if r.status == "verified" {
                verified += 1;
            }
            json!({
                "source": r.source,
                "output": r.output,
                "source_format": r.format,
                "source_bytes": r.source_bytes,
                "parquet_bytes": r.parquet_bytes,
                "source_rows": r.source_rows,
                "parquet_rows": r.parquet_rows,
                "compression_ratio": if r.parquet_bytes == 0 { 0.0 } else {
                    (r.source_bytes as f64) / (r.parquet_bytes as f64)
                },
                "columns": r.columns,
                "parse_warnings": r.warnings,
                "verification": r.status,
            })
        })
        .collect();

    let unconverted: Vec<_> = skipped
        .iter()
        .map(|(name, reason)| json!({ "name": name, "reason": reason }))
        .collect();

    let document = json!({
        "generated_at": "2026-12-12_19-56-03 +05:30",
        "tool": "Rust arrow/parquet crates (no Python Parquet bindings)",
        "compression": "ZSTD level 7",
        "row_group_size_rows": 250000,
        "summary": {
            "converted_files": results.len(),
            "verified_files": verified,
            "total_source_bytes": source_bytes,
            "total_parquet_bytes": parquet_bytes,
            "compression_ratio": if parquet_bytes == 0 { 0.0 } else {
                (source_bytes as f64) / (parquet_bytes as f64)
            },
            "total_rows": source_rows,
            "unconverted_assets": skipped.len(),
        },
        "entries": entries,
        "unconverted": unconverted,
    });

    fs::write(
        path,
        serde_json::to_string_pretty(&document).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}
