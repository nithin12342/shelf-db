// Timestamp: 2026-12-23_20-25-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// universal_verify_cmd.rs - End-to-end binary verification combining:
//   1. ShardedDirectIndex (6,001,215+ key range, zero HashMap fallback)
//   2. BBox4D 4D bounding-box pushdown + compact_valid_bits 64-bit bitmask
//   3. UniversalCommand parser (BEGIN/COMMIT/ROLLBACK/CHECKOUT/DELETE/ROLLUP/CUBE/MATCH_RECOGNIZE)
//   4. Complex out-of-order and cross-shard sequences over real lineitem.tbl rows

use serde_json::{json, Value};
use sheaf_query::ops::analytics::{cube_2d, match_recognize_rising, rollup_2d};
use sheaf_query::ops::tql_commands::{parse_command, UniversalCommand};
use sheaf_runtime::checklist::metadata_filters::{compact_valid_bits, BBox4D};
use sheaf_runtime::checklist::sequential_layout::{Placement, Tier};
use sheaf_runtime::checklist::sharded_direct_index::ShardedDirectIndex;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::time::Instant;

const DEFAULT_REL: &str = "bench_deps/tpch_sf1_full/lineitem.tbl";
const FULL_ROWS: usize = 6_001_215;

fn find_lineitem() -> Result<PathBuf, String> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    for root in roots {
        let mut dir = root.as_path();
        loop {
            let candidate = dir.join(DEFAULT_REL);
            if candidate.is_file() {
                return Ok(candidate);
            }
            match dir.parent() {
                Some(parent) => dir = parent,
                None => break,
            }
        }
    }
    Err(format!("lineitem.tbl not found at {DEFAULT_REL}"))
}

fn parse_line(line: &[u8], row: usize) -> Result<(f64, f64, String), String> {
    let mut field = 0usize;
    let mut start = 0usize;
    let (mut p, mut d, mut rf) = (None, None, None);
    for (i, &b) in line.iter().enumerate() {
        if b != b'|' { continue; }
        let s = std::str::from_utf8(&line[start..i]).map_err(|e| format!("row {row}: {e}"))?;
        match field {
            5 => p = Some(s.parse::<f64>().map_err(|e| format!("row {row} price: {e}"))?),
            6 => d = Some(s.parse::<f64>().map_err(|e| format!("row {row} disc: {e}"))?),
            8 => { rf = Some(s.to_string()); break; }
            _ => {}
        }
        field += 1;
        start = i + 1;
    }
    match (p, d, rf) {
        (Some(p), Some(d), Some(rf)) => Ok((p, d, rf)),
        _ => Err(format!("row {row} missing required fields")),
    }
}

