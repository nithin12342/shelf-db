// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_tile_budget.rs - DC-03 HT-03.
// Builds a real BCSF segment, plans tiles from the probed topology, and
// checks that the plan covers the exact file length within L3 capacity.

use sheaf_runtime::hardware::capability::probe_host;
use sheaf_runtime::hardware::tile_budget::{plan_tiles, SegmentShape};
use sheaf_runtime::hardware::topology::TierTopology;
use sheaf_storage::bcsf::builder::BcsfBuilder;
use sheaf_storage::bcsf::segment::write_segment;

#[test]
fn dc03_plan_tiles_covers_real_segment_within_probed_capacity() {
    let mut builder = BcsfBuilder::new();
    let discrete = [0u8; 16];
    builder.push_slice(0, &[], &discrete, &[1.0, 0.0], &[]);
    for _ in 0..31 {
        builder.push_slice(1, &[0], &discrete, &[1.0, 0.0], &[]);
    }
    let reader = builder.finish();
    let path = std::env::temp_dir().join(format!(
        "sheaf_dc03_segment_{}.bcsf",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    write_segment(&reader, &path, 1, 2).expect("write real BCSF segment");
    let total_bytes = std::fs::metadata(&path).expect("segment metadata").len();
    let _ = std::fs::remove_file(&path);

    let topology = TierTopology::from_host(&probe_host());
    let capacity = topology.domain_budget_bytes();
    let shape = SegmentShape::new(total_bytes, 2);
    let plan = plan_tiles(&topology, &shape).expect("tile plan");
    assert_eq!(plan.covered_bytes, total_bytes);
    assert!(plan.tile_bytes <= capacity);
    assert!(total_bytes > 0);
}
