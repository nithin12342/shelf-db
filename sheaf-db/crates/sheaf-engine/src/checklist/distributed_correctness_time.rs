// Timestamp: 2026-12-21_13-14-30 +05:30
// Hybrid logical clock, last-write-wins register, and snapshot isolation.

use std::collections::BTreeMap;

use super::Row;

// ---------------------------------------------------------------------------
// 3. Hybrid logical clock
// ---------------------------------------------------------------------------

/// A hybrid logical clock timestamp. Ordering is wall, then counter, then node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HlcTimestamp {
    pub wall: u64,
    pub counter: u64,
    pub node_id: u16,
}

/// A hybrid logical clock for one node.
#[derive(Clone, Debug)]
pub struct HybridLogicalClock {
    wall: u64,
    counter: u64,
    node_id: u16,
}

impl HybridLogicalClock {
    /// Create a clock for a node.
    pub fn new(node_id: u16) -> Self {
        HybridLogicalClock { wall: 0, counter: 0, node_id }
    }

    /// Return the current timestamp without advancing.
    pub fn now(&self) -> HlcTimestamp {
        HlcTimestamp { wall: self.wall, counter: self.counter, node_id: self.node_id }
    }

    /// Advance on a local event. The physical time may go backwards.
    pub fn tick(&mut self, physical: u64) -> HlcTimestamp {
        if physical > self.wall {
            self.wall = physical;
            self.counter = 0;
        } else {
            self.counter = self.counter.saturating_add(1);
        }
        self.now()
    }

    /// Merge a remote timestamp. The result stays monotonic under skew.
    pub fn update(&mut self, physical: u64, remote: HlcTimestamp) -> HlcTimestamp {
        let max_wall = physical.max(self.wall).max(remote.wall);
        if max_wall == self.wall && max_wall == remote.wall {
            self.counter = self.counter.max(remote.counter).saturating_add(1);
        } else if max_wall == self.wall {
            self.counter = self.counter.saturating_add(1);
        } else if max_wall == remote.wall {
            self.counter = remote.counter.saturating_add(1);
        } else {
            self.counter = 0;
        }
        self.wall = max_wall;
        self.now()
    }
}

// ---------------------------------------------------------------------------
// 4. Last-write-wins register
// ---------------------------------------------------------------------------

/// A last-write-wins register ordered by the hybrid logical clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LwwRegister<T> {
    value: Option<T>,
    timestamp: Option<HlcTimestamp>,
}

impl<T> Default for LwwRegister<T> {
    fn default() -> Self {
        LwwRegister { value: None, timestamp: None }
    }
}

impl<T: Clone> LwwRegister<T> {
    /// Create an empty register.
    pub fn new() -> Self {
        Self::default()
    }

    /// Write a value. A newer timestamp wins. Equal timestamps break on node id.
    pub fn write(&mut self, value: T, timestamp: HlcTimestamp) -> bool {
        let accept = match self.timestamp {
            None => true,
            Some(current) => timestamp > current,
        };
        if accept {
            self.value = Some(value);
            self.timestamp = Some(timestamp);
        }
        accept
    }

    /// Read the current value.
    pub fn read(&self) -> Option<&T> {
        self.value.as_ref()
    }

    /// Read the current timestamp.
    pub fn timestamp(&self) -> Option<HlcTimestamp> {
        self.timestamp
    }
}

// ---------------------------------------------------------------------------
// 6. Snapshot isolation
// ---------------------------------------------------------------------------

/// A versioned key/value store with snapshot reads.
#[derive(Clone, Debug, Default)]
pub struct VersionedStore {
    history: BTreeMap<String, Vec<(u64, String)>>,
}

impl VersionedStore {
    /// Create an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Write rows at a version. A later write of the same key at the same version replaces it.
    pub fn write(&mut self, version: u64, rows: &[Row]) {
        for (key, value) in rows {
            let versions = self.history.entry(key.clone()).or_default();
            match versions.binary_search_by_key(&version, |(ver, _)| *ver) {
                Ok(index) => versions[index].1 = value.clone(),
                Err(index) => versions.insert(index, (version, value.clone())),
            }
        }
    }

    /// Read the state as of a version. Later writes are excluded.
    pub fn read_as_of(&self, version: u64) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for (key, versions) in &self.history {
            if let Some((_, value)) = versions.iter().rev().find(|(ver, _)| *ver <= version) {
                out.insert(key.clone(), value.clone());
            }
        }
        out
    }

    /// Read the newest state.
    pub fn read_latest(&self) -> BTreeMap<String, String> {
        self.read_as_of(u64::MAX)
    }
}
