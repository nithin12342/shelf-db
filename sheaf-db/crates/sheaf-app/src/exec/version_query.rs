// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/version_query.rs - AS OF version predicate for G52 over the storage
// version history. The lookup returns the newest value at or before the
// requested version.

use sheaf_storage::lsp::version::VersionStore;

/// Return the row version visible at `version`, or None when the key had no
/// value at that time.
pub fn as_of(store: &VersionStore, key: &str, version: u64) -> Option<String> {
    store.value_at(key, version)
}

/// Return the latest visible value for every key at a version.
pub fn as_of_snapshot(store: &VersionStore, version: u64) -> Vec<(String, String)> {
    store.snapshot_at(version)
}

/// Filter rows by a version column: keep rows whose version is at most the
/// requested version.
pub fn filter_versions(versions: &[u64], requested: u64) -> Vec<usize> {
    versions
        .iter()
        .enumerate()
        .filter(|(_, version)| **version <= requested)
        .map(|(index, _)| index)
        .collect()
}
