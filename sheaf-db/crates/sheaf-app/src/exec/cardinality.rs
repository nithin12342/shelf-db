// Timestamp: 2026-12-11_14-47-58 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: b27495366847c9b43bb1faa928a717ea51f3fce2
//
// cardinality.rs - O(1) exact cardinality over a bit-plane incidence index.
//
// The complexity reference claimed O(W / 8) for an exact count, while Redis
// PFCOUNT is O(1). This module removes that bottleneck. It maintains the
// popcount incrementally when a key is inserted or removed. A query reads one
// cached integer, so exact cardinality is O(1). The index does not change any
// other operator and does not touch the typed local scan.

/// Exact cardinality of a set of non-negative integer keys.
///
/// The index stores one bit per key. Insert and remove update a cached count
/// only when a bit changes. `count` returns the cached value in O(1). Memory
/// use is O(W) words, where W is the largest key divided by 64 plus one.
pub struct ExactCardinality {
    words: Vec<u64>,
    count: u64,
}

impl ExactCardinality {
    /// Create an empty index. No key is stored, so the count starts at zero.
    pub fn new() -> Self {
        Self {
            words: Vec::new(),
            count: 0,
        }
    }

    /// Return the exact number of distinct keys. This is an O(1) read.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// Return true when the key is present. This is an O(1) read.
    pub fn contains(&self, key: u64) -> bool {
        let word = key / 64;
        let bit = key % 64;
        self.words
            .get(word as usize)
            .is_some_and(|value| value & (1u64 << bit) != 0)
    }

    /// Insert one key. Return true only when the key was absent.
    ///
    /// The index grows when a key needs a new word. That growth happens once
    /// for each new word and is amortized O(1) per insertion.
    pub fn insert(&mut self, key: u64) -> bool {
        let word = (key / 64) as usize;
        let bit = key % 64;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        let mask = 1u64 << bit;
        let slot = &mut self.words[word];
        if *slot & mask != 0 {
            return false;
        }
        *slot |= mask;
        self.count += 1;
        true
    }

    /// Remove one key. Return true only when the key was present.
    pub fn remove(&mut self, key: u64) -> bool {
        let word = (key / 64) as usize;
        let bit = key % 64;
        let Some(slot) = self.words.get_mut(word) else {
            return false;
        };
        let mask = 1u64 << bit;
        if *slot & mask == 0 {
            return false;
        }
        *slot &= !mask;
        self.count -= 1;
        true
    }
}

impl Default for ExactCardinality {
    fn default() -> Self {
        Self::new()
    }
}
