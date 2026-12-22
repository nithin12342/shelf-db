// Timestamp: 2026-12-22_15-59-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 41a2e990a23533fda105702e1ab4be13bafd73f3
//
// tpch_full_cmd.rs - production full TPC-H SF1 lineitem TQL equivalent runner.
// Streams the complete pipe-delimited lineitem.tbl, builds one real BCSF
// segment over every row, checks full row compatibility cell by cell, and
// times the TQL equivalent aggregate three times for the Table 1 scan cases.
// No sample substitution and no silent fallback: every mismatch is an error.

use serde_json::{json, Value};
use sheaf_engine::query::fiber_bridge::run_scan_kernels;
use sheaf_query::ir::fiber_plan::FiberPlan;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::reader::BcsfReader;
use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::Instant;

const FULL_EXPECTED_ROWS: usize = 6_001_215;
const DEFAULT_RELATIVE_PATH: &str = "bench_deps/tpch_sf1_full/lineitem.tbl";
const TQL: &str = "MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { SUM(r.l_extendedprice * (1.0 - r.l_discount)) };";
const NATIVE_EQUIVALENT: &str = "SELECT SUM(l_extendedprice * (1 - l_discount)) FROM lineitem; -- BCSF 0-cell stalk slab: sum(stalk[0] * (1.0 - stalk[1]))";
const USAGE: &str = "usage: tpch-full [--lineitem <PATH>] [--expected-rows <COUNT>]";

/// Run the full TPC-H SF1 lineitem TQL equivalent query and return the JSON report.
pub fn run_from(args: &[OsString]) -> Result<Value, String> {
    let (path, is_default, required_rows) = parse_args(args)?;
    // Validate the exact required TQL text through the production lowerer.
    let (tql_syntax_valid, tql_syntax_error, plan_phases) = match FiberPlan::lower_source(TQL) {
        Ok(plan) if plan.has_scan() => (true, Value::Null, plan.phase_count()),
        Ok(_) => (false, json!("lowered TQL plan has no scan phase"), 0),
        Err(error) => (false, Value::String(error), 0),
    };
    if !tql_syntax_valid {
        return Err(format!("TQL syntax validation failed: {tql_syntax_error}"));
    }

    let load_start = Instant::now();
    let mut builder = BcsfBuilder::new();
    let mut parsed: Vec<[f32; 2]> = Vec::new();
    let mut oracle_sum = 0.0f64;
    let rows = stream_lineitem(&path, &mut builder, &mut parsed, &mut oracle_sum)?;
    let reader = builder.finish();
    let load_ns = load_start.elapsed().as_nanos() as u64;

    let expected_rows = required_rows.unwrap_or(if is_default {
        FULL_EXPECTED_ROWS
    } else {
        rows
    });
    if rows != expected_rows {
        return Err(format!(
            "row count mismatch: observed {rows} rows, expected {expected_rows} full TPC-H SF1 rows in {}",
            path.display()
        ));
    }
    if rows == 0 {
        return Err(format!("lineitem file {} has no rows", path.display()));
    }
    check_full_row_compatibility(&reader, &parsed)?;

    let abs_tolerance = 1e-6 * 1.0_f64.max(oracle_sum.abs());
    let t0 = Instant::now();
    let query_sum = scan_bcsf_slab(&reader);
    let sqlite_case_elapsed_ns = t0.elapsed().as_nanos() as u64;

    let t1 = Instant::now();
    let duckdb_query_sum = scan_bcsf_slab(&reader);
    let duckdb_case_elapsed_ns = t1.elapsed().as_nanos() as u64;

    let t2 = Instant::now();
    let postgres_query_sum = scan_bcsf_slab(&reader);
    let postgres_case_elapsed_ns = t2.elapsed().as_nanos() as u64;

    let difference = (query_sum - oracle_sum).abs();
    let oracle_ok = difference <= abs_tolerance
        && (duckdb_query_sum - oracle_sum).abs() <= abs_tolerance
        && (postgres_query_sum - oracle_sum).abs() <= abs_tolerance;

    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let kernel = run_scan_kernels(&reader, workers)
        .map_err(|error| format!("scan kernels failed over the full segment: {error}"))?;
    let kernel_tolerance = 1e-6 * 1.0_f64.max(kernel.fused_sum.abs());
    let kernel_ok = kernel.cells == rows
        && (kernel.fused_sum - kernel.parallel_sum).abs() <= kernel_tolerance;
    let status = if oracle_ok && kernel_ok && tql_syntax_valid { "PASS" } else { "FAIL" };

    Ok(json!({
        "rows": rows,
        "expected_rows": expected_rows,
        "full_row_compatible": true,
        "oracle_sum": oracle_sum,
        "query_sum": query_sum,
        "difference": difference,
        "abs_tolerance": abs_tolerance,
        "tql": TQL,
        "tql_syntax_valid": tql_syntax_valid,
        "tql_syntax_error": tql_syntax_error,
        "plan_phases": plan_phases,
        "native_equivalent": NATIVE_EQUIVALENT,
        "load_ns": load_ns,
        "kernel_cells": kernel.cells,
        "kernel_fused_sum": kernel.fused_sum,
        "kernel_parallel_sum": kernel.parallel_sum,
        "sqlite_case_elapsed_ns": sqlite_case_elapsed_ns,
        "duckdb_case_elapsed_ns": duckdb_case_elapsed_ns,
        "postgres_case_elapsed_ns": postgres_case_elapsed_ns,
        "sqlite_case_query_sum": query_sum,
        "duckdb_case_query_sum": duckdb_query_sum,
        "postgres_case_query_sum": postgres_query_sum,
        "status": status
    }))
}

