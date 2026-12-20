// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/topology.rs - measured tier topology (F16, F24).

use super::capability::{Capability, HostFacts};

/// One storage or memory tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    L3Resident,
    Dram,
    Nvme,
    Hdd,
}

/// Measured capacities and provenance. A zero capacity means unprobed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierTopology {
    pub l1_cache_bytes: u64,
    pub l2_cache_bytes: u64,
    pub l3_cache_bytes: u64,
    pub dram_bytes: u64,
    pub nvme: Capability,
    pub hdd: Capability,
    pub provenance: String,
}

impl TierTopology {
    /// Build a topology from measured host facts.
    pub fn from_host(facts: &HostFacts) -> Self {
        Self {
            l1_cache_bytes: facts.l1_cache_bytes,
            l2_cache_bytes: facts.l2_cache_bytes,
            l3_cache_bytes: facts.l3_cache_bytes,
            dram_bytes: facts.dram_bytes,
            nvme: facts.nvme.clone(),
            hdd: facts.hdd.clone(),
            provenance: format!("probe on {} with {} logical cpus", facts.platform, facts.logical_cpus),
        }
    }

    /// Cache bytes that the scheduler can use for one domain.
    pub fn domain_budget_bytes(&self) -> u64 {
        self.l3_cache_bytes.max(1)
    }

    /// Capacity of one tier, or zero when the tier is unsupported.
    pub fn capacity_bytes(&self, tier: Tier) -> u64 {
        match tier {
            Tier::L3Resident => self.l3_cache_bytes,
            Tier::Dram => self.dram_bytes,
            Tier::Nvme if self.nvme.is_available() => {
                self.nvme.detail().and_then(parse_free_bytes).unwrap_or(0)
            }
            Tier::Hdd if self.hdd.is_available() => 0,
            Tier::Nvme | Tier::Hdd => 0,
        }
    }

    /// True when the tier is present on this host.
    pub fn tier_available(&self, tier: Tier) -> bool {
        match tier {
            Tier::L3Resident => self.l3_cache_bytes > 0,
            Tier::Dram => self.dram_bytes > 0,
            Tier::Nvme => self.nvme.is_available(),
            Tier::Hdd => self.hdd.is_available(),
        }
    }
}

fn parse_free_bytes(detail: &str) -> Option<u64> {
    let start = detail.find('(')? + 1;
    let rest = &detail[start..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_topology_uses_the_probed_cache_size() {
        let facts = super::super::capability::probe_host();
        let topology = TierTopology::from_host(&facts);
        assert_eq!(topology.l3_cache_bytes, facts.l3_cache_bytes);
        assert_eq!(topology.domain_budget_bytes(), facts.l3_cache_bytes.max(1));
    }

    #[test]
    fn unsupported_hdd_has_zero_capacity() {
        let facts = super::super::capability::probe_host();
        let topology = TierTopology::from_host(&facts);
        if !topology.hdd.is_available() {
            assert_eq!(topology.capacity_bytes(Tier::Hdd), 0);
            assert!(!topology.tier_available(Tier::Hdd));
        }
    }
}
