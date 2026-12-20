// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/placement.rs - tiered placement scheduler (F16).

use super::topology::{Tier, TierTopology};

/// One placement decision for a partition working set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub partition: usize,
    pub working_set_bytes: u64,
    pub tier: Tier,
    pub fits_tier: bool,
}

/// Schedules partitions onto the first tier that holds their working set.
pub struct TieredPlacementScheduler {
    topology: TierTopology,
}

impl TieredPlacementScheduler {
    pub fn new(topology: TierTopology) -> Self {
        Self { topology }
    }

    pub fn topology(&self) -> &TierTopology {
        &self.topology
    }

    /// Choose the tier for one partition. A partition that fits L3 stays L3.
    pub fn schedule(&self, partition: usize, working_set_bytes: u64) -> Placement {
        let l3 = self.topology.domain_budget_bytes();
        let (tier, capacity) = if working_set_bytes <= l3 {
            (Tier::L3Resident, l3)
        } else if working_set_bytes <= self.topology.dram_bytes.max(1) {
            (Tier::Dram, self.topology.dram_bytes)
        } else if self.topology.tier_available(Tier::Nvme) {
            let nvme = self.topology.capacity_bytes(Tier::Nvme);
            if nvme == 0 || working_set_bytes <= nvme {
                (Tier::Nvme, nvme)
            } else {
                (Tier::Nvme, nvme)
            }
        } else if self.topology.tier_available(Tier::Hdd) {
            (Tier::Hdd, self.topology.capacity_bytes(Tier::Hdd))
        } else {
            (Tier::Hdd, 0)
        };
        let fits_tier = capacity == 0 || working_set_bytes <= capacity;
        Placement { partition, working_set_bytes, tier, fits_tier }
    }

    /// Schedule `partitions` equal partitions of `total_bytes`.
    pub fn schedule_all(&self, partitions: usize, total_bytes: u64) -> Vec<Placement> {
        let count = partitions.max(1) as u64;
        let per = total_bytes.div_ceil(count);
        (0..count as usize).map(|index| self.schedule(index, per)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_partition_stays_in_l3() {
        let topology = TierTopology {
            l1_cache_bytes: 32 * 1024,
            l2_cache_bytes: 1024 * 1024,
            l3_cache_bytes: 4 * 1024 * 1024,
            dram_bytes: 8 * 1024 * 1024 * 1024,
            nvme: crate::hardware::capability::Capability::Available { detail: "test".into() },
            hdd: crate::hardware::capability::Capability::Unsupported { reason: "no HDD present".into() },
            provenance: "test".into(),
        };
        let scheduler = TieredPlacementScheduler::new(topology);
        let small = scheduler.schedule(0, 1024 * 1024);
        assert_eq!(small.tier, Tier::L3Resident);
        let large = scheduler.schedule(1, 10 * 1024 * 1024 * 1024);
        assert_eq!(large.tier, Tier::Nvme);
    }
}
