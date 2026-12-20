// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/partition_route.rs - partition-to-core routing (F26).

use crate::affinity::{CoreTopology, PinningPolicy};
use crate::nerve_partition_map::{IndexError, PartitionIndex};

/// Routes a partition to the core that owns its range.
pub struct PartitionRouter {
    index: PartitionIndex,
    pinning: CoreTopology,
}

impl PartitionRouter {
    /// Build a router from ascending `(range_start, core)` pairs.
    pub fn from_routes(routes: &[(u64, usize)], cores: usize) -> Result<Self, IndexError> {
        let mut index = PartitionIndex::new();
        let mut previous: Option<u64> = None;
        for &(start, core) in routes {
            if let Some(prev) = previous {
                if start <= prev {
                    return Err(IndexError::UnsortedRange(start));
                }
            }
            index.insert(start, core)?;
            previous = Some(start);
        }
        Ok(Self { index, pinning: CoreTopology::single_domain(cores) })
    }

    /// Insert one range start. A repeated start is rejected.
    pub fn insert(&mut self, start: u64, core: usize) -> Result<(), IndexError> {
        self.index.insert(start, core)
    }

    /// Route a partition number to a core. A partition inside a stored range
    /// maps to that range's core. A gap falls back to the pinning policy, and
    /// this fact is visible through `exact`.
    pub fn route(&self, partition: u64) -> (usize, bool) {
        match self.index.floor(partition) {
            Some((_start, core)) => (core % self.pinning.cores().max(1), true),
            None => (self.pinning.core_for(partition), false),
        }
    }

    pub fn ranges(&self) -> usize {
        self.index.len()
    }

    pub fn cores(&self) -> usize {
        self.pinning.cores()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partition_routes_to_its_range_core() {
        let router = PartitionRouter::from_routes(&[(0, 0), (4, 2)], 8).expect("router");
        assert_eq!(router.route(0), (0, true));
        assert_eq!(router.route(3), (0, true));
        assert_eq!(router.route(5), (2, true));
        assert_eq!(router.ranges(), 2);
    }
}
