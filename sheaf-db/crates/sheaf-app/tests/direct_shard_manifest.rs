// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_shard_manifest.rs - DC-06 SR-01.
// Persists the manifest of a real 1,000-cell 4-shard cover and checks that
// the reloaded manifest equals the manifest built from the cover.

use sheaf_engine::sharding::manifest::persist_and_reload;
use sheaf_vcs::sharding::cover::{build, edge_id, Cell};
use sheaf_vcs::sharding::ShardManifest;

fn fixture_1000() -> (Vec<Cell>, Vec<(u64, u64)>) {
    let mut cells = Vec::new();
    let mut edges = Vec::new();
    for id in 1..=1000u64 {
        cells.push(Cell { id, dim: 0, value: id as f32 });
    }
    for id in 1..1000u64 {
        cells.push(Cell { id: edge_id(id, id + 1), dim: 1, value: id as f32 * 0.5 });
        edges.push((id, id + 1));
    }
    (cells, edges)
}

#[test]
fn dc06_persist_and_reload_matches_cover_manifest() {
    let (cells, edges) = fixture_1000();
    let cover = build(&cells, &edges, 4).expect("4-shard cover");
    assert_eq!(cover.shards.len(), 4);
    let expected = ShardManifest::from_cover(&cover);
    let path = std::env::temp_dir().join(format!(
        "sheaf_dc06_manifest_{}.shard",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("ghosts"));

    let reloaded = persist_and_reload(&cover, &path).expect("persist and reload manifest");
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("ghosts"));

    assert_eq!(reloaded, expected);
    assert_eq!(reloaded.ghost_count(), cover.ghost_count());
    assert!(reloaded.verify_checksum());
    assert_eq!(reloaded.checksum, expected.checksum);
}
