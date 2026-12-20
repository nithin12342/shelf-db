// Timestamp: 2026-12-20_20-31-53 +05:30
// bcsf/ghost_sidecar.rs - persisted boundary ghost copies (F10).

use super::shard_manifest_file::{ManifestCell, ManifestGhost};
use crate::lsp::ring_wal::crc_hw;
use std::path::Path;

pub const GHOST_SIDECAR_MAGIC: u64 = 0x5348_4541_4647484F; // "SHEAFGHO"
pub const GHOST_SIDECAR_FMT_VER: u32 = 1;
const HEADER_LEN: usize = 8 + 4 + 8 + 8 + 4;

fn put_cell(out: &mut Vec<u8>, cell: &ManifestCell) {
    out.extend_from_slice(&cell.id.to_le_bytes());
    out.push(cell.dim);
    out.extend_from_slice(&cell.value.to_bits().to_le_bytes());
}

fn get_cell(bytes: &[u8], at: &mut usize) -> Result<ManifestCell, String> {
    if *at + 13 > bytes.len() {
        return Err("ghost sidecar: cell truncated".into());
    }
    let id = u64::from_le_bytes(bytes[*at..*at + 8].try_into().unwrap());
    let dim = bytes[*at + 8];
    let value = f32::from_bits(u32::from_le_bytes(bytes[*at + 9..*at + 13].try_into().unwrap()));
    *at += 13;
    Ok(ManifestCell { id, dim, value })
}

fn body(generation: u64, ghosts: &[ManifestGhost]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&generation.to_le_bytes());
    out.extend_from_slice(&(ghosts.len() as u64).to_le_bytes());
    for ghost in ghosts {
        put_cell(&mut out, &ghost.cell);
        out.extend_from_slice(&ghost.owner.to_le_bytes());
        put_cell(&mut out, &ghost.source);
        put_cell(&mut out, &ghost.target);
    }
    out
}

/// Write ghost copies beside a manifest with a generation and checksum.
pub fn write_ghost_sidecar(path: &Path, generation: u64, ghosts: &[ManifestGhost]) -> Result<(), String> {
    let payload = body(generation, ghosts);
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&GHOST_SIDECAR_MAGIC.to_le_bytes());
    out.extend_from_slice(&GHOST_SIDECAR_FMT_VER.to_le_bytes());
    out.extend_from_slice(&generation.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(&crc_hw(&payload).to_le_bytes());
    out.extend_from_slice(&payload);
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, &out).map_err(|e| format!("{temp:?}: {e}"))?;
    std::fs::rename(&temp, path).map_err(|e| format!("{path:?}: {e}"))
}

/// Read ghost copies and return the generation and records.
pub fn read_ghost_sidecar(path: &Path) -> Result<(u64, Vec<ManifestGhost>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path:?}: {e}"))?;
    if bytes.len() < HEADER_LEN {
        return Err("ghost sidecar: truncated header".into());
    }
    if u64::from_le_bytes(bytes[..8].try_into().unwrap()) != GHOST_SIDECAR_MAGIC {
        return Err("ghost sidecar: bad magic".into());
    }
    let version = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    if version != GHOST_SIDECAR_FMT_VER {
        return Err(format!("ghost sidecar: unsupported version {version}"));
    }
    let generation = u64::from_le_bytes(bytes[12..20].try_into().unwrap());
    let len = u64::from_le_bytes(bytes[20..28].try_into().unwrap()) as usize;
    let crc = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    let end = HEADER_LEN.checked_add(len).ok_or("ghost sidecar: length overflow")?;
    if end != bytes.len() {
        return Err("ghost sidecar: body length mismatch".into());
    }
    let payload = &bytes[HEADER_LEN..end];
    if crc_hw(payload) != crc {
        return Err("ghost sidecar: checksum mismatch".into());
    }
    let mut at = 0usize;
    if at + 16 > payload.len() {
        return Err("ghost sidecar: truncated body".into());
    }
    let recorded_generation = u64::from_le_bytes(payload[at..at + 8].try_into().unwrap());
    at += 8;
    if recorded_generation != generation {
        return Err("ghost sidecar: generation mismatch".into());
    }
    let count = u64::from_le_bytes(payload[at..at + 8].try_into().unwrap()) as usize;
    at += 8;
    let mut ghosts = Vec::with_capacity(count);
    for _ in 0..count {
        let cell = get_cell(payload, &mut at)?;
        if at + 8 > payload.len() {
            return Err("ghost sidecar: owner truncated".into());
        }
        let owner = u64::from_le_bytes(payload[at..at + 8].try_into().unwrap());
        at += 8;
        let source = get_cell(payload, &mut at)?;
        let target = get_cell(payload, &mut at)?;
        ghosts.push(ManifestGhost { cell, owner, source, target });
    }
    if at != payload.len() {
        return Err("ghost sidecar: trailing bytes".into());
    }
    Ok((generation, ghosts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghosts_round_trip_with_generation_and_checksum() {
        let cell = ManifestCell { id: 9, dim: 1, value: 1.5 };
        let a = ManifestCell { id: 1, dim: 0, value: 0.0 };
        let b = ManifestCell { id: 2, dim: 0, value: 1.0 };
        let ghosts = vec![ManifestGhost { cell, owner: 2, source: a, target: b }];
        let dir = std::env::temp_dir().join("sheaf_ghost_sidecar_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("ghosts.bin");
        write_ghost_sidecar(&path, 7, &ghosts).expect("write");
        let (generation, loaded) = read_ghost_sidecar(&path).expect("read");
        assert_eq!(generation, 7);
        assert_eq!(loaded, ghosts);
        let _ = std::fs::remove_file(&path);
    }
}