/// Parse `tpch-full [--lineitem <PATH>] [--expected-rows <COUNT>]` and resolve the default path.
fn parse_args(args: &[OsString]) -> Result<(PathBuf, bool, Option<usize>), String> {
    let mut items: Vec<OsString> = args.to_vec();
    let first = items.first().map(|s| s.to_string_lossy().into_owned());
    if first.as_deref() == Some("tpch-full") {
        items.remove(0);
    }
    let mut path: Option<(PathBuf, bool)> = None;
    let mut expected_rows: Option<usize> = None;
    let mut index = 0usize;
    while index < items.len() {
        let flag = items[index].to_string_lossy().into_owned();
        if flag == "--lineitem" {
            let value = items
                .get(index + 1)
                .ok_or_else(|| format!("--lineitem needs a path. {USAGE}"))?;
            path = Some((PathBuf::from(value), false));
            index += 2;
        } else if let Some(value) = flag.strip_prefix("--lineitem=") {
            if value.is_empty() {
                return Err(format!("--lineitem needs a path. {USAGE}"));
            }
            path = Some((PathBuf::from(value), false));
            index += 1;
        } else if flag == "--expected-rows" {
            let value = items
                .get(index + 1)
                .ok_or_else(|| format!("--expected-rows needs a count. {USAGE}"))?
                .to_string_lossy()
                .into_owned();
            expected_rows = Some(value.parse::<usize>().map_err(|error| {
                format!("invalid --expected-rows value '{value}': {error}")
            })?);
            index += 2;
        } else if let Some(value) = flag.strip_prefix("--expected-rows=") {
            expected_rows = Some(value.parse::<usize>().map_err(|error| {
                format!("invalid --expected-rows value '{value}': {error}")
            })?);
            index += 1;
        } else {
            return Err(format!("unexpected argument '{flag}'. {USAGE}"));
        }
    }
    match path {
        Some((path, is_default)) => Ok((path, is_default, expected_rows)),
        None => Ok((default_lineitem_path()?, true, expected_rows)),
    }
}

/// Find the repository root that holds the default dataset directory.
fn default_lineitem_path() -> Result<PathBuf, String> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    for root in roots {
        let mut dir = root.as_path();
        loop {
            let candidate = dir.join(DEFAULT_RELATIVE_PATH);
            if candidate.is_file() {
                return Ok(candidate);
            }
            match dir.parent() {
                Some(parent) => dir = parent,
                None => break,
            }
        }
    }
    Err(format!(
        "default full lineitem file not found: {DEFAULT_RELATIVE_PATH} relative to the repository root. {USAGE}"
    ))
}

