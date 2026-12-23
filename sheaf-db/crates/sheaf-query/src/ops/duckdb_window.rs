// Timestamp: 2026-12-23_20-50-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// duckdb_window.rs - DuckDB-equivalent window functions & QUALIFY filter:
//   - `row_number`, `rank`, `dense_rank`
//   - `lag`, `lead`, `nth_value`
//   - `rolling_sum_rows` (`ROWS BETWEEN n PRECEDING AND CURRENT ROW`)
//   - `qualify` (post-window predicate filter)

/// Computed window metrics for one ordered partition.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowRow {
    pub index: usize,
    pub value: f64,
    pub row_number: usize,
    pub rank: usize,
    pub dense_rank: usize,
    pub lag_1: Option<f64>,
    pub lead_1: Option<f64>,
    pub rolling_sum: f64,
}

/// Evaluate `ROW_NUMBER`, `RANK`, `DENSE_RANK`, `LAG(1)`, `LEAD(1)`, and a
/// `ROWS BETWEEN (frame_preceding) PRECEDING AND CURRENT ROW` rolling sum over
/// an already-ordered partition.
pub fn evaluate_window(values: &[f64], frame_preceding: usize) -> Vec<WindowRow> {
    let mut out = Vec::with_capacity(values.len());
    let mut cur_rank = 1usize;
    let mut cur_dense = 1usize;
    for (i, &val) in values.iter().enumerate() {
        if i > 0 {
            if values[i] != values[i - 1] {
                cur_rank = i + 1;
                cur_dense += 1;
            }
        }
        let lag_1 = if i > 0 { Some(values[i - 1]) } else { None };
        let lead_1 = if i + 1 < values.len() { Some(values[i + 1]) } else { None };
        let start = i.saturating_sub(frame_preceding);
        let rolling_sum: f64 = values[start..=i].iter().sum();
        out.push(WindowRow {
            index: i,
            value: val,
            row_number: i + 1,
            rank: cur_rank,
            dense_rank: cur_dense,
            lag_1,
            lead_1,
            rolling_sum,
        });
    }
    out
}

/// 1-indexed `NTH_VALUE(value, n)` over a partition.
pub fn nth_value(values: &[f64], n_1based: usize) -> Option<f64> {
    if n_1based == 0 {
        return None;
    }
    values.get(n_1based - 1).copied()
}

/// DuckDB `QUALIFY` clause: filter window output rows directly by predicate.
pub fn qualify<F>(rows: Vec<WindowRow>, mut pred: F) -> Vec<WindowRow>
where
    F: FnMut(&WindowRow) -> bool,
{
    rows.into_iter().filter(|r| pred(r)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_ranks_offsets_frame_and_qualify_match_duckdb() {
        let vals = [100.0, 100.0, 80.0, 60.0];
        let win = evaluate_window(&vals, 1);
        assert_eq!(win[0].rank, 1);
        assert_eq!(win[1].rank, 1);
        assert_eq!(win[2].rank, 3);
        assert_eq!(win[2].dense_rank, 2);
        assert_eq!(win[1].lag_1, Some(100.0));
        assert_eq!(win[1].lead_1, Some(80.0));
        assert_eq!(win[2].rolling_sum, 180.0);
        assert_eq!(nth_value(&vals, 3), Some(80.0));
        assert_eq!(nth_value(&vals, 0), None);
        let top1 = qualify(win, |r| r.rank == 1);
        assert_eq!(top1.len(), 2);
    }
}
