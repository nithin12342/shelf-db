// Timestamp: 2026-12-20_21-40-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// direct_gluing_agreement.rs - DC-09 SR-04.
// Builds real boundary cochains from a 4-shard cover, runs local gluing
// agreement, and checks the certificate count and the multi-host gate.

use sheaf_engine::sharding::agreement::check_boundary_agreement;
use sheaf_runtime::consensus::named::AgreementResult;
use sheaf_runtime::consensus::NamedShard;
use sheaf_vcs::sharding::cover::{build, edge_id, Cell};
use std::collections::BTreeSet;

#[test]
fn dc09_local_boundary_agreement_and_multi_host_gate() {
    let previous = std::env::var_os("SHEAF_MULTI_HOST_PEERS");
    std::env::remove_var("SHEAF_MULTI_HOST_PEERS");

    let mut cells = Vec::new();
    let mut edges = Vec::new();
    for id in 1..=100u64 {
        cells.push(Cell { id, dim: 0, value: id as f32 });
    }
    for id in 1..100u64 {
        cells.push(Cell { id: edge_id(id, id + 1), dim: 1, value: id as f32 * 0.5 });
        edges.push((id, id + 1));
    }
    let cover = build(&cells, &edges, 4).expect("4-shard cover");

    let mut ghost_ids: BTreeSet<u64> = BTreeSet::new();
    for shard in &cover.shards {
        for cell_id in shard.ghosts.keys() {
            ghost_ids.insert(*cell_id);
        }
    }
    let boundary_count = ghost_ids.len();
    assert!(boundary_count > 0, "the cover must have boundary ghosts");

    let mut shards = Vec::new();
    for shard in &cover.shards {
        let mut named = NamedShard::local(format!("shard-{}", shard.id));
        for (cell_id, cell) in &shard.cells {
            if cell.dim == 1 && ghost_ids.contains(cell_id) {
                named.set(format!("edge-{cell_id}"), cell.value.to_bits() as i64);
            }
        }
        for (cell_id, ghost) in &shard.ghosts {
            named.set(format!("edge-{cell_id}"), ghost.cell.value.to_bits() as i64);
        }
        shards.push(named);
    }

    let result = check_boundary_agreement(&shards).expect("boundary agreement");
    assert!(matches!(result.local, AgreementResult::Agreed { .. }));
    let certificate = result.certificate.as_ref().expect("agreement certificate");
    assert_eq!(certificate.boundary_count, boundary_count);
    assert!(result.conflicts.is_empty());
    assert_eq!(
        result.multi_host,
        AgreementResult::Unsupported {
            reason: "no multi-host cluster configured".into()
        }
    );

    if let Some(value) = previous {
        std::env::set_var("SHEAF_MULTI_HOST_PEERS", value);
    }
}