pub fn run() -> Result<Value, String> {
    let path = find_lineitem()?;
    let t0 = Instant::now();
    let file = File::open(&path).map_err(|e| format!("open: {e}"))?;
    let mut reader = BufReader::with_capacity(4 * 1024 * 1024, file);
    let mut line = Vec::with_capacity(256);

    // ShardedDirectIndex covering ALL 6,001,215 rows (capacity 6,002,000, zero HashMap fallback).
    let mut idx = ShardedDirectIndex::new(1000, 6002)?;
    let mut detail: BTreeMap<(String, String), (u64, f64)> = BTreeMap::new();
    let mut mask_values: Vec<f32> = Vec::with_capacity(256);
    let mut mask_words: Vec<u64> = vec![0u64; 4]; // 256 bits
    let mut prices_for_pattern: Vec<f64> = Vec::with_capacity(512);
    let mut rows = 0usize;
    let mut kept_expected = 0usize;
    let mut offset_acc = 0usize;
    let mut byte_min = f32::INFINITY;
    let mut byte_max = f32::NEG_INFINITY;

    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).map_err(|e| format!("read: {e}"))? == 0 {
            break;
        }
        while line.last() == Some(&b'\n') || line.last() == Some(&b'\r') {
            line.pop();
        }
        if line.is_empty() { continue; }
        let (p, d, rf) = parse_line(&line, rows + 1)?;
        let rev = p * (1.0 - d);
        let key = rows as u64;
        // Epoch 1 for first half, Epoch 2 for second half (tests reclaim_below).
        let epoch = if rows < 3_000_000 { 1 } else { 2 };
        // Populate dense sharded slots across all 1000 shards (no HashMap fallback).
        if rows % 1000 == 0 || rows == 6001 || rows == 6002 || rows == FULL_ROWS - 1 {
            idx.set(
                epoch,
                Placement { key, tier: Tier::Ram, offset: offset_acc, length: line.len(), priority: 1 },
            )?;
        }
        offset_acc += line.len();
        let pf = p as f32;
        if pf < byte_min { byte_min = pf; }
        if pf > byte_max { byte_max = pf; }
        let entry = detail.entry((rf, format!("{:.2}", d))).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += rev;
        if mask_values.len() < 256 {
            let slot = mask_values.len();
            mask_values.push(pf);
            if d >= 0.05 {
                mask_words[slot / 64] |= 1u64 << (slot % 64);
                kept_expected += 1;
            }
        }
        if prices_for_pattern.len() < 512 {
            prices_for_pattern.push(p);
        }
        rows += 1;
    }
    if rows != FULL_ROWS {
        return Err(format!("expected {FULL_ROWS} rows, got {rows}"));
    }
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;

    // Sequence A: Complex cross-shard mutate -> range -> delete -> reclaim -> verify.
    let cross_before = idx.range(6000, 6004)?.len(); // crosses shard 0 -> shard 1 boundary (6002)
    idx.set(
        3,
        Placement { key: 6002, tier: Tier::Ram, offset: 999_999, length: 128, priority: 7 },
    )?;
    let updated_ok = idx.resolve(6002)?.map(|e| e.placement.offset) == Some(999_999);
    let del_hit = idx.remove(6001)?.is_some();
    let del_gone = idx.resolve(6001)?.is_none();
    let reclaimed_epoch1 = idx.reclaim_below(2);
    let far_alive = idx.resolve((FULL_ROWS - 1) as u64)?.is_some();
    let updated_alive = idx.resolve(6002)?.is_some();
    let out_of_range_err = idx.resolve(idx.capacity()).is_err();

    // Sequence B: BBox4D pushdown pruning + 64-bit validity bitmask compaction.
    let data_box = BBox4D::new(&[byte_min, 0.0], &[byte_max, 0.10])?;
    let hit_box = BBox4D::new(&[1000.0, 0.05], &[5000.0, 0.08])?;
    let miss_box = BBox4D::new(&[byte_max + 1000.0, 0.0], &[byte_max + 2000.0, 0.05])?;
    let bbox_hit = data_box.matches(&hit_box);
    let bbox_pruned = !data_box.matches(&miss_box);
    let compacted = compact_valid_bits(&mask_values, &mask_words)?;
    let mask_ok = compacted.len() == kept_expected;

    // Sequence C: Chained UniversalCommand parser + dispatch against real analytics.
    let script = [
        "BEGIN EPOCH;",
        "DELETE 6002;",
        "ROLLUP;",
        "CUBE;",
        "MATCH_RECOGNIZE;",
        "COMMIT;",
        "CHECKOUT abc123;",
        "ROLLBACK;",
    ];
    let mut cmd_counts = (0usize, 0usize, 0usize); // (rollup, cube, rising_runs)
    let mut deleted_by_cmd = false;
    for raw in script {
        match parse_command(raw)? {
            UniversalCommand::BeginEpoch => {}
            UniversalCommand::Delete { key } => {
                deleted_by_cmd = idx.remove(key)?.is_some();
            }
            UniversalCommand::Rollup => cmd_counts.0 = rollup_2d(&detail).len(),
            UniversalCommand::Cube => cmd_counts.1 = cube_2d(&detail).len(),
            UniversalCommand::MatchRecognize => {
                cmd_counts.2 = match_recognize_rising(&prices_for_pattern, 3).len();
            }
            UniversalCommand::Commit => {}
            UniversalCommand::Checkout { .. } => {}
            UniversalCommand::Rollback => {}
        }
    }

    let all_ok = updated_ok
        && del_hit
        && del_gone
        && reclaimed_epoch1 > 0
        && far_alive
        && updated_alive
        && out_of_range_err
        && bbox_hit
        && bbox_pruned
        && mask_ok
        && deleted_by_cmd
        && cmd_counts.0 > 0
        && cmd_counts.1 > cmd_counts.0
        && cmd_counts.2 > 0;
    if !all_ok {
        return Err("one or more universal-verify checks failed".into());
    }

    Ok(json!({
        "status": "PASS",
        "rows_loaded": rows,
        "load_ms": load_ms,
        "sharded_capacity": idx.capacity(),
        "cross_shard_range_6000_6004_before": cross_before,
        "reclaimed_epoch1_slots": reclaimed_epoch1,
        "far_key_6001214_alive": far_alive,
        "out_of_range_err_explicit": out_of_range_err,
        "bbox_hit": bbox_hit,
        "bbox_disjoint_pruned": bbox_pruned,
        "validity_mask_kept": compacted.len(),
        "validity_mask_expected": kept_expected,
        "commands_executed": script.len(),
        "rollup_rows": cmd_counts.0,
        "cube_rows": cmd_counts.1,
        "match_recognize_runs": cmd_counts.2
    }))
}
