// Timestamp: 2026-12-23_20-50-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// duckdb_grouping.rs - DuckDB-equivalent grouping & ordered aggregates:
//   - `grouping_sets`: arbitrary custom subsets of key columns
//   - `group_by_all`: auto-group by all non-aggregated column indices
//   - `list_agg` / `string_agg`: ordered collection and joined string aggregates

use std::collections::BTreeMap;

/// One aggregated row produced by `grouping_sets` or `group_by_all`.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupingSetRow {
    pub set_index: usize,
    pub key: Vec<Option<String>>,
    pub count: u64,
    pub sum: f64,
}

/// Compute `GROUP BY GROUPING SETS (...)` over `(row_keys, metric)` tuples.
/// Each entry in `sets` lists the column indices active in that grouping set.
/// Inactive columns in a row appear as `None` (SQL `NULL` subtotal marker).
pub fn grouping_sets(
    rows: &[(Vec<String>, f64)],
    sets: &[Vec<usize>],
    num_dims: usize,
) -> Vec<GroupingSetRow> {
    let mut out = Vec::new();
    for (set_idx, cols) in sets.iter().enumerate() {
        let mut acc: BTreeMap<Vec<Option<String>>, (u64, f64)> = BTreeMap::new();
        for (keys, val) in rows {
            let mut key = vec![None; num_dims];
            for &c in cols {
                if c < num_dims && c < keys.len() {
                    key[c] = Some(keys[c].clone());
                }
            }
            let e = acc.entry(key).or_insert((0, 0.0));
            e.0 += 1;
            e.1 += *val;
        }
        for (key, (count, sum)) in acc {
            out.push(GroupingSetRow { set_index: set_idx, key, count, sum });
        }
    }
    out
}

/// Compute `GROUP BY ALL`: automatically groups by every column index in
/// `0 .. num_dims` not listed in `agg_cols`.
pub fn group_by_all(
    rows: &[(Vec<String>, f64)],
    num_dims: usize,
    agg_cols: &[usize],
) -> Vec<GroupingSetRow> {
    let active: Vec<usize> = (0..num_dims).filter(|c| !agg_cols.contains(c)).collect();
    grouping_sets(rows, &[active], num_dims)
}

/// Ordered `LIST(value ORDER BY key)` aggregate.
pub fn list_agg(items: &[(i64, String)]) -> Vec<String> {
    let mut sorted = items.to_vec();
    sorted.sort_by_key(|(k, _)| *k);
    sorted.into_iter().map(|(_, v)| v).collect()
}

/// Ordered `STRING_AGG(value, sep ORDER BY key)` aggregate.
pub fn string_agg(items: &[(i64, String)], sep: &str) -> String {
    list_agg(items).join(sep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_sets_and_group_by_all_match_expected_totals() {
        let rows = vec![
            (vec!["A".into(), "X".into()], 10.0),
            (vec!["A".into(), "Y".into()], 20.0),
            (vec!["B".into(), "X".into()], 30.0),
        ];
        let gs = grouping_sets(&rows, &[vec![0], vec![1], vec![]], 2);
        let grand = gs.iter().find(|r| r.set_index == 2).unwrap();
        assert_eq!(grand.count, 3);
        assert_eq!(grand.sum, 60.0);
        let a_row = gs.iter().find(|r| r.set_index == 0 && r.key[0].as_deref() == Some("A")).unwrap();
        assert_eq!(a_row.sum, 30.0);
        let gba = group_by_all(&rows, 2, &[1]);
        assert_eq!(gba.len(), 2);
    }

    #[test]
    fn list_agg_and_string_agg_preserve_order() {
        let items = vec![(3, "c".into()), (1, "a".into()), (2, "b".into())];
        assert_eq!(list_agg(&items), vec!["a", "b", "c"]);
        assert_eq!(string_agg(&items, ","), "a,b,c");
    }
}
