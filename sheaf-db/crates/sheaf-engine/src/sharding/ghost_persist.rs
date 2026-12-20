// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/ghost_persist.rs - persisted boundary ghost copies (F10).
//
// Ghost copies are saved beside the shard manifest through the storage
// sidecar. Conversions between the VCS and storage models are checked, so a
// value never loses bits or width silently.

use sheaf_storage::bcsf::ghost_sidecar::{read_ghost_sidecar, write_ghost_sidecar};
use sheaf_storage::bcsf::shard_manifest_file::{
    ManifestCell as StorageCell, ManifestGhost as StorageGhost,
};
use sheaf_vcs::sharding::{ManifestCell, ManifestGhost, ShardManifest};
use std::path::{Path, PathBuf};

/// Path of the ghost sidecar that belongs to a manifest file.
pub fn ghost_sidecar_path(manifest_path: &Path) -> PathBuf {
    manifest_path.with_extension("ghosts")
}

fn to_storage_cell(cell: &ManifestCell) -> StorageCell {
    StorageCell { id: cell.id, dim: cell.dim, value: cell.value }
}

fn from_storage_cell(cell: &StorageCell) -> ManifestCell {
    ManifestCell { id: cell.id, dim: cell.dim, value: cell.value }
}

/// Convert one VCS ghost into the storage record.
pub fn to_storage_ghost(ghost: &ManifestGhost) -> Result<StorageGhost, String> {
    let owner = u64::try_from(ghost.owner)
        .map_err(|_| format!("ghost owner {} does not fit in u64", ghost.owner))?;
    Ok(StorageGhost {
        cell: to_storage_cell(&ghost.cell),
        owner,
        source: to_storage_cell(&ghost.source),
        target: to_storage_cell(&ghost.target),
    })
}

/// Convert one storage ghost into the VCS model.
pub fn from_storage_ghost(ghost: &StorageGhost) -> Result<ManifestGhost, String> {
    let owner = usize::try_from(ghost.owner)
        .map_err(|_| format!("ghost owner {} does not fit in usize", ghost.owner))?;
    Ok(ManifestGhost {
        cell: from_storage_cell(&ghost.cell),
        owner,
        source: from_storage_cell(&ghost.source),
        target: from_storage_cell(&ghost.target),
    })
}

/// Flatten every shard ghost in shard order and ghost order.
pub fn flatten_manifest_ghosts(manifest: &ShardManifest) -> Vec<ManifestGhost> {
    manifest
        .shards
        .iter()
        .flat_map(|shard| shard.ghosts.iter().cloned())
        .collect()
}

/// Write a checked ghost list to a sidecar path.
pub fn save_ghosts(
    path: &Path,
    generation: u64,
    ghosts: &[ManifestGhost],
) -> Result<usize, String> {
    let converted = ghosts
        .iter()
        .map(to_storage_ghost)
        .collect::<Result<Vec<_>, _>>()?;
    write_ghost_sidecar(path, generation, &converted)?;
    Ok(converted.len())
}

/// Load a ghost list and its generation from a sidecar path.
pub fn load_ghosts(path: &Path) -> Result<(u64, Vec<ManifestGhost>), String> {
    let (generation, storage) = read_ghost_sidecar(path)?;
    let ghosts = storage
        .iter()
        .map(from_storage_ghost)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((generation, ghosts))
}

/// Write all manifest ghosts beside the manifest with its generation.
pub fn write_manifest_ghosts(
    manifest_path: &Path,
    manifest: &ShardManifest,
) -> Result<usize, String> {
    let ghosts = flatten_manifest_ghosts(manifest);
    save_ghosts(&ghost_sidecar_path(manifest_path), manifest.generation, &ghosts)
}

/// Read the ghost sidecar that belongs to a manifest path.
pub fn read_manifest_ghosts(
    manifest_path: &Path,
) -> Result<(u64, Vec<ManifestGhost>), String> {
    load_ghosts(&ghost_sidecar_path(manifest_path))
}

/// Read the sidecar back and verify generation and exact ghost content.
pub fn verify_manifest_ghosts(
    manifest_path: &Path,
    manifest: &ShardManifest,
) -> Result<usize, String> {
    let (generation, ghosts) = read_manifest_ghosts(manifest_path)?;
    if generation != manifest.generation {
        return Err(format!(
            "ghost sidecar generation {generation} does not match manifest generation {}",
            manifest.generation
        ));
    }
    let expected = flatten_manifest_ghosts(manifest);
    if ghosts != expected {
        return Err("ghost sidecar content does not match the manifest ghosts".into());
    }
    Ok(ghosts.len())
}
