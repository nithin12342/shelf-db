// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/dram_cache.rs - resident-byte accounting with explicit headroom (F17).

use std::collections::BTreeMap;
use std::fmt;

/// Why a cache reservation failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CacheError {
    /// The reservation exceeds the usable capacity.
    CapacityExceeded { requested: usize, available: usize },
    /// The entry is pinned and cannot be evicted.
    Pinned(u64),
    /// The entry is unknown.
    UnknownEntry(u64),
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { requested, available } => {
                write!(f, "requested {requested} bytes with {available} bytes available")
            }
            Self::Pinned(id) => write!(f, "cache entry {id} is pinned"),
            Self::UnknownEntry(id) => write!(f, "cache entry {id} is unknown"),
        }
    }
}

impl std::error::Error for CacheError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheEntry {
    pub bytes: usize,
    pub pins: u32,
    pub last_used: u64,
}

/// Tracks resident bytes per cell and enforces a headroom reserve.
#[derive(Clone, Debug)]
pub struct DramCache {
    capacity_bytes: usize,
    reserve_bytes: usize,
    clock: u64,
    entries: BTreeMap<u64, CacheEntry>,
}

impl DramCache {
    pub fn new(capacity_bytes: usize, reserve_bytes: usize) -> Self {
        Self { capacity_bytes, reserve_bytes, clock: 0, entries: BTreeMap::new() }
    }

    pub fn capacity_bytes(&self) -> usize {
        self.capacity_bytes
    }

    pub fn usable_bytes(&self) -> usize {
        self.capacity_bytes.saturating_sub(self.reserve_bytes)
    }

    pub fn resident_bytes(&self) -> usize {
        self.entries.values().map(|entry| entry.bytes).sum()
    }

    pub fn resident_cells(&self) -> usize {
        self.entries.len()
    }

    pub fn touch(&mut self, cell: u64) -> Result<(), CacheError> {
        self.clock = self.clock.wrapping_add(1);
        let entry = self.entries.get_mut(&cell).ok_or(CacheError::UnknownEntry(cell))?;
        entry.last_used = self.clock;
        Ok(())
    }

    pub fn pin(&mut self, cell: u64) -> Result<(), CacheError> {
        let entry = self.entries.get_mut(&cell).ok_or(CacheError::UnknownEntry(cell))?;
        entry.pins = entry.pins.saturating_add(1);
        Ok(())
    }

    pub fn unpin(&mut self, cell: u64) -> Result<(), CacheError> {
        let entry = self.entries.get_mut(&cell).ok_or(CacheError::UnknownEntry(cell))?;
        entry.pins = entry.pins.saturating_sub(1);
        Ok(())
    }

    /// Reserve bytes for a new cell. A duplicate cell is rejected.
    pub fn reserve(&mut self, cell: u64, bytes: usize) -> Result<(), CacheError> {
        let available = self.usable_bytes().saturating_sub(self.resident_bytes());
        if bytes > available {
            return Err(CacheError::CapacityExceeded { requested: bytes, available });
        }
        if self.entries.contains_key(&cell) {
            return Err(CacheError::CapacityExceeded { requested: bytes, available: 0 });
        }
        self.clock = self.clock.wrapping_add(1);
        self.entries.insert(cell, CacheEntry { bytes, pins: 0, last_used: self.clock });
        Ok(())
    }

    pub fn release(&mut self, cell: u64) -> Result<usize, CacheError> {
        let entry = self.entries.get(&cell).ok_or(CacheError::UnknownEntry(cell))?;
        if entry.pins > 0 {
            return Err(CacheError::Pinned(cell));
        }
        Ok(self.entries.remove(&cell).map(|entry| entry.bytes).unwrap_or(0))
    }

    /// Remove a victim chosen by the eviction policy.
    pub fn evict(&mut self, cell: u64) -> Result<usize, CacheError> {
        self.release(cell)
    }

    pub fn entries(&self) -> impl Iterator<Item = (u64, &CacheEntry)> {
        self.entries.iter().map(|(id, entry)| (*id, entry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_enforces_the_headroom_and_release_frees_bytes() {
        let mut cache = DramCache::new(1000, 200);
        cache.reserve(1, 600).expect("fits");
        assert_eq!(cache.resident_bytes(), 600);
        let error = cache.reserve(2, 300).expect_err("exceeds usable bytes");
        assert_eq!(error, CacheError::CapacityExceeded { requested: 300, available: 200 });
        assert_eq!(cache.release(1).expect("release"), 600);
        assert_eq!(cache.resident_bytes(), 0);
    }

    #[test]
    fn a_pinned_entry_cannot_be_released() {
        let mut cache = DramCache::new(1000, 0);
        cache.reserve(7, 10).expect("fits");
        cache.pin(7).expect("pin");
        assert_eq!(cache.release(7), Err(CacheError::Pinned(7)));
        cache.unpin(7).expect("unpin");
        assert_eq!(cache.release(7).expect("release"), 10);
    }
}
