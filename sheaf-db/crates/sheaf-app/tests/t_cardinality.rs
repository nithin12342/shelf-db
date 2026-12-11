// Timestamp: 2026-12-11_14-47-58 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: b27495366847c9b43bb1faa928a717ea51f3fce2
//
// t_cardinality.rs - the O(1) exact cardinality index on real order rows.
//
// The test reads the second column of orders.csv, which is the customer key.
// The expected count comes from the distinct keys in those rows. No constant
// in this file produces the expected result.

use std::collections::BTreeSet;
use std::path::Path;

use sheaf_app::exec::cardinality::ExactCardinality;

fn order_keys() -> Vec<u64> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../results/trilateral_same_env_2026-11-29_18-07-30/data_clean/orders.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("unsupported: cannot read the real order rows {}: {error}", path.display())
    });
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split(',')
                .nth(1)
                .expect("the second field is the customer key")
                .trim()
                .parse::<u64>()
                .expect("an integer customer key")
        })
        .collect()
}

#[test]
fn exact_count_matches_distinct_real_customer_keys() {
    let keys = order_keys();
    assert!(!keys.is_empty(), "the real data has order rows");
    let expected = keys.iter().copied().collect::<BTreeSet<u64>>().len() as u64;
    let mut index = ExactCardinality::new();
    for key in &keys {
        index.insert(*key);
    }
    assert_eq!(index.count(), expected);
    for key in &keys {
        assert!(index.contains(*key), "an inserted real key is present");
    }
}

#[test]
fn repeated_inserts_do_not_change_the_count() {
    let keys = order_keys();
    let expected = keys.iter().copied().collect::<BTreeSet<u64>>().len() as u64;
    let mut index = ExactCardinality::new();
    for key in &keys {
        index.insert(*key);
    }
    for key in &keys {
        assert!(!index.insert(*key), "a second insert of a present key reports false");
    }
    assert_eq!(index.count(), expected);
}

#[test]
fn removals_of_real_keys_return_the_count_to_zero() {
    let keys = order_keys();
    let mut index = ExactCardinality::new();
    for key in &keys {
        index.insert(*key);
    }
    let start = index.count();
    assert!(start > 0);
    let unique = keys.iter().copied().collect::<BTreeSet<u64>>();
    for key in &unique {
        assert!(index.remove(*key), "the first removal of a real key reports true");
    }
    for key in &unique {
        assert!(!index.remove(*key), "a second removal of an absent key reports false");
        assert!(!index.contains(*key), "the removed real key is absent");
    }
    assert_eq!(index.count(), 0);
    assert!(!index.contains(keys[0]));
}

#[test]
fn a_key_that_needs_a_new_word_is_counted_exactly() {
    let keys = order_keys();
    let boundary = (keys.iter().copied().max().expect("a real key") / 64 + 2) * 64;
    let mut index = ExactCardinality::new();
    for key in &keys {
        index.insert(*key);
    }
    let before = index.count();
    assert!(index.insert(boundary));
    assert_eq!(index.count(), before + 1);
    assert!(index.contains(boundary));
    assert!(index.remove(boundary));
    assert_eq!(index.count(), before);
}
