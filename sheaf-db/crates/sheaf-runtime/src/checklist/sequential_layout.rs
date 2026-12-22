// Timestamp: 2026-12-21_11-36-52 +05:30
// Sequential byte arena with ordered tier metadata.
//
// The arena owns one contiguous byte buffer. Metadata stays ordered by key.
// A resolve step finds one placement. The read step then uses the recorded
// offset directly. No broker, external service, or hidden cache is involved.

use crate::hardware::capability::{probe_host, Capability};
use std::collections::HashMap;
use std::mem::size_of;

/// A tier where a payload copy may reside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Sram,
    L1,
    L2,
    L3,
    Ram,
    SolidState,
    Nvme,
    HardDisk,
    MagneticTape,
}

/// Placement of one payload inside the sequential arena.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub key: u64,
    pub tier: Tier,
    pub offset: usize,
    pub length: usize,
    pub priority: u32,
}

/// One physical tier report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierReport {
    pub tier: Tier,
    pub available: bool,
    pub cause: Option<String>,
}

/// Causes used when a physical tier cannot be reached from this runtime.
pub const NO_SRAM_INTERFACE: &str = "no direct static random access memory placement interface in this runtime";
pub const NO_CACHE_INTERFACE: &str = "no direct processor cache placement interface in this runtime";
pub const NO_SOLID_STATE_TIER: &str = "no separate solid state drive tier reported by the host probe";
pub const NO_TAPE_DEVICE: &str = "no magnetic tape device on this host";

/// A contiguous byte arena with ordered metadata.
pub struct SequentialArena {
    bytes: Vec<u8>,
    metadata: Vec<Placement>,
}

impl Default for SequentialArena {
    fn default() -> Self {
        Self::new()
    }
}

impl SequentialArena {
    /// Build an empty arena.
    pub fn new() -> Self {
        Self { bytes: Vec::new(), metadata: Vec::new() }
    }

    /// Append one payload and record its placement.
    pub fn insert(&mut self, key: u64, tier: Tier, priority: u32, payload: &[u8]) {
        let offset = self.bytes.len();
        self.bytes.extend_from_slice(payload);
        self.metadata.push(Placement {
            key,
            tier,
            offset,
            length: payload.len(),
            priority,
        });
        if self.metadata.len() >= 2 {
            let last = self.metadata.len() - 1;
            if self.metadata[last - 1].key > self.metadata[last].key {
                self.metadata.sort_by_key(|item| item.key);
            }
        }
    }

    /// Ordered metadata. Keys stay in ascending order after every insert.
    pub fn metadata(&self) -> &[Placement] {
        &self.metadata
    }

    /// Resolve a key from ordered metadata.
    pub fn resolve(&self, key: u64) -> Option<Placement> {
        self.metadata
            .binary_search_by_key(&key, |item| item.key)
            .ok()
            .map(|index| self.metadata[index].clone())
    }

    /// Read the payload bytes at the resolved offset.
    pub fn read(&self, key: u64) -> Option<&[u8]> {
        let placement = self.resolve(key)?;
        self.read_resolved(&placement)
    }

    /// Read the payload bytes for a placement that is already resolved.
    pub fn read_resolved(&self, placement: &Placement) -> Option<&[u8]> {
        self.bytes.get(placement.offset..placement.offset + placement.length)
    }

    /// Give a hot key a new contiguous copy in the given tier.
    pub fn promote(&mut self, key: u64, tier: Tier) -> Result<(), String> {
        let index = self
            .metadata
            .binary_search_by_key(&key, |item| item.key)
            .map_err(|_| format!("key {key} is absent from the sequential arena"))?;
        let old = self.metadata[index].clone();
        let copy = self
            .bytes
            .get(old.offset..old.offset + old.length)
            .ok_or_else(|| format!("payload for key {key} is outside the arena"))?
            .to_vec();
        let offset = self.bytes.len();
        self.bytes.extend_from_slice(&copy);
        self.metadata[index] = Placement {
            key,
            tier,
            offset,
            length: copy.len(),
            priority: old.priority + 1,
        };
        self.metadata.sort_by_key(|item| item.key);
        Ok(())
    }

