// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// queries.rs - the canonical Topological Query Language (TQL) hypercell
// query set. Each name is also the query selector that the `tick_bench`
// binary accepts. There is no Structured Query Language (SQL) text here.

/// The six canonical query names, in documentation order.
pub fn all() -> [&'static str; 6] {
    ["window", "slice", "point", "scan", "single-groupby-1-1-1", "lastpoint"]
}

#[cfg(test)]
pub fn is_known(name: &str) -> bool {
    all().contains(&name)
}

#[cfg(test)]
mod tests {
    use super::{all, is_known};

    #[test]
    fn the_canonical_set_holds_six_unique_names() {
        let names = all();
        assert_eq!(names.len(), 6);
        for (index, name) in names.iter().enumerate() {
            assert!(is_known(name), "{name} must be known");
            assert!(!names[..index].contains(name), "{name} must be unique");
        }
        assert!(!is_known("select"));
        assert!(!is_known(""));
    }
}
