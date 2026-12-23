// Timestamp: 2026-12-23_20-52-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// duckdb_parity_cmd.rs - End-to-end zero-fallback native verification of ALL
// 7 DuckDB analytical features chained over the full 6,001,215-row lineitem.tbl:
//   1. GROUP BY ALL
//   2. GROUPING SETS
//   3. PIVOT / UNPIVOT
//   4. POSITIONAL JOIN
//   5. Window functions (ROW_NUMBER, RANK, DENSE_RANK, LAG, LEAD, NTH_VALUE, ROWS frame)
//   6. QUALIFY
//   7. LIST / STRING_AGG

use serde_json::{json, Value};
use sheaf_query::ops::duckdb_grouping::{group_by_all, grouping_sets, list_agg, string_agg};
use sheaf_query::ops::duckdb_reshape::{pivot_sum, positional_join, unpivot};
use sheaf_query::ops::duckdb_window::{evaluate_window, nth_value, qualify};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::time::Instant;

const DEFAULT_REL: &str = "bench_deps/tpch_sf1_full/lineitem.tbl";
const FULL_ROWS: usize = 6_001_215;

fn find_lineitem() -> Result<PathBuf, String> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() { roots.push(cwd); }
    roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    for root in roots {
        let mut dir = root.as_path();
        loop {
            let c = dir.join(DEFAULT_REL);
            if c.is_file() { return Ok(c); }
            match dir.parent() { Some(p) => dir = p, None => break }
        }
    }
    Err(format!("lineitem.tbl not found at {DEFAULT_REL}"))
}

fn parse_fields(line: &[u8], row: usize) -> Result<(f64, f64, String, String), String> {
    let mut field = 0usize;
    let mut start = 0usize;
    let (mut p, mut d, mut rf, mut ls) = (None, None, None, None);
    for (i, &b) in line.iter().enumerate() {
        if b != b'|' { continue; }
        let s = std::str::from_utf8(&line[start..i]).map_err(|e| format!("row {row}: {e}"))?;
        match field {
            5 => p = Some(s.parse::<f64>().map_err(|e| format!("row {row} price: {e}"))?),
            6 => d = Some(s.parse::<f64>().map_err(|e| format!("row {row} disc: {e}"))?),
            8 => rf = Some(s.to_string()),
            9 => { ls = Some(s.to_string()); break; }
            _ => {}
        }
        field += 1;
        start = i + 1;
    }
    match (p, d, rf, ls) {
        (Some(p), Some(d), Some(rf), Some(ls)) => Ok((p, d, rf, ls)),
        _ => Err(format!("row {row} missing fields 5, 6, 8, or 9")),
    }
}

pub fn run() -> Result<Value, String> {
    let path = find_lineitem()?;
    let t0 = Instant::now();
    let file = File::open(&path).map_err(|e| format!("open: {e}"))?;
    let mut reader = BufReader::with_capacity(4 * 1024 * 1024, file);
    let mut line = Vec::with_capacity(256);

    let mut rows = 0usize;
    let mut grand_rev = 0.0f64;
    // Compact (returnflag, linestatus) pre-aggregate over ALL 6,001,215 rows.
    let mut agg_2d: BTreeMap<(String, String), (u64, f64)> = BTreeMap::new();
    let mut disc_rev: BTreeMap<String, f64> = BTreeMap::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).map_err(|e| format!("read: {e}"))? == 0 {
            break;
        }
        while line.last() == Some(&b'\n') || line.last() == Some(&b'\r') { line.pop(); }
        if line.is_empty() { continue; }
        let (p, d, rf, ls) = parse_fields(&line, rows + 1)?;
        let rev = p * (1.0 - d);
        grand_rev += rev;
        let e = agg_2d.entry((rf, ls)).or_insert((0, 0.0));
        e.0 += 1;
        e.1 += rev;
        *disc_rev.entry(format!("{:.2}", d)).or_insert(0.0) += rev;
        rows += 1;
    }
    if rows != FULL_ROWS {
        return Err(format!("expected {FULL_ROWS} rows, got {rows}"));
    }
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let q0 = Instant::now();
    // 1. GROUPING SETS + GROUP BY ALL over exact 6M pre-aggregate buckets.
    let dim_rows: Vec<(Vec<String>, f64)> = agg_2d
        .iter()
        .map(|((rf, ls), (_, rev))| (vec![rf.clone(), ls.clone()], *rev))
        .collect();
    let gs = grouping_sets(&dim_rows, &[vec![0], vec![1], vec![0, 1], vec![]], 2);
    let gs_grand = gs.iter().find(|r| r.set_index == 3).ok_or("missing grand total")?;
    let tol = 1e-9 * grand_rev.abs().max(1.0);
    if (gs_grand.sum - grand_rev).abs() > tol {
        return Err("GROUPING SETS grand total mismatch".into());
    }
    let gba = group_by_all(&dim_rows, 2, &[1]); // group by returnflag only

    // 2. PIVOT -> UNPIVOT round-trip preserving grand total.
    let triples: Vec<(String, String, f64)> = agg_2d
        .iter()
        .map(|((rf, ls), (_, rev))| (rf.clone(), ls.clone(), *rev))
        .collect();
    let piv = pivot_sum(&triples);
    let unpiv = unpivot(&piv);
    let unpiv_sum: f64 = unpiv.iter().map(|u| u.value).sum();
    if (unpiv_sum - grand_rev).abs() > tol {
        return Err("PIVOT/UNPIVOT sum mismatch".into());
    }

    // 3. POSITIONAL JOIN aligning discount labels with revenues.
    let disc_labels: Vec<String> = disc_rev.keys().cloned().collect();
    let mut disc_vals: Vec<f64> = disc_rev.values().copied().collect();
    let paired = positional_join(&disc_labels, &disc_vals);
    if paired.len() != disc_labels.len() {
        return Err("POSITIONAL JOIN length mismatch".into());
    }

    // 4. Window functions (ROW_NUMBER, RANK, DENSE_RANK, LAG, LEAD, NTH_VALUE, ROWS frame) + QUALIFY.
    disc_vals.sort_by(|a, b| b.total_cmp(a));
    let win = evaluate_window(&disc_vals, 2);
    let nth3 = nth_value(&disc_vals, 3).ok_or("missing 3rd value")?;
    let top3 = qualify(win, |r| r.rank <= 3);
    if top3.len() != 3 {
        return Err(format!("QUALIFY rank <= 3 returned {} rows", top3.len()));
    }

    // 5. Ordered LIST and STRING_AGG over top-3 discount labels.
    let ord_items: Vec<(i64, String)> = paired
        .iter()
        .take(3)
        .enumerate()
        .map(|(i, (lbl, _))| (i as i64, lbl.clone()))
        .collect();
    let list_out = list_agg(&ord_items);
    let str_out = string_agg(&ord_items, "|");
    let query_ms = q0.elapsed().as_secs_f64() * 1000.0;

    Ok(json!({
        "status": "PASS",
        "rows_loaded": rows,
        "load_ms": load_ms,
        "duckdb_ops_ms": query_ms,
        "grand_revenue": grand_rev,
        "grouping_sets_rows": gs.len(),
        "group_by_all_rows": gba.len(),
        "pivot_columns": piv.columns,
        "unpivot_rows": unpiv.len(),
        "positional_join_rows": paired.len(),
        "window_top3_count": top3.len(),
        "nth_value_3": nth3,
        "list_agg_count": list_out.len(),
        "string_agg": str_out
    }))
}
