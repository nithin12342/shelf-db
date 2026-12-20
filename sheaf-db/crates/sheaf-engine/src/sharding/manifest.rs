// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/manifest.rs - production shard manifest persistence (F06, F10).
//
// The manifest is built from a real cover, written through the checksummed
// storage file, reloaded, and checked against the original manifest. The VCS
// checksum covers the generation while the storage file checksum omits the
// generation. Both checksums are verified explicitly and reconciled here.

use super::ghost_persist::{verify_manifest_ghosts, write_manifest_ghosts};
use sheaf_storage::bcsf::shard_manifest_file::{
    ManifestCell as FileCell, ManifestGhost as FileGhost, ManifestShard as FileShard,
    ShardManifestFile,
};
use sheaf_vcs::sharding::cover::Cover;
use sheaf_vcs::sharding::{ManifestCell, ManifestGhost, ManifestShard, ShardManifest};
use std::path::Path;

fn to_file_cell(cell: &ManifestCell) -> FileCell {
    FileCell { id: cell.id, dim: cell.dim, value: cell.value }
}

fn from_file_cell(cell: &FileCell) -> ManifestCell {
    ManifestCell { id: cell.id, dim: cell.dim, value: cell.value }
}

fn to_file_ghost(ghost: &ManifestGhost) -> Result<FileGhost, String> {
    let owner = u64::try_from(ghost.owner)
        .map_err(|_| format!("ghost owner {} does not fit in u64", ghost.owner))?;
    Ok(FileGhost {
        cell: to_file_cell(&ghost.cell),
        owner,
        source: to_file_cell(&ghost.source),
        target: to_file_cell(&ghost.target),
    })
}

fn from_file_ghost(ghost: &FileGhost) -> Result<ManifestGhost, String> {
    let owner = usize::try_from(ghost.owner)
        .map_err(|_| format!("ghost owner {} does not fit in usize", ghost.owner))?;
    Ok(ManifestGhost {
        cell: from_file_cell(&ghost.cell),
        owner,
        source: from_file_cell(&ghost.source),
        target: from_file_cell(&ghost.target),
    })
}

/// Convert the VCS manifest into the storage file image.
pub fn to_file_manifest(manifest: &ShardManifest) -> Result<ShardManifestFile, String> {
    let mut shards = Vec::with_capacity(manifest.shards.len());
    for shard in &manifest.shards {
        let id = u64::try_from(shard.id)
            .map_err(|_| format!("shard id {} does not fit in u64", shard.id))?;
        let ghosts = shard
            .ghosts
            .iter()
            .map(to_file_ghost)
            .collect::<Result<Vec<_>, _>>()?;
        shards.push(FileShard {
            id,
            cells: shard.cells.iter().map(to_file_cell).collect(),
            ghosts,
        });
    }
    Ok(ShardManifestFile { generation: manifest.generation, shards })
}

/// Convert a reloaded storage file image back into the VCS manifest and
/// recompute the VCS checksum from its body.
pub fn from_file_manifest(file: &ShardManifestFile) -> Result<ShardManifest, String> {
    let mut shards = Vec::with_capacity(file.shards.len());
    for shard in &file.shards {
        let id = usize::try_from(shard.id)
            .map_err(|_| format!("shard id {} does not fit in usize", shard.id))?;
        let ghosts = shard
            .ghosts
            .iter()
            .map(from_file_ghost)
            .collect::<Result<Vec<_>, _>>()?;
        shards.push(ManifestShard {
            id,
            cells: shard.cells.iter().map(from_file_cell).collect(),
            ghosts,
        });
    }
    let body = ShardManifest { generation: file.generation, shards, checksum: 0 };
    Ok(body.with_generation(file.generation))
}

/// Build the manifest from a cover, persist it with its ghost sidecar, reload
/// it, and verify both the storage checksum and the VCS checksum.
pub fn persist_and_reload(cover: &Cover, path: &Path) -> Result<ShardManifest, String> {
    let built = ShardManifest::from_cover(cover);
    if !built.verify_checksum() {
        return Err("built VCS manifest checksum does not match its body".into());
    }
    if built.ghost_count() != cover.ghost_count() {
        return Err(format!(
            "built manifest ghost count {} does not match cover ghost count {}",
            built.ghost_count(),
            cover.ghost_count()
        ));
    }
    let file = to_file_manifest(&built)?;
    let expected_file_checksum = file.checksum();
    file.write_atomic(path)?;

    // ShardManifestFile::read validates the stored storage CRC on decode.
    let reloaded_file = ShardManifestFile::read(path)?;
    if reloaded_file.checksum() != expected_file_checksum {
        return Err(format!(
            "reloaded storage manifest checksum {:#x} does not match written checksum {:#x}",
            reloaded_file.checksum(),
            expected_file_checksum
        ));
    }
    if reloaded_file.generation != built.generation {
        return Err(format!(
            "reloaded manifest generation {} does not match {}",
            reloaded_file.generation, built.generation
        ));
    }

    let reloaded = from_file_manifest(&reloaded_file)?;
    if !reloaded.verify_checksum() {
        return Err("reloaded VCS manifest checksum does not match its body".into());
    }
    if reloaded != built {
        return Err("reloaded manifest differs from the manifest built from the cover".into());
    }
    if reloaded.ghost_count() != cover.ghost_count()
        || reloaded.owner_count() != cover.owner_count()
    {
        return Err("reloaded manifest owner or ghost count differs from the cover".into());
    }

    let written_ghosts = write_manifest_ghosts(path, &reloaded)?;
    if written_ghosts != reloaded.ghost_count() {
        return Err(format!(
            "ghost sidecar holds {written_ghosts} ghosts but the manifest holds {}",
            reloaded.ghost_count()
        ));
    }
    let verified_ghosts = verify_manifest_ghosts(path, &reloaded)?;
    if verified_ghosts != cover.ghost_count() {
        return Err(format!(
            "verified ghost count {verified_ghosts} does not match cover ghost count {}",
            cover.ghost_count()
        ));
    }
    Ok(reloaded)
}

/// Read a persisted manifest, validate its storage CRC and VCS checksum, and
/// verify its ghost sidecar.
pub fn read_manifest(path: &Path) -> Result<ShardManifest, String> {
    // ShardManifestFile::read decodes the stored CRC and compares it with the
    // recomputed body CRC, so a corrupt storage image is rejected here.
    let file = ShardManifestFile::read(path)?;
    let manifest = from_file_manifest(&file)?;
    if !manifest.verify_checksum() {
        return Err("reloaded VCS manifest checksum does not match its body".into());
    }
    verify_manifest_ghosts(path, &manifest)?;
    Ok(manifest)
}
