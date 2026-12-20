// Timestamp: 2026-12-20_20-31-53 +05:30
// bcsf/shard_manifest_file.rs - checksummed shard manifest persistence (F06, F07).

use crate::lsp::ring_wal::crc_hw;
use std::path::Path;

pub const SHARD_MANIFEST_MAGIC: u64 = 0x5348_4541_464D_414E; // "SHEAFMAN"
pub const SHARD_MANIFEST_FMT_VER: u32 = 1;
const HEADER_LEN: usize = 8 + 4 + 8 + 8 + 4;

#[derive(Clone, Debug, PartialEq)]
pub struct ManifestCell {
    pub id: u64,
    pub dim: u8,
    pub value: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ManifestGhost {
    pub cell: ManifestCell,
    pub owner: u64,
    pub source: ManifestCell,
    pub target: ManifestCell,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ManifestShard {
    pub id: u64,
    pub cells: Vec<ManifestCell>,
    pub ghosts: Vec<ManifestGhost>,
}

/// The persisted manifest image: generation, shards, and a checksum.
#[derive(Clone, Debug, PartialEq)]
pub struct ShardManifestFile {
    pub generation: u64,
    pub shards: Vec<ManifestShard>,
}

fn put_cell(out: &mut Vec<u8>, cell: &ManifestCell) {
    out.extend_from_slice(&cell.id.to_le_bytes());
    out.push(cell.dim);
    out.extend_from_slice(&cell.value.to_bits().to_le_bytes());
}

fn get_cell(bytes: &[u8], at: &mut usize) -> Result<ManifestCell, String> {
    if *at + 13 > bytes.len() {
        return Err("shard manifest: cell truncated".into());
    }
    let id = u64::from_le_bytes(bytes[*at..*at + 8].try_into().unwrap());
    let dim = bytes[*at + 8];
    let value = f32::from_bits(u32::from_le_bytes(bytes[*at + 9..*at + 13].try_into().unwrap()));
    *at += 13;
    Ok(ManifestCell { id, dim, value })
}

impl ShardManifestFile {
    fn body(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.shards.len() as u64).to_le_bytes());
        for shard in &self.shards {
            out.extend_from_slice(&shard.id.to_le_bytes());
            out.extend_from_slice(&(shard.cells.len() as u64).to_le_bytes());
            for cell in &shard.cells {
                put_cell(&mut out, cell);
            }
            out.extend_from_slice(&(shard.ghosts.len() as u64).to_le_bytes());
            for ghost in &shard.ghosts {
                put_cell(&mut out, &ghost.cell);
                out.extend_from_slice(&ghost.owner.to_le_bytes());
                put_cell(&mut out, &ghost.source);
                put_cell(&mut out, &ghost.target);
            }
        }
        out
    }

    /// CRC32 over the manifest body.
    pub fn checksum(&self) -> u32 {
        crc_hw(&self.body())
    }

    /// Total ghost copies across all shards.
    pub fn ghost_count(&self) -> usize {
        self.shards.iter().map(|shard| shard.ghosts.len()).sum()
    }

    /// Encode the manifest with magic, version, generation, length, and CRC.
    pub fn encode(&self) -> Vec<u8> {
        let body = self.body();
        let mut out = Vec::with_capacity(HEADER_LEN + body.len());
        out.extend_from_slice(&SHARD_MANIFEST_MAGIC.to_le_bytes());
        out.extend_from_slice(&SHARD_MANIFEST_FMT_VER.to_le_bytes());
        out.extend_from_slice(&self.generation.to_le_bytes());
        out.extend_from_slice(&(body.len() as u64).to_le_bytes());
        out.extend_from_slice(&crc_hw(&body).to_le_bytes());
        out.extend_from_slice(&body);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < HEADER_LEN {
            return Err("shard manifest: truncated header".into());
        }
        if u64::from_le_bytes(bytes[..8].try_into().unwrap()) != SHARD_MANIFEST_MAGIC {
            return Err("shard manifest: bad magic".into());
        }
        let version = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
        if version != SHARD_MANIFEST_FMT_VER {
            return Err(format!("shard manifest: unsupported version {version}"));
        }
        let generation = u64::from_le_bytes(bytes[12..20].try_into().unwrap());
        let body_len = u64::from_le_bytes(bytes[20..28].try_into().unwrap()) as usize;
        let crc = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        let end = HEADER_LEN.checked_add(body_len).ok_or("shard manifest: length overflow")?;
        if end != bytes.len() {
            return Err("shard manifest: body length mismatch".into());
        }
        let body = &bytes[HEADER_LEN..end];
        if crc_hw(body) != crc {
            return Err("shard manifest: checksum mismatch".into());
        }
        let mut at = 0usize;
        let read_u64 = |at: &mut usize| -> Result<u64, String> {
            if *at + 8 > body.len() {
                return Err("shard manifest: body truncated".into());
            }
            let value = u64::from_le_bytes(body[*at..*at + 8].try_into().unwrap());
            *at += 8;
            Ok(value)
        };
        let shard_count = read_u64(&mut at)? as usize;
        let mut shards = Vec::with_capacity(shard_count);
        for _ in 0..shard_count {
            let id = read_u64(&mut at)?;
            let cell_count = read_u64(&mut at)? as usize;
            let mut cells = Vec::with_capacity(cell_count);
            for _ in 0..cell_count {
                cells.push(get_cell(body, &mut at)?);
            }
            let ghost_count = read_u64(&mut at)? as usize;
            let mut ghosts = Vec::with_capacity(ghost_count);
            for _ in 0..ghost_count {
                let cell = get_cell(body, &mut at)?;
                let owner = read_u64(&mut at)?;
                let source = get_cell(body, &mut at)?;
                let target = get_cell(body, &mut at)?;
                ghosts.push(ManifestGhost { cell, owner, source, target });
            }
            shards.push(ManifestShard { id, cells, ghosts });
        }
        if at != body.len() {
            return Err("shard manifest: trailing bytes in body".into());
        }
        Ok(Self { generation, shards })
    }

    /// Write the manifest atomically through a temporary file and rename.
    pub fn write_atomic(&self, path: &Path) -> Result<(), String> {
        let bytes = self.encode();
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, &bytes).map_err(|e| format!("{temp:?}: {e}"))?;
        std::fs::rename(&temp, path).map_err(|e| format!("{path:?}: {e}"))
    }

    pub fn read(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{path:?}: {e}"))?;
        Self::decode(&bytes)
    }
}
