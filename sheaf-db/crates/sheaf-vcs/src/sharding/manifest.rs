// Timestamp: 2026-12-20_20-51-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/manifest.rs - persisted shard manifest model (F06, F10).
//
// The manifest records owner cells and boundary ghost copies for every shard.
// It carries a generation and a checksum computed from its own body. The
// storage layer writes this model to a checksummed file; the engine reloads
// it and verifies that the checksum still matches.

use super::cover::{Cell, Cover, Shard};
use super::ghost::GhostCell;

/// One owner cell in a persisted manifest.
#[derive(Clone, Debug, PartialEq)]
pub struct ManifestCell {
    pub id: u64,
    pub dim: u8,
    pub value: f32,
}

/// One boundary ghost copy in a persisted manifest.
#[derive(Clone, Debug, PartialEq)]
pub struct ManifestGhost {
    pub cell: ManifestCell,
    pub owner: usize,
    pub source: ManifestCell,
    pub target: ManifestCell,
}

/// One shard in a persisted manifest.
#[derive(Clone, Debug, PartialEq)]
pub struct ManifestShard {
    pub id: usize,
    pub cells: Vec<ManifestCell>,
    pub ghosts: Vec<ManifestGhost>,
}

/// The complete shard manifest with generation and checksum.
#[derive(Clone, Debug, PartialEq)]
pub struct ShardManifest {
    pub generation: u64,
    pub shards: Vec<ManifestShard>,
    pub checksum: u32,
}

fn cell_to_manifest(cell: &Cell) -> ManifestCell {
    ManifestCell { id: cell.id, dim: cell.dim, value: cell.value }
}

fn ghost_to_manifest(ghost: &GhostCell) -> ManifestGhost {
    ManifestGhost {
        cell: cell_to_manifest(&ghost.cell),
        owner: ghost.owner,
        source: cell_to_manifest(&ghost.source),
        target: cell_to_manifest(&ghost.target),
    }
}

fn shard_to_manifest(shard: &Shard) -> ManifestShard {
    ManifestShard {
        id: shard.id,
        cells: shard.cells.values().map(cell_to_manifest).collect(),
        ghosts: shard.ghosts.values().map(ghost_to_manifest).collect(),
    }
}

fn put_cell(out: &mut Vec<u8>, cell: &ManifestCell) {
    out.extend_from_slice(&cell.id.to_le_bytes());
    out.push(cell.dim);
    out.extend_from_slice(&cell.value.to_bits().to_le_bytes());
}

fn body(generation: u64, shards: &[ManifestShard]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&generation.to_le_bytes());
    out.extend_from_slice(&(shards.len() as u64).to_le_bytes());
    for shard in shards {
        out.extend_from_slice(&(shard.id as u64).to_le_bytes());
        out.extend_from_slice(&(shard.cells.len() as u64).to_le_bytes());
        for cell in &shard.cells {
            put_cell(&mut out, cell);
        }
        out.extend_from_slice(&(shard.ghosts.len() as u64).to_le_bytes());
        for ghost in &shard.ghosts {
            put_cell(&mut out, &ghost.cell);
            out.extend_from_slice(&(ghost.owner as u64).to_le_bytes());
            put_cell(&mut out, &ghost.source);
            put_cell(&mut out, &ghost.target);
        }
    }
    out
}

/// CRC32C over a byte slice. The same polynomial is used by the storage
/// manifest file, so a checksum check covers the complete body.
fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0x82F6_3B78u32 & mask);
        }
    }
    !crc
}

impl ShardManifest {
    /// Build a manifest from a checked cover. Ghost copies are copied from the
    /// owner and payload of each shard, so the manifest is a complete record.
    pub fn from_cover(cover: &Cover) -> Self {
        let shards: Vec<ManifestShard> = cover.shards.iter().map(shard_to_manifest).collect();
        let generation = 1u64;
        let checksum = crc32c(&body(generation, &shards));
        Self { generation, shards, checksum }
    }

    /// Build a manifest with an explicit generation and a recomputed checksum.
    pub fn with_generation(mut self, generation: u64) -> Self {
        self.generation = generation;
        self.checksum = self.compute_checksum();
        self
    }

    /// Recompute the checksum from the current generation and shards.
    pub fn compute_checksum(&self) -> u32 {
        crc32c(&body(self.generation, &self.shards))
    }

    /// True when the stored checksum equals the checksum of the body.
    pub fn verify_checksum(&self) -> bool {
        self.checksum == self.compute_checksum()
    }

    /// Total ghost copies across all shards.
    pub fn ghost_count(&self) -> usize {
        self.shards.iter().map(|shard| shard.ghosts.len()).sum()
    }

    /// Total owner cells across all shards.
    pub fn owner_count(&self) -> usize {
        self.shards.iter().map(|shard| shard.cells.len()).sum()
    }

    /// The shard that owns one cell identifier, if present.
    pub fn owner_of(&self, cell_id: u64) -> Option<usize> {
        self.shards
            .iter()
            .find(|shard| shard.cells.iter().any(|cell| cell.id == cell_id))
            .map(|shard| shard.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sharding::cover::{build, edge_id};

    fn cover_100() -> Cover {
        let mut cells = Vec::new();
        let mut edges = Vec::new();
        for id in 1..=100u64 {
            cells.push(Cell { id, dim: 0, value: id as f32 });
        }
        for id in 1..100u64 {
            cells.push(Cell { id: edge_id(id, id + 1), dim: 1, value: id as f32 * 0.5 });
            edges.push((id, id + 1));
        }
        build(&cells, &edges, 4).expect("cover")
    }

    #[test]
    fn manifest_matches_cover_ghost_count_and_checksum() {
        let cover = cover_100();
        let manifest = ShardManifest::from_cover(&cover);
        assert_eq!(manifest.ghost_count(), cover.ghost_count());
        assert_eq!(manifest.owner_count(), cover.owner_count());
        assert!(manifest.verify_checksum());
        let changed = manifest.clone().with_generation(7);
        assert_eq!(changed.generation, 7);
        assert!(changed.verify_checksum());
        assert_ne!(changed.checksum, manifest.checksum);
    }
}
