// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/calibration.rs - real block verification for the NVMe tier (DC-02).

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

/// Write a block to `path`, flush it, read it back, and return the verified
/// byte count. A mismatch is an explicit error, never a partial count.
pub fn verify_nvme_block(path: &Path, block: &[u8]) -> Result<usize, String> {
    if block.is_empty() {
        return Err("calibration block must not be empty".into());
    }
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .map_err(|e| format!("{path:?}: {e}"))?;
    file.write_all(block).map_err(|e| format!("{path:?}: write: {e}"))?;
    file.sync_all().map_err(|e| format!("{path:?}: flush: {e}"))?;
    drop(file);

    let mut readback = Vec::with_capacity(block.len());
    File::open(path)
        .map_err(|e| format!("{path:?}: {e}"))?
        .read_to_end(&mut readback)
        .map_err(|e| format!("{path:?}: read: {e}"))?;
    if readback != block {
        return Err(format!(
            "{path:?}: readback mismatch, wrote {} bytes and read {} bytes",
            block.len(),
            readback.len()
        ));
    }
    Ok(readback.len())
}
