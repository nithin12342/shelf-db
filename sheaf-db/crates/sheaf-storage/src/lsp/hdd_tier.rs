// Timestamp: 2026-12-20_20-31-53 +05:30
// lsp/hdd_tier.rs - HDD tier adapter with a real capability gate (F19).

use super::nvme_tier::{read_block, write_block};
use sheaf_runtime::hardware::capability::{probe_host, Capability};
use std::path::{Path, PathBuf};

/// Why an HDD tier operation failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TierError {
    Unsupported(String),
    Io(String),
}

/// Rotational storage adapter. It reports the host probe result and never
/// pretends that a solid-state volume is an HDD.
pub struct HddTier {
    root: PathBuf,
}

impl HddTier {
    /// Open the HDD tier. Without a probed rotational volume the result is
    /// Unsupported with the named host cause.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, TierError> {
        match probe_host().hdd {
            Capability::Available { .. } => Ok(Self { root: root.into() }),
            Capability::Unsupported { reason } => Err(TierError::Unsupported(reason)),
        }
    }

    pub fn capability() -> Capability {
        probe_host().hdd
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn write_block(&self, relative: &str, block: &[u8]) -> Result<(), TierError> {
        write_block(&self.root.join(relative), block).map_err(TierError::Io)
    }

    pub fn read_block(&self, relative: &str) -> Result<Vec<u8>, TierError> {
        read_block(&self.root.join(relative)).map_err(TierError::Io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_hdd_returns_the_named_capability() {
        let capability = HddTier::capability();
        match HddTier::open(std::env::temp_dir()) {
            Ok(_) => assert!(capability.is_available()),
            Err(TierError::Unsupported(reason)) => {
                assert!(!capability.is_available());
                assert!(!reason.is_empty());
            }
            Err(other) => panic!("unexpected HDD tier error: {other:?}"),
        }
    }
}
