// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// lsp/version.rs - row history and version lookup for G52 (AS OF). Each put
// appends an immutable (version, value) entry per key. Lookups read the newest
// entry at or before the requested version.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VersionStore {
    history: BTreeMap<String, Vec<(u64, String)>>,
}

impl VersionStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append one version of a key. Versions must increase per key.
    pub fn put(&mut self, key: &str, version: u64, value: &str) -> Result<(), String> {
        let entries = self.history.entry(key.to_owned()).or_default();
        if let Some((last_version, _)) = entries.last() {
            if version <= *last_version {
                return Err(format!(
                    "version {version} for key {key} is not newer than {last_version}"
                ));
            }
        }
        entries.push((version, value.to_owned()));
        Ok(())
    }

    /// Value of one key at the requested version.
    pub fn value_at(&self, key: &str, version: u64) -> Option<String> {
        self.history.get(key).and_then(|entries| {
            entries
                .iter()
                .rev()
                .find(|(entry_version, _)| *entry_version <= version)
                .map(|(_, value)| value.clone())
        })
    }

    /// Latest visible value of every key at the requested version, sorted by
    /// key name.
    pub fn snapshot_at(&self, version: u64) -> Vec<(String, String)> {
        self.history
            .iter()
            .filter_map(|(key, _)| self.value_at(key, version).map(|value| (key.clone(), value)))
            .collect()
    }

    pub fn version_count(&self, key: &str) -> usize {
        self.history.get(key).map_or(0, Vec::len)
    }

    pub fn keys(&self) -> Vec<String> {
        self.history.keys().cloned().collect()
    }
}
