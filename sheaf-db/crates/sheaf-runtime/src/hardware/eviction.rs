// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/eviction.rs - deterministic eviction victims with pin counts (F18).

use super::dram_cache::CacheEntry;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvictionError {
    /// Pinned entries prevent reaching the requested byte count.
    InsufficientEvictable { needed: usize, evictable: usize },
    /// No victim exists for a positive request.
    NoVictims,
}

impl fmt::Display for EvictionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientEvictable { needed, evictable } => {
                write!(f, "need {needed} bytes but only {evictable} bytes are evictable")
            }
            Self::NoVictims => f.write_str("no eviction victims are available"),
        }
    }
}

impl std::error::Error for EvictionError {}

/// Largest-required-set least-recently-used victim selection.
pub fn choose_victims(
    entries: &[(u64, &CacheEntry)],
    needed_bytes: usize,
) -> Result<Vec<u64>, EvictionError> {
    if needed_bytes == 0 {
        return Ok(Vec::new());
    }
    let mut candidates: Vec<(u64, &CacheEntry)> = entries
        .iter()
        .filter(|(_, entry)| entry.pins == 0)
        .map(|(id, entry)| (*id, *entry))
        .collect();
    let evictable: usize = candidates.iter().map(|(_, entry)| entry.bytes).sum();
    if evictable < needed_bytes {
        return Err(EvictionError::InsufficientEvictable { needed: needed_bytes, evictable });
    }
    candidates.sort_by_key(|(id, entry)| (entry.last_used, *id));
    let mut chosen = Vec::new();
    let mut bytes = 0usize;
    for (id, entry) in candidates {
        if bytes >= needed_bytes {
            break;
        }
        chosen.push(id);
        bytes = bytes.saturating_add(entry.bytes);
    }
    if chosen.is_empty() {
        return Err(EvictionError::NoVictims);
    }
    Ok(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn least_recent_unpinned_entries_are_chosen_first() {
        let entries = [
            (1, CacheEntry { bytes: 100, pins: 0, last_used: 5 }),
            (2, CacheEntry { bytes: 100, pins: 0, last_used: 1 }),
            (3, CacheEntry { bytes: 100, pins: 1, last_used: 0 }),
        ];
        let refs: Vec<(u64, &CacheEntry)> = entries.iter().map(|(id, entry)| (*id, entry)).collect();
        let victims = choose_victims(&refs, 150).expect("victims");
        assert_eq!(victims, vec![2, 1]);
        let pinned = choose_victims(&refs, 250).expect_err("pinned bytes are not evictable");
        assert_eq!(pinned, EvictionError::InsufficientEvictable { needed: 250, evictable: 200 });
    }
}
