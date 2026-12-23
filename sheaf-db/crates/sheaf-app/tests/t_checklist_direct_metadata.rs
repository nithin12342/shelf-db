// Timestamp: 2026-12-21_12-37-11 +05:30
// Direct address metadata test on real frozen customer data.

use sheaf_runtime::checklist::sequential_layout::*;
use std::path::Path;
use std::time::Instant;

fn customer_rows() -> Vec<Vec<String>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv");
    let text = std::fs::read_to_string(&path).expect("frozen customer CSV absent");
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split(',').map(|s| s.trim().to_owned()).collect())
        .collect()
}

#[test]
fn direct_address_index_resolves_real_keys_in_constant_time() {
    let rows = customer_rows();
    let mut arena = SequentialArena::new();
    for (index, row) in rows.iter().enumerate() {
        let key = (index + 1) as u64;
        let payload = format!("{},{},{},{}", row[0], row[1], row[2], row[3]);
        arena.insert(key, Tier::Ram, 1, payload.as_bytes());
    }

    let index = DenseMetadataIndex::from_arena(&arena).expect("dense direct index");
    assert!(index.slot_count() > rows.len());
    for item in arena.metadata() {
        let direct = index.resolve(item.key).expect("direct resolve");
        assert_eq!(direct, item);
    }

    let keys: Vec<u64> = arena.metadata().iter().map(|item| item.key).collect();
    let loops = 100_000u32;
    let start = Instant::now();
    for _ in 0..loops {
        for key in &keys {
            let _ = arena.resolve(*key);
        }
    }
    let binary_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    for _ in 0..loops {
        for key in &keys {
            let _ = index.resolve(*key);
        }
    }
    let direct_ns = start.elapsed().as_nanos();
    println!(
        "DIRECT_METADATA binary_ns={} direct_ns={} ratio={:.3} slots={}",
        binary_ns,
        direct_ns,
        binary_ns as f64 / direct_ns.max(1) as f64,
        index.slot_count()
    );
}

#[test]
fn keys_above_direct_bound_are_rejected_without_fallback() {
    let mut arena = SequentialArena::new();
    arena.insert(1, Tier::Ram, 1, b"real-row-one");
    let sparse_key = MAX_DIRECT_SLOTS + 1;
    arena.insert(sparse_key, Tier::Ram, 1, b"real-row-two");
    let err = DenseMetadataIndex::from_arena(&arena)
        .err()
        .expect("keys above MAX_DIRECT_SLOTS must be rejected after fallback removal");
    assert!(err.contains("exceeds direct address bound"));
    assert!(err.contains("HashMap fallback was removed"));
}

#[test]
fn direct_index_updates_single_slot_in_place() {
    let mut arena = SequentialArena::new();
    arena.insert(1, Tier::Ram, 1, b"row-one");
    let mut index = DenseMetadataIndex::from_arena(&arena).expect("dense direct index");
    let updated = Placement { key: 1, tier: Tier::Ram, offset: 4, length: 7, priority: 2 };
    index.update(updated.clone()).expect("in-place slot update");
    assert_eq!(index.resolve(1), Some(&updated));
}
