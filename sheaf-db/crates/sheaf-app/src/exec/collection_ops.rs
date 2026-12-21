// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/collection_ops.rs - hash, list, and stream collection mutation plus
// sorted-set operations for G48 and G54. Each operation reports affected
// counts and returns explicit errors for an absent type.

use std::collections::BTreeMap;

/// Hash, list, or stream state keyed by collection name.
#[derive(Clone, Debug, PartialEq)]
pub enum Collection {
    Hash(BTreeMap<String, String>),
    List(Vec<String>),
    Stream(Vec<(u64, String)>),
}

/// One collection store with typed operations.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionStore {
    pub collections: BTreeMap<String, Collection>,
}

impl CollectionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&mut self, name: &str, collection: Collection) {
        self.collections.insert(name.to_owned(), collection);
    }

    /// HSET: set one hash field. Return the number of new fields.
    pub fn hset(&mut self, name: &str, field: &str, value: &str) -> Result<usize, String> {
        match self.collections.get_mut(name) {
            Some(Collection::Hash(map)) => {
                let is_new = map.insert(field.to_owned(), value.to_owned()).is_none();
                Ok(usize::from(is_new))
            }
            _ => Err(format!("collection {name} is not a hash")),
        }
    }

    /// LPUSH: push to the head of a list.
    pub fn lpush(&mut self, name: &str, value: &str) -> Result<usize, String> {
        match self.collections.get_mut(name) {
            Some(Collection::List(list)) => {
                list.insert(0, value.to_owned());
                Ok(list.len())
            }
            _ => Err(format!("collection {name} is not a list")),
        }
    }

    /// XADD: append a stream entry with a strictly increasing id.
    pub fn xadd(&mut self, name: &str, value: &str) -> Result<u64, String> {
        match self.collections.get_mut(name) {
            Some(Collection::Stream(entries)) => {
                let next_id = entries.last().map_or(1, |(id, _)| id + 1);
                entries.push((next_id, value.to_owned()));
                Ok(next_id)
            }
            _ => Err(format!("collection {name} is not a stream")),
        }
    }
}

/// Sorted set state for ZADD, ZUNIONSTORE, ZREM by score.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SortedSet {
    pub scores: BTreeMap<String, f64>,
}

impl SortedSet {
    pub fn zadd(&mut self, members: &[(&str, f64)]) -> usize {
        let mut added = 0usize;
        for (member, score) in members {
            if self.scores.insert((*member).to_owned(), *score).is_none() {
                added += 1;
            }
        }
        added
    }

    pub fn score(&self, member: &str) -> Option<f64> {
        self.scores.get(member).copied()
    }

    /// Remove every member with score in the inclusive range.
    pub fn zremrangebyscore(&mut self, min: f64, max: f64) -> usize {
        let before = self.scores.len();
        self.scores.retain(|_, score| *score < min || *score > max);
        before - self.scores.len()
    }

    pub fn members_by_score(&self) -> Vec<(String, f64)> {
        let mut list: Vec<(String, f64)> =
            self.scores.iter().map(|(m, s)| (m.clone(), *s)).collect();
        list.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        list
    }
}

/// ZUNIONSTORE: merge input sorted sets into one destination. Duplicate
/// members take their maximum score across the inputs.
pub fn zunionstore(sets: &[&SortedSet]) -> SortedSet {
    let mut merged = SortedSet::default();
    for set in sets {
        for (member, score) in &set.scores {
            let slot = merged.scores.entry(member.clone()).or_insert(*score);
            if *score > *slot {
                *slot = *score;
            }
        }
    }
    merged
}
