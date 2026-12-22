// Timestamp: 2026-12-21_13-14-30 +05:30
// Consistent hash, Merkle anti-entropy, and gossip failure detection.

use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------
// 7. Consistent hash
// ---------------------------------------------------------------------------

/// A deterministic FNV-1a 64 bit hash.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// A 64 bit mixing finalizer. It spreads correlated hashes over the full range.
fn mix64(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

/// A consistent hash ring with virtual nodes.
#[derive(Clone, Debug, Default)]
pub struct ConsistentHash {
    virtual_nodes: usize,
    ring: BTreeMap<u64, String>,
}

impl ConsistentHash {
    /// Create a ring with the given number of virtual nodes per real node.
    pub fn new(virtual_nodes: usize) -> Self {
        ConsistentHash { virtual_nodes: virtual_nodes.max(1), ring: BTreeMap::new() }
    }

    fn token(node: &str, virtual_index: usize) -> u64 {
        mix64(fnv1a(format!("{node}#{virtual_index}").as_bytes()))
    }

    /// Add a node and its virtual nodes.
    pub fn add_node(&mut self, node: &str) {
        for virtual_index in 0..self.virtual_nodes {
            self.ring.insert(Self::token(node, virtual_index), node.to_string());
        }
    }

    /// Route a key to the first ring token at or after its hash, with wrap-around.
    pub fn route_key(&self, key: &str) -> Option<&str> {
        if self.ring.is_empty() {
            return None;
        }
        let hash = fnv1a(key.as_bytes());
        self.ring
            .range(hash..)
            .next()
            .or_else(|| self.ring.iter().next())
            .map(|(_, node)| node.as_str())
    }

    /// Return the real nodes on the ring.
    pub fn nodes(&self) -> BTreeSet<&str> {
        self.ring.values().map(String::as_str).collect()
    }
}

// ---------------------------------------------------------------------------
// 8. Merkle anti-entropy
// ---------------------------------------------------------------------------

/// A named Merkle mismatch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MerkleMismatch {
    /// A leaf differs. The index is the record position.
    Leaf { index: usize, left: u64, right: u64 },
    /// The two trees hold a different number of records.
    Shape { left_len: usize, right_len: usize },
}

impl MerkleMismatch {
    /// Return the stable cause name for this mismatch.
    pub fn cause(&self) -> &'static str {
        match self {
            MerkleMismatch::Leaf { .. } => "merkle leaf mismatch",
            MerkleMismatch::Shape { .. } => "merkle tree shape mismatch",
        }
    }
}

/// A binary Merkle tree over byte records.
#[derive(Clone, Debug)]
pub struct MerkleTree {
    leaves: Vec<u64>,
    levels: Vec<Vec<u64>>,
}

fn combine(left: u64, right: u64) -> u64 {
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&left.to_le_bytes());
    bytes[8..].copy_from_slice(&right.to_le_bytes());
    fnv1a(&bytes)
}

impl MerkleTree {
    /// Build a tree from byte records.
    pub fn build(records: &[Vec<u8>]) -> Self {
        let leaves: Vec<u64> = records.iter().map(|record| fnv1a(record)).collect();
        let mut levels = vec![leaves.clone()];
        while levels.last().map(|level| level.len()).unwrap_or(0) > 1 {
            let previous = levels.last().expect("a level exists");
            let mut next = Vec::with_capacity(previous.len().div_ceil(2));
            for pair in previous.chunks(2) {
                let right = pair.get(1).copied().unwrap_or(0);
                next.push(combine(pair[0], right));
            }
            levels.push(next);
        }
        MerkleTree { leaves, levels }
    }

    /// Return the root hash. An empty tree returns zero.
    pub fn root(&self) -> u64 {
        self.levels.last().and_then(|level| level.first()).copied().unwrap_or(0)
    }