    /// Report physical availability of each tier on this host.
    pub fn report_tiers(&self) -> Vec<TierReport> {
        let facts = probe_host();
        let nvme_available = facts.nvme.is_available();
        let nvme_cause = match &facts.nvme {
            Capability::Available { .. } => None,
            Capability::Unsupported { reason } => Some(reason.clone()),
        };
        let hdd_available = facts.hdd.is_available();
        let hdd_cause = match &facts.hdd {
            Capability::Available { .. } => None,
            Capability::Unsupported { reason } => Some(reason.clone()),
        };
        vec![
            TierReport { tier: Tier::Sram, available: false, cause: Some(NO_SRAM_INTERFACE.to_owned()) },
            TierReport { tier: Tier::L1, available: false, cause: Some(NO_CACHE_INTERFACE.to_owned()) },
            TierReport { tier: Tier::L2, available: false, cause: Some(NO_CACHE_INTERFACE.to_owned()) },
            TierReport { tier: Tier::L3, available: false, cause: Some(NO_CACHE_INTERFACE.to_owned()) },
            TierReport { tier: Tier::Ram, available: true, cause: None },
            TierReport { tier: Tier::SolidState, available: false, cause: Some(NO_SOLID_STATE_TIER.to_owned()) },
            TierReport { tier: Tier::Nvme, available: nvme_available, cause: nvme_cause },
            TierReport { tier: Tier::HardDisk, available: hdd_available, cause: hdd_cause },
            TierReport { tier: Tier::MagneticTape, available: false, cause: Some(NO_TAPE_DEVICE.to_owned()) },
        ]
    }

    /// Total payload bytes plus metadata bytes.
    pub fn footprint_bytes(&self) -> usize {
        self.bytes.len() + self.metadata.len() * size_of::<Placement>()
    }

    /// Payload bytes held in the contiguous arena.
    pub fn payload_bytes(&self) -> usize {
        self.bytes.len()
    }

    /// Sum payload lengths in sequential metadata order.
    pub fn scan_sequential(&self) -> u64 {
        self.metadata.iter().map(|item| item.length as u64).sum()
    }

    /// Sum payload lengths in the given key order.
    pub fn scan_order(&self, order: &[u64]) -> u64 {
        order
            .iter()
            .filter_map(|key| self.resolve(*key))
            .map(|item| item.length as u64)
            .sum()
    }
}

/// Largest key that gets a direct address slot.
pub const MAX_DIRECT_SLOTS: u64 = 1_000_000;

/// Direct address metadata index. Dense keys resolve in constant time.
/// Sparse keys use an explicit reported fallback. No fallback is silent.
pub struct DenseMetadataIndex {
    slots: Vec<Option<Placement>>,
    fallback: HashMap<u64, Placement>,
    fallback_reason: Option<String>,
}

impl DenseMetadataIndex {
    /// Build a direct address index from ordered arena metadata.
    pub fn from_arena(arena: &SequentialArena) -> Self {
        let max_key = arena.metadata().last().map(|item| item.key).unwrap_or(0);
        if max_key <= MAX_DIRECT_SLOTS {
            let mut slots = vec![None; max_key as usize + 1];
            for item in arena.metadata() {
                slots[item.key as usize] = Some(item.clone());
            }
            Self { slots, fallback: HashMap::new(), fallback_reason: None }
        } else {
            let fallback = arena
                .metadata()
                .iter()
                .map(|item| (item.key, item.clone()))
                .collect();
            Self {
                slots: Vec::new(),
                fallback,
                fallback_reason: Some(format!(
                    "largest key {} exceeds the declared direct address bound {}",
                    max_key, MAX_DIRECT_SLOTS
                )),
            }
        }
    }

    /// Resolve one key. This is one index step when no fallback is used.
    pub fn resolve(&self, key: u64) -> Option<&Placement> {
        if self.fallback_reason.is_none() {
            self.slots.get(key as usize).and_then(|slot| slot.as_ref())
        } else {
            self.fallback.get(&key)
        }
    }

    /// True when the sparse fallback was used.
    pub fn fallback_used(&self) -> bool {
        self.fallback_reason.is_some()
    }

    /// Named cause of the sparse fallback, or none for the direct path.
    pub fn fallback_reason(&self) -> Option<&str> {
        self.fallback_reason.as_deref()
    }

    /// Number of direct address slots. Zero when the fallback is used.
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }
}
