// Timestamp: 2026-12-23_20-50-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// duckdb_reshape.rs - DuckDB-equivalent relational reshaping & positional join:
//   - `positional_join`: combine two slices strictly by sequential row index
//   - `pivot`: rotate row categories into dynamic aggregate columns
//   - `unpivot`: flatten wide `(id, [(col, val)])` rows into long triples

use std::collections::{BTreeMap, BTreeSet};

/// Result of `PIVOT (SUM(val) FOR col IN (...))`.
#[derive(Clone, Debug, PartialEq)]
pub struct PivotTable {
    pub columns: Vec<String>,
    pub rows: BTreeMap<String, Vec<f64>>,
}

/// One row of `UNPIVOT` output.
#[derive(Clone, Debug, PartialEq)]
pub struct UnpivotRow {
    pub id: String,
    pub attribute: String,
    pub value: f64,
}

/// DuckDB `POSITIONAL JOIN`: pairs rows strictly by index up to `min(left.len(), right.len())`.
pub fn positional_join<A: Clone, B: Clone>(left: &[A], right: &[B]) -> Vec<(A, B)> {
    left.iter().zip(right.iter()).map(|(a, b)| (a.clone(), b.clone())).collect()
}

/// DuckDB `PIVOT`: aggregates `(row_key, col_key, value)` into wide columns.
pub fn pivot_sum(triples: &[(String, String, f64)]) -> PivotTable {
    let col_set: BTreeSet<String> = triples.iter().map(|(_, c, _)| c.clone()).collect();
    let columns: Vec<String> = col_set.into_iter().collect();
    let col_idx: BTreeMap<&str, usize> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| (c.as_str(), i))
        .collect();
    let mut rows: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for (rk, ck, val) in triples {
        let vec = rows.entry(rk.clone()).or_insert_with(|| vec![0.0; columns.len()]);
        if let Some(&idx) = col_idx.get(ck.as_str()) {
            vec[idx] += *val;
        }
    }
    PivotTable { columns, rows }
}

/// DuckDB `UNPIVOT`: converts a `PivotTable` back into `(id, attribute, value)` rows.
pub fn unpivot(table: &PivotTable) -> Vec<UnpivotRow> {
    let mut out = Vec::new();
    for (id, vals) in &table.rows {
        for (i, col) in table.columns.iter().enumerate() {
            if let Some(&value) = vals.get(i) {
                out.push(UnpivotRow {
                    id: id.clone(),
                    attribute: col.clone(),
                    value,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positional_join_pairs_by_row_index() {
        let l = [1, 2, 3];
        let r = ["a", "b"];
        assert_eq!(positional_join(&l, &r), vec![(1, "a"), (2, "b")]);
    }

    #[test]
    fn pivot_and_unpivot_round_trip_sums() {
        let data = vec![
            ("r1".into(), "c1".into(), 10.0),
            ("r1".into(), "c1".into(), 5.0),
            ("r1".into(), "c2".into(), 20.0),
            ("r2".into(), "c2".into(), 7.0),
        ];
        let p = pivot_sum(&data);
        assert_eq!(p.columns, vec!["c1", "c2"]);
        assert_eq!(p.rows["r1"], vec![15.0, 20.0]);
        assert_eq!(p.rows["r2"], vec![0.0, 7.0]);
        let u = unpivot(&p);
        assert_eq!(u.len(), 4);
        assert_eq!(u[0].value, 15.0);
    }
}