    fn diff_node(&self, other: &Self, level: usize, index: usize) -> Option<usize> {
        if self.levels[level][index] == other.levels[level][index] {
            return None;
        }
        if level == 0 {
            return Some(index);
        }
        let child = index * 2;
        if child < self.levels[level - 1].len() {
            if let Some(leaf) = self.diff_node(other, level - 1, child) {
                return Some(leaf);
            }
        }
        let right = child + 1;
        if right < self.levels[level - 1].len() {
            return self.diff_node(other, level - 1, right);
        }
        None
    }

    /// Compare two trees and return the first differing record.
    pub fn diff(&self, other: &Self) -> Result<(), MerkleMismatch> {
        if self.leaves.len() != other.leaves.len() {
            return Err(MerkleMismatch::Shape {
                left_len: self.leaves.len(),
                right_len: other.leaves.len(),
            });
        }
        if self.leaves.is_empty() {
            return Ok(());
        }
        let top = self.levels.len() - 1;
        match self.diff_node(other, top, 0) {
            Some(index) => Err(MerkleMismatch::Leaf {
                index,
                left: self.leaves[index],
                right: other.leaves[index],
            }),
            None => Ok(()),
        }
    }
}

// ---------------------------------------------------------------------------
// 12. Gossip and failure detector
// ---------------------------------------------------------------------------

/// A named failure cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureCause {
    /// The peer id is not in the cluster.
    UnknownPeer { id: u32 },
    /// The peer stopped sending heartbeats.
    DeadPeer { id: u32, last_heartbeat: u64, age: u64 },
}

impl FailureCause {
    /// Return the stable cause name for this failure.
    pub fn cause(&self) -> &'static str {
        match self {
            FailureCause::UnknownPeer { .. } => "gossip unknown peer",
            FailureCause::DeadPeer { .. } => "gossip dead peer",
        }
    }
}

/// A three-or-more peer gossip model. Each observer holds a heartbeat for each subject.
#[derive(Clone, Debug)]
pub struct GossipCluster {
    ids: Vec<u32>,
    knowledge: BTreeMap<(u32, u32), u64>,
    suspicion_ticks: u64,
}

impl GossipCluster {
    /// Create a cluster with zero knowledge and a suspicion threshold.
    pub fn new(ids: &[u32], suspicion_ticks: u64) -> Self {
        let mut knowledge = BTreeMap::new();
        for &observer in ids {
            for &subject in ids {
                knowledge.insert((observer, subject), 0);
            }
        }
        GossipCluster { ids: ids.to_vec(), knowledge, suspicion_ticks }
    }

    /// Record a heartbeat. Only the peer itself knows it before gossip.
    pub fn beat(&mut self, id: u32, tick: u64) -> Result<(), FailureCause> {
        if !self.ids.contains(&id) {
            return Err(FailureCause::UnknownPeer { id });
        }
        if let Some(entry) = self.knowledge.get_mut(&(id, id)) {
            if tick > *entry {
                *entry = tick;
            }
        }
        Ok(())
    }

    /// Run one gossip round. Each observer adopts the highest heartbeat known for a subject.
    pub fn gossip_round(&mut self) {
        for &subject in &self.ids {
            let highest = self
                .ids
                .iter()
                .filter_map(|observer| self.knowledge.get(&(*observer, subject)).copied())
                .max()
                .unwrap_or(0);
            for &observer in &self.ids {
                if let Some(entry) = self.knowledge.get_mut(&(observer, subject)) {
                    if *entry < highest {
                        *entry = highest;
                    }
                }
            }
        }
    }

    /// Return the dead peers that one observer sees at the given tick.
    pub fn detect(&self, observer: u32, now: u64) -> Result<Vec<FailureCause>, FailureCause> {
        if !self.ids.contains(&observer) {
            return Err(FailureCause::UnknownPeer { id: observer });
        }
        let mut out = Vec::new();
        for &subject in &self.ids {
            if subject == observer {
                continue;
            }
            let last_heartbeat = self.knowledge.get(&(observer, subject)).copied().unwrap_or(0);
            let age = now.saturating_sub(last_heartbeat);
            if age > self.suspicion_ticks {
                out.push(FailureCause::DeadPeer { id: subject, last_heartbeat, age });
            }
        }
        Ok(out)
    }
}
