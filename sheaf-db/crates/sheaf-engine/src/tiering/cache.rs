// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// tiering/cache.rs - DRAM cache accounting with NVMe spill (F17, F18).

use sheaf_runtime::hardware::dram_cache::DramCache;
use std::path::PathBuf;

/// A DRAM cache that spills chosen cells to the NVMe tier.
pub struct TierCache {
    cache: DramCache,
    spill_dir: PathBuf,
}

impl TierCache {
    pub fn new(capacity_bytes: usize, reserve_bytes: usize, spill_dir: impl Into<PathBuf>) -> Self {
        Self { cache: DramCache::new(capacity_bytes, reserve_bytes), spill_dir: spill_dir.into() }
    }

    pub fn cache(&self) -> &DramCache {
        &self.cache
    }

    pub fn cache_mut(&mut self) -> &mut DramCache {
        &mut self.cache
    }

    /// Reserve bytes for one cell.
    pub fn reserve(&mut self, cell: u64, bytes: usize) -> Result<(), String> {
        self.cache.reserve(cell, bytes).map_err(|error| error.to_string())
    }

    /// Spill a resident cell to NVMe, then evict it from DRAM.
    pub fn spill(&mut self, cell: u64, block: &[u8]) -> Result<PathBuf, String> {
        std::fs::create_dir_all(&self.spill_dir).map_err(|e| e.to_string())?;
        let path = self.spill_path(cell);
        sheaf_storage::lsp::nvme_tier::write_block(&path, block)?;
        self.cache.evict(cell).map_err(|error| error.to_string())?;
        Ok(path)
    }

    /// Reload a spilled cell from NVMe into DRAM.
    pub fn reload(&mut self, cell: u64) -> Result<Vec<u8>, String> {
        let path = self.spill_path(cell);
        let block = sheaf_storage::lsp::nvme_tier::read_block(&path)?;
        self.cache.reserve(cell, block.len()).map_err(|error| error.to_string())?;
        Ok(block)
    }

    pub fn spill_path(&self, cell: u64) -> PathBuf {
        self.spill_dir.join(format!("cell_{cell}.nvme"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spilled_cell_reloads_from_nvme() {
        let dir = std::env::temp_dir().join("sheaf_tier_cache_test");
        let _ = std::fs::create_dir_all(&dir);
        let mut cache = TierCache::new(64, 0, &dir);
        cache.reserve(1, 16).expect("reserve");
        let block = vec![7u8; 16];
        let path = cache.spill(1, &block).expect("spill");
        assert_eq!(cache.cache().resident_bytes(), 0);
        let loaded = cache.reload(1).expect("reload");
        assert_eq!(loaded, block);
        assert_eq!(cache.cache().resident_bytes(), 16);
        let _ = std::fs::remove_file(path);
    }
}
