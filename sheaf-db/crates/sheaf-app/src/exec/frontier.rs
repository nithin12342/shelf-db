// Timestamp: 2026-12-11_15-33-22 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// frontier - dense vertex bitset stored as an array of unsigned 64-bit words.
// A set bit at word index w and bit index b denotes vertex w * 64 + b.

/// Dense set of vertices in a fixed universe of `vertex_count` vertices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frontier {
    vertex_count: usize,
    words: Vec<u64>,
}

impl Frontier {
    /// Make an empty frontier for a universe of `vertex_count` vertices.
    pub fn new(vertex_count: usize) -> Self {
        let word_count = vertex_count / 64 + usize::from(vertex_count % 64 != 0);
        Self {
            vertex_count,
            words: vec![0u64; word_count],
        }
    }

    /// Set every bit that denotes a vertex in the universe.
    pub fn fill(&mut self) {
        for word in &mut self.words {
            *word = u64::MAX;
        }
        let remainder = self.vertex_count % 64;
        if remainder != 0 {
            if let Some(last) = self.words.last_mut() {
                *last = u64::MAX >> (64 - remainder);
            }
        }
    }

    /// Add one vertex to the set.
    pub fn insert(&mut self, vertex: usize) {
        assert!(
            vertex < self.vertex_count,
            "vertex {} is outside a universe of {} vertices",
            vertex,
            self.vertex_count
        );
        self.words[vertex / 64] |= 1u64 << (vertex % 64);
    }

    /// Report whether the set holds one vertex.
    pub fn contains(&self, vertex: usize) -> bool {
        if vertex >= self.vertex_count {
            return false;
        }
        (self.words[vertex / 64] >> (vertex % 64)) & 1u64 == 1u64
    }

    /// Replace the set with the union of this set and `other`.
    pub fn union_with(&mut self, other: &Self) {
        self.assert_same_universe(other);
        for (left, right) in self.words.iter_mut().zip(other.words.iter()) {
            *left |= *right;
        }
    }

    /// Replace the set with the intersection of this set and `other`.
    pub fn intersect_with(&mut self, other: &Self) {
        self.assert_same_universe(other);
        for (left, right) in self.words.iter_mut().zip(other.words.iter()) {
            *left &= *right;
        }
    }

    /// Remove every vertex that occurs in `other` from this set.
    pub fn and_not(&mut self, other: &Self) {
        self.assert_same_universe(other);
        for (left, right) in self.words.iter_mut().zip(other.words.iter()) {
            *left &= !*right;
        }
    }

    /// Report whether the set holds no vertex.
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|word| *word == 0u64)
    }

    /// Visit every set vertex in ascending order.
    pub fn set_bits(&self) -> impl Iterator<Item = usize> + '_ {
        self.words
            .iter()
            .enumerate()
            .flat_map(|(word_index, word)| {
                (0..64).filter_map(move |bit_index| {
                    if (*word >> bit_index) & 1u64 == 1u64 {
                        Some(word_index * 64 + bit_index)
                    } else {
                        None
                    }
                })
            })
    }

    /// Return the size of the universe.
    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// Return the number of storage words.
    pub fn word_count(&self) -> usize {
        self.words.len()
    }

    /// Return the storage words.
    pub fn words(&self) -> &[u64] {
        &self.words
    }

    fn assert_same_universe(&self, other: &Self) {
        assert_eq!(
            self.vertex_count, other.vertex_count,
            "frontier universes differ: {} and {}",
            self.vertex_count, other.vertex_count
        );
    }
}
