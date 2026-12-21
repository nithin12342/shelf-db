// Timestamp: 2026-12-21_11-36-52 +05:30
// Sequential memory layout and metadata resolution on frozen customer data.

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
fn sequential_layout_resolves_and_promotes_real_rows() {
    let rows = customer_rows();
    assert_eq!(rows.len(), 100);

    let mut arena = SequentialArena::new();
    let mut expected: Vec<(u64, String)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let key = (index + 1) as u64;
        let payload = format!("{},{},{},{}", row[0], row[1], row[2], row[3]);
        arena.insert(key, Tier::Nvme, 1, payload.as_bytes());
        expected.push((key, payload));
    }

    let keys: Vec<u64> = arena.metadata().iter().map(|p| p.key).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted);

    for (key, payload) in &expected {
        let placement = arena.resolve(*key).expect("key resolves");
        assert_eq!(placement.key, *key);
        let bytes = arena.read(*key).expect("payload reads");
        assert_eq!(bytes, payload.as_bytes());
    }

    let sequential_sum = arena.scan_sequential();
    let reverse: Vec<u64> = keys.iter().rev().copied().collect();
    let random_sum = arena.scan_order(&reverse);
    assert_eq!(sequential_sum, random_sum);
    assert_eq!(sequential_sum, arena.payload_bytes() as u64);

    let loops = 2000u32;
    let start = Instant::now();
    for _ in 0..loops {
        let _ = arena.scan_sequential();
    }
    let sequential_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    for _ in 0..loops {
        let _ = arena.scan_order(&reverse);
    }
    let random_ns = start.elapsed().as_nanos();
    let ratio = random_ns as f64 / sequential_ns.max(1) as f64;
    println!(
        "SEQUENTIAL_LAYOUT sequential_ns={} random_ns={} ratio={:.3} bytes={} metadata_bytes={}",
        sequential_ns,
        random_ns,
        ratio,
        arena.payload_bytes(),
        arena.footprint_bytes() - arena.payload_bytes()
    );

    let before = arena.payload_bytes();
    let hot = keys[..10].to_vec();
    for key in &hot {
        arena.promote(*key, Tier::Ram).expect("hot key promotion");
    }
    let after = arena.payload_bytes();
    let hot_bytes: usize = expected
        .iter()
        .filter(|(key, _)| hot.contains(key))
        .map(|(_, payload)| payload.len())
        .sum();
    assert_eq!(after, before + hot_bytes);

    for key in &hot {
        let placement = arena.resolve(*key).expect("promoted key resolves");
        assert_eq!(placement.tier, Tier::Ram);
        assert_eq!(placement.priority, 2);
        let (_, payload) = expected.iter().find(|(k, _)| k == key).expect("expected payload");
        assert_eq!(arena.read(*key).expect("promoted bytes"), payload.as_bytes());
    }

    let reports = arena.report_tiers();
    assert_eq!(reports.len(), 9);
    let sram = reports.iter().find(|r| r.tier == Tier::Sram).expect("sram report");
    assert!(!sram.available);
    assert_eq!(sram.cause.as_deref(), Some(NO_SRAM_INTERFACE));
    let ram = reports.iter().find(|r| r.tier == Tier::Ram).expect("ram report");
    assert!(ram.available);
    let tape = reports.iter().find(|r| r.tier == Tier::MagneticTape).expect("tape report");
    assert!(!tape.available);
    assert_eq!(tape.cause.as_deref(), Some(NO_TAPE_DEVICE));
}
