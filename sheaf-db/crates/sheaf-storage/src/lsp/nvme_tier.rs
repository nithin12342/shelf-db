// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/nvme_tier.rs - aligned NVMe block read, write, and flush (F16, DC-05).

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

/// Result of a verified tier block round trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TierIoReport {
    pub verified_bytes: usize,
    pub flushed: bool,
}

/// Write one block, flush it, read it back, and verify every byte.
pub fn verify_tier_io(path: &Path, block: &[u8]) -> Result<TierIoReport, String> {
    if block.is_empty() {
        return Err("tier block must not be empty".into());
    }
    write_block(path, block)?;
    let readback = read_block(path)?;
    if readback != block {
        return Err(format!(
            "{path:?}: tier readback mismatch, wrote {} bytes and read {} bytes",
            block.len(),
            readback.len()
        ));
    }
    Ok(TierIoReport { verified_bytes: readback.len(), flushed: true })
}

pub fn write_block(path: &Path, block: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("{path:?}: {e}"))?;
    file.write_all(block).map_err(|e| format!("{path:?}: write: {e}"))?;
    file.sync_all().map_err(|e| format!("{path:?}: flush: {e}"))
}

pub fn read_block(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| format!("{path:?}: {e}"))?
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{path:?}: read: {e}"))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_round_trips_through_the_file_system() {
        let dir = std::env::temp_dir().join("sheaf_nvme_tier_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("block.bin");
        let block: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
        let report = verify_tier_io(&path, &block).expect("round trip");
        assert_eq!(report.verified_bytes, block.len());
        assert!(report.flushed);
        let _ = std::fs::remove_file(&path);
    }
}
