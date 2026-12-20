// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// tiering/backends.rs - DRAM, NVMe, and HDD tier adapters (F16, F17, F19, DC-05).

use sheaf_runtime::hardware::capability::{probe_host, Capability};
use sheaf_runtime::hardware::dram_cache::DramCache;
use sheaf_storage::lsp::hdd_tier::HddTier;
use std::path::Path;

/// Result of one verified NVMe tier round trip plus tier capabilities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierIoReport {
    pub verified_bytes: usize,
    pub flushed: bool,
    pub hdd: Capability,
    pub dram_nvme: Capability,
    pub dram_resident_bytes: usize,
}

/// Write a block to the NVMe tier, verify the readback, and report the HDD
/// and DRAM tier state from real host probes and real cache accounting.
pub fn verify_tier_io(nvme_path: &Path, block: &[u8]) -> Result<TierIoReport, String> {
    let nvme = sheaf_storage::lsp::nvme_tier::verify_tier_io(nvme_path, block)?;
    let hdd = HddTier::capability();
    let facts = probe_host();
    let capacity = usize::try_from(facts.dram_bytes).unwrap_or(usize::MAX);
    let mut cache = DramCache::new(capacity, 0);
    cache
        .reserve(1, block.len())
        .map_err(|error| format!("DRAM cache reserve failed: {error}"))?;
    let resident = cache.resident_bytes();
    let released = cache
        .release(1)
        .map_err(|error| format!("DRAM cache release failed: {error}"))?;
    if released != block.len() || resident != block.len() {
        return Err("DRAM cache accounting did not match the block length".into());
    }
    Ok(TierIoReport {
        verified_bytes: nvme.verified_bytes,
        flushed: nvme.flushed,
        hdd,
        dram_nvme: facts.nvme,
        dram_resident_bytes: resident,
    })
}

/// Read one block of the NVMe tier.
pub fn read_nvme_block(path: &Path) -> Result<Vec<u8>, String> {
    sheaf_storage::lsp::nvme_tier::read_block(path)
}

/// Open the HDD tier. A host without an HDD returns the explicit named cause.
pub fn open_hdd(root: impl Into<std::path::PathBuf>) -> Result<HddTier, String> {
    HddTier::open(root).map_err(|error| format!("{error:?}"))
}
