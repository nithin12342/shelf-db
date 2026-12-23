// Timestamp: 2026-12-23_20-10-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// analytics.rs - Analytical operators added for full 7-opponent parity:
//   - `rollup_2d`: hierarchical subtotals (a, b), (a, ALL), (ALL, ALL)
//   - `cube_2d`: full 2D lattice (a, b), (a, ALL), (ALL, b), (ALL, ALL)
//   - `match_recognize_rising`: sequential strictly rising runs of length >= min_len

use std::collections::BTreeMap;

/// One row of a 2D aggregate lattice (`None` denotes the SQL `ALL` subtotal).
#[derive(Clone, Debug, PartialEq)]
pub struct LatticeRow {
    pub dim_a: Option<String>,
    pub dim_b: Option<String>,
    pub count: u64,
    pub sum: f64,
}

/// One detected rising-value run from `match_recognize_rising`.
#[derive(Clone, Debug, PartialEq)]
pub struct RisingRun {
    pub start_row: usize,
    pub end_row: usize,
    pub length: usize,
    pub start_value: f64,
    pub end_value: f64,
}

/// Compute `GROUP BY ROLLUP (a, b)` over `(dim_a, dim_b, value)` cells.
/// Produces detail rows `(Some(a), Some(b))`, subtotals `(Some(a), None)`,
/// and the grand total `(None, None)`.
pub fn rollup_2d(detail: &BTreeMap<(String, String), (u64, f64)>) -> Vec<LatticeRow> {
    let mut by_a: BTreeMap<String, (u64, f64)> = BTreeMap::new();
    let mut total = (0u64, 0.0f64);
    let mut out = Vec::with_capacity(detail.len() + 2);

    for ((a, b), &(c, s)) in detail {
        out.push(LatticeRow {
            dim_a: Some(a.clone()),
            dim_b: Some(b.clone()),
            count: c,
            sum: s,
        });
        let ea = by_a.entry(a.clone()).or_insert((0, 0.0));
        ea.0 += c;
        ea.1 += s;
        total.0 += c;
        total.1 += s;
    }
    for (a, (c, s)) in by_a {
        out.push(LatticeRow { dim_a: Some(a), dim_b: None, count: c, sum: s });
    }
    out.push(LatticeRow { dim_a: None, dim_b: None, count: total.0, sum: total.1 });
    out
}

/// Compute `GROUP BY CUBE (a, b)` over `(dim_a, dim_b, value)` cells.
/// Produces detail rows, `a` subtotals, `b` subtotals, and the grand total.
pub fn cube_2d(detail: &BTreeMap<(String, String), (u64, f64)>) -> Vec<LatticeRow> {
    let mut out = rollup_2d(detail);
    let mut by_b: BTreeMap<String, (u64, f64)> = BTreeMap::new();
    for ((_, b), &(c, s)) in detail {
        let eb = by_b.entry(b.clone()).or_insert((0, 0.0));
        eb.0 += c;
        eb.1 += s;
    }
    for (b, (c, s)) in by_b {
        out.push(LatticeRow { dim_a: None, dim_b: Some(b), count: c, sum: s });
    }
    out
}

/// Detect maximal strictly rising contiguous runs of length >= `min_len`.
pub fn match_recognize_rising(values: &[f64], min_len: usize) -> Vec<RisingRun> {
    if min_len == 0 || values.is_empty() {
        return Vec::new();
    }
    let mut runs = Vec::new();
    let mut start = 0usize;
    for i in 1..values.len() {
        if !(values[i] > values[i - 1]) {
            let len = i - start;
            if len >= min_len {
                runs.push(RisingRun {
                    start_row: start,
                    end_row: i - 1,
                    length: len,
                    start_value: values[start],
                    end_value: values[i - 1],
                });
            }
            start = i;
        }
    }
    let tail_len = values.len() - start;
    if tail_len >= min_len {
        let last = values.len() - 1;
        runs.push(RisingRun {
            start_row: start,
            end_row: last,
            length: tail_len,
            start_value: values[start],
            end_value: values[last],
        });
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollup_and_cube_subtotals_match_expected_totals() {
        let mut detail = BTreeMap::new();
        detail.insert(("A".to_string(), "0".to_string()), (2, 10.0));
        detail.insert(("A".to_string(), "1".to_string()), (3, 15.0));
        detail.insert(("N".to_string(), "0".to_string()), (5, 25.0));

        let r = rollup_2d(&detail);
        let grand = r.iter().find(|x| x.dim_a.is_none() && x.dim_b.is_none()).unwrap();
        assert_eq!(grand.count, 10);
        assert_eq!(grand.sum, 50.0);

        let c = cube_2d(&detail);
        let sub_b0 = c.iter().find(|x| x.dim_a.is_none() && x.dim_b.as_deref() == Some("0")).unwrap();
        assert_eq!(sub_b0.count, 7);
        assert_eq!(sub_b0.sum, 35.0);
    }

    #[test]
    fn match_recognize_finds_strictly_rising_runs() {
        let vals = [1.0, 2.0, 3.5, 2.0, 4.0, 5.0, 6.0, 7.0];
        let runs = match_recognize_rising(&vals, 3);
        assert_eq!(runs.len(), 2);
        assert_eq!((runs[0].start_row, runs[0].end_row, runs[0].length), (0, 2, 3));
        assert_eq!((runs[1].start_row, runs[1].end_row, runs[1].length), (3, 7, 5));
    }
}
