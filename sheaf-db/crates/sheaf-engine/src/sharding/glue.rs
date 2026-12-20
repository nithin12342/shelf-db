// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/glue.rs - boundary gluing in the query path (F09).
//
// The VCS glue model compares each ghost copy with its owner cell. This module
// rebuilds shard state from a persisted manifest, reports conflict cells, and
// keeps the conflict list so the fan-out path can surface disagreements.

use sheaf_vcs::sharding::cover::{Cell, Shard};
use sheaf_vcs::sharding::ghost::GhostCell;
use sheaf_vcs::sharding::{glue, ManifestCell, ShardManifest};
use std::collections::BTreeMap;

/// One boundary disagreement reported by the VCS gluers.
#[derive(Clone, Debug, PartialEq)]
pub struct ShardingConflict {
    pub cell_id: u64,
    pub shard: usize,
    pub owner: usize,
    pub owner_value: f32,
    pub ghost_value: f32,
}

fn to_cell(cell: &ManifestCell) -> Cell {
    Cell { id: cell.id, dim: cell.dim, value: cell.value }
}

/// Rebuild VCS shard state from a manifest for gluing checks.
pub fn shards_from_manifest(manifest: &ShardManifest) -> Vec<Shard> {
    manifest
        .shards
        .iter()
        .map(|shard| {
            let cells: BTreeMap<u64, Cell> = shard
                .cells
                .iter()
                .map(|cell| (cell.id, to_cell(cell)))
                .collect();
            let ghosts: BTreeMap<u64, GhostCell> = shard
                .ghosts
                .iter()
                .map(|ghost| {
                    (
                        ghost.cell.id,
                        GhostCell::new(
                            to_cell(&ghost.cell),
                            ghost.owner,
                            to_cell(&ghost.source),
                            to_cell(&ghost.target),
                        ),
                    )
                })
                .collect();
            Shard { id: shard.id, cells, ghosts }
        })
        .collect()
}

/// Run the VCS gluing check over explicit shard state.
pub fn glue_shards(shards: &[Shard]) -> Vec<ShardingConflict> {
    glue(shards)
        .into_iter()
        .map(|conflict| ShardingConflict {
            cell_id: conflict.cell_id,
            shard: conflict.shard,
            owner: conflict.owner,
            owner_value: conflict.owner_value,
            ghost_value: conflict.ghost_value,
        })
        .collect()
}

/// Run the VCS gluing check over manifest shard state.
pub fn glue_manifest(manifest: &ShardManifest) -> Vec<ShardingConflict> {
    glue_shards(&shards_from_manifest(manifest))
}

/// Sorted conflict cell identifiers for a conflict list.
pub fn conflict_cells(conflicts: &[ShardingConflict]) -> Vec<u64> {
    let mut cells: Vec<u64> = conflicts.iter().map(|conflict| conflict.cell_id).collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}