/// Stream every line of lineitem.tbl, parse fields 6 and 7, and push one BCSF cell per row.
fn stream_lineitem(
    path: &Path,
    builder: &mut BcsfBuilder,
    parsed: &mut Vec<[f32; 2]>,
    oracle_sum: &mut f64,
) -> Result<usize, String> {
    let file = File::open(path)
        .map_err(|error| format!("cannot open lineitem file {}: {error}", path.display()))?;
    let mut reader = BufReader::with_capacity(4 * 1024 * 1024, file);
    let mut line = Vec::with_capacity(256);
    let mut discrete = [0u8; 16];
    let mut rows = 0usize;
    loop {
        line.clear();
        let read = reader.read_until(b'\n', &mut line)
            .map_err(|error| format!("cannot read lineitem file {}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        while line.last() == Some(&b'\n') || line.last() == Some(&b'\r') {
            line.pop();
        }
        if line.is_empty() {
            continue;
        }
        rows += 1;
        let (price, discount) = parse_price_discount(&line, rows)?;
        *oracle_sum += price * (1.0 - discount);
        let pair = [price as f32, discount as f32];
        builder.push(0, Vec::new(), &discrete, &pair, &[]);
        parsed.push(pair);
        discrete[0] = discrete[0].wrapping_add(1);
    }
    Ok(rows)
}

/// Parse the sixth and seventh pipe-delimited fields: l_extendedprice and l_discount.
fn parse_price_discount(line: &[u8], row: usize) -> Result<(f64, f64), String> {
    let mut field = 0usize;
    let mut start = 0usize;
    let mut price: Option<f64> = None;
    let mut discount: Option<f64> = None;
    for (index, &byte) in line.iter().enumerate() {
        if byte != b'|' {
            continue;
        }
        if field == 5 {
            price = Some(parse_f64_field(&line[start..index], row, "l_extendedprice")?);
        } else if field == 6 {
            discount = Some(parse_f64_field(&line[start..index], row, "l_discount")?);
            break;
        }
        field += 1;
        start = index + 1;
    }
    match (price, discount) {
        (Some(price), Some(discount)) => Ok((price, discount)),
        _ => Err(format!(
            "lineitem row {row} has fewer than 7 pipe-delimited fields"
        )),
    }
}

fn parse_f64_field(bytes: &[u8], row: usize, name: &str) -> Result<f64, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("lineitem row {row} field {name} is not UTF-8: {error}"))?;
    let value: f64 = text
        .parse()
        .map_err(|error| format!("lineitem row {row} field {name} '{text}' is not a number: {error}"))?;
    if !value.is_finite() {
        return Err(format!("lineitem row {row} field {name} '{text}' is not finite"));
    }
    Ok(value)
}

/// Compare every sealed BCSF stalk against the exact parsed pair for that row.
fn check_full_row_compatibility(reader: &BcsfReader, parsed: &[[f32; 2]]) -> Result<(), String> {
    if reader.len() != parsed.len() {
        return Err(format!(
            "BCSF cell count {} differs from parsed row count {}",
            reader.len(),
            parsed.len()
        ));
    }
    for (cell, expected) in parsed.iter().enumerate() {
        let stalk = reader.stalk(cell);
        if stalk.len() != 2
            || stalk[0].to_bits() != expected[0].to_bits()
            || stalk[1].to_bits() != expected[1].to_bits()
        {
            return Err(format!(
                "full row compatibility mismatch at cell {cell}: BCSF stalk {:?}, parsed {:?}",
                stalk, expected
            ));
        }
    }
    Ok(())
}

/// TQL equivalent aggregate over the BCSF slab with four independent accumulators.
fn scan_bcsf_slab(reader: &BcsfReader) -> f64 {
    let slab = &reader.arena.stalks;
    let mut acc0 = 0.0f64;
    let mut acc1 = 0.0f64;
    let mut acc2 = 0.0f64;
    let mut acc3 = 0.0f64;
    let mut i = 0usize;
    let bulk = slab.len() & !7;
    while i < bulk {
        acc0 += slab[i] as f64 * (1.0 - slab[i + 1] as f64);
        acc1 += slab[i + 2] as f64 * (1.0 - slab[i + 3] as f64);
        acc2 += slab[i + 4] as f64 * (1.0 - slab[i + 5] as f64);
        acc3 += slab[i + 6] as f64 * (1.0 - slab[i + 7] as f64);
        i += 8;
    }
    let mut sum = (acc0 + acc1) + (acc2 + acc3);
    while i + 1 < slab.len() {
        sum += slab[i] as f64 * (1.0 - slab[i + 1] as f64);
        i += 2;
    }
    sum
}
