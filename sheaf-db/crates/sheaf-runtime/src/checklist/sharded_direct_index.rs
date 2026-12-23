// Timestamp: 2026-12-23_20-21-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// sharded_direct_index.rs - Partitioned direct-address metadata index.
//
// Matches Lean `ArchitectureDistributedMetadata.lean`:
//   - Deterministic O(1) routing: `shard_id = key / shard_span`,
//     `local_key = key % shard_span` (zero BTreeMap, zero HashMap fallback).
//   - Supports keys above 1,000,000 (including all 6,001,215 TPC-H rows).
//   - Supports single-slot resolve, in-place update, tombstone remove (DELETE),
//     epoch compaction (`reclaim_below` / XTRIM), and ordered `range(lo, hi)`.

use super::sequential_layout::Placement;

/// One epoch-stamped direct slot entry. `None` represents an empty or
/// reclaimed tombstone slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpochPlacement {
    pub epoch: u64,
    pub placement: Placement,
}

/// A single dense shard directory covering local offsets `0 .. shard_span`.
pub struct DirectShard {
    slots: Vec<Option<EpochPlacement>>,
}

impl DirectShard {
    pub fn new(shard_span: usize) -> Self {
        Self { slots: vec![None; shard_span] }
    }

    pub fn resolve(&self, local_key: usize) -> Option<&EpochPlacement> {
        self.slots.get(local_key).and_then(|s| s.as_ref())
    }

    pub fn set(&mut self, local_key: usize, entry: EpochPlacement) -> Result<(), String> {
        let span = self.slots.len();
        let slot = self
            .slots
            .get_mut(local_key)
            .ok_or_else(|| format!("local key {local_key} exceeds shard span {span}"))?;
        *slot = Some(entry);
        Ok(())
    }

    pub fn remove(&mut self, local_key: usize) -> Result<Option<EpochPlacement>, String> {
        let span = self.slots.len();
        let slot = self
            .slots
            .get_mut(local_key)
            .ok_or_else(|| format!("local key {local_key} exceeds shard span {span}"))?;
        Ok(slot.take())
    }

    pub fn reclaim_below(&mut self, min_epoch: u64) -> usize {
        let mut reclaimed = 0usize;
        for slot in &mut self.slots {
            if let Some(ep) = slot {
                if ep.epoch < min_epoch {
                    *slot = None;
                    reclaimed += 1;
                }
            }
        }
        reclaimed
    }
}

/// Sharded direct-address metadata directory with zero HashMap fallback.
pub struct ShardedDirectIndex {
    shard_span: u64,
    shards: Vec<DirectShard>,
}

impl ShardedDirectIndex {
    /// Allocate `num_shards` shards of `shard_span` direct slots each.
    /// Total addressable key space is `[0, num_shards * shard_span)`.
    pub fn new(num_shards: usize, shard_span: u64) -> Result<Self, String> {
        if num_shards == 0 || shard_span == 0 {
            return Err("num_shards and shard_span must both be positive".into());
        }
        let span_usize = usize::try_from(shard_span)
            .map_err(|_| format!("shard_span {shard_span} does not fit usize"))?;
        let shards = (0..num_shards).map(|_| DirectShard::new(span_usize)).collect();
        Ok(Self { shard_span, shards })
    }

    /// Deterministic O(1) shard routing matching Lean `routeShard` / `localKey`.
    #[inline]
    pub fn route(&self, key: u64) -> Result<(usize, usize), String> {
        let shard_id = (key / self.shard_span) as usize;
        let local_key = (key % self.shard_span) as usize;
        if shard_id >= self.shards.len() {
            return Err(format!(
                "key {key} outside sharded direct capacity {}",
                self.capacity()
            ));
        }
        Ok((shard_id, local_key))
    }

    pub fn capacity(&self) -> u64 {
        self.shards.len() as u64 * self.shard_span
    }

    pub fn resolve(&self, key: u64) -> Result<Option<&EpochPlacement>, String> {
        let (sid, lk) = self.route(key)?;
        Ok(self.shards[sid].resolve(lk))
    }

    pub fn set(&mut self, epoch: u64, placement: Placement) -> Result<(), String> {
        let (sid, lk) = self.route(placement.key)?;
        self.shards[sid].set(lk, EpochPlacement { epoch, placement })
    }

    pub fn remove(&mut self, key: u64) -> Result<Option<EpochPlacement>, String> {
        let (sid, lk) = self.route(key)?;
        self.shards[sid].remove(lk)
    }

    /// Reclaim all entries with `epoch < min_epoch` (XTRIM / compaction).
    pub fn reclaim_below(&mut self, min_epoch: u64) -> usize {
        self.shards.iter_mut().map(|s| s.reclaim_below(min_epoch)).sum()
    }

    /// Return all live entries with keys in inclusive range `[lo, hi]`.
    pub fn range(&self, lo: u64, hi: u64) -> Result<Vec<&EpochPlacement>, String> {
        if lo > hi {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for key in lo..=hi {
            if let Some(ep) = self.resolve(key)? {
                out.push(ep);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checklist::sequential_layout::Tier;

    fn sample(key: u64, offset: usize) -> Placement {
        Placement { key, tier: Tier::Ram, offset, length: 64, priority: 1 }
    }

    #[test]
    fn routes_6m_key_space_without_hashmap_fallback() {
        let mut idx = ShardedDirectIndex::new(1000, 6002).expect("sharded index");
        assert!(idx.capacity() >= 6_001_215);
        let far_key = 6_001_214u64;
        let (sid, lk) = idx.route(far_key).expect("route far key");
        assert_eq!(sid as u64 * 6002 + lk as u64, far_key);
        idx.set(5, sample(far_key, 4096)).expect("set far key");
        assert_eq!(idx.resolve(far_key).unwrap().unwrap().placement.offset, 4096);
        // Out of range returns explicit Err.
        assert!(idx.resolve(idx.capacity()).is_err());
    }

    #[test]
    fn delete_reclaim_and_range_work_in_direct_slots() {
        let mut idx = ShardedDirectIndex::new(4, 16).unwrap();
        idx.set(1, sample(2, 10)).unwrap();
        idx.set(2, sample(5, 20)).unwrap();
        idx.set(3, sample(20, 30)).unwrap();
        assert_eq!(idx.range(0, 25).unwrap().len(), 3);
        assert!(idx.remove(5).unwrap().is_some());
        assert!(idx.resolve(5).unwrap().is_none());
        assert_eq!(idx.reclaim_below(2), 1);
        let left = idx.range(0, 25).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].placement.key, 20);
    }
}
