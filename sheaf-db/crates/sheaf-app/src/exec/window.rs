// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/window.rs - window functions and frames for G05, G25, G26, G27, G38.
// Every function reads ordered input values and returns one value per input
// row. A window frame never reads past the requested range.

/// ROW_NUMBER over input order: 1, 2, 3, ...
pub fn row_number(count: usize) -> Vec<usize> {
    (1..=count).collect()
}

/// RANK in descending value order. Ties share the smallest rank.
pub fn rank_desc(values: &[f64]) -> Vec<usize> {
    values
        .iter()
        .map(|value| 1 + values.iter().filter(|other| *other > value).count())
        .collect()
}

/// LAG with an explicit default. None means NULL.
pub fn lag(values: &[f64], offset: usize, default: Option<f64>) -> Vec<Option<f64>> {
    (0..values.len())
        .map(|index| {
            if index >= offset {
                Some(values[index - offset])
            } else {
                default
            }
        })
        .collect()
}

/// LEAD with an explicit default. None means NULL.
pub fn lead(values: &[f64], offset: usize, default: Option<f64>) -> Vec<Option<f64>> {
    (0..values.len())
        .map(|index| {
            if index + offset < values.len() {
                Some(values[index + offset])
            } else {
                default
            }
        })
        .collect()
}

/// Trailing moving average over the last `window` rows including the current
/// row. The first rows use the rows available so far.
pub fn moving_avg(values: &[f64], window: usize) -> Vec<f64> {
    if window == 0 {
        return vec![f64::NAN; values.len()];
    }
    values
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let start = (index + 1).saturating_sub(window);
            let slice = &values[start..=index];
            slice.iter().sum::<f64>() / slice.len() as f64
        })
        .collect()
}

/// Trailing moving population standard deviation over the same frame.
pub fn moving_dev(values: &[f64], window: usize) -> Vec<f64> {
    if window == 0 {
        return vec![f64::NAN; values.len()];
    }
    values
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let start = (index + 1).saturating_sub(window);
            let slice = &values[start..=index];
            let mean = slice.iter().sum::<f64>() / slice.len() as f64;
            (slice.iter().map(|value| (value - mean).powi(2)).sum::<f64>()
                / slice.len() as f64)
                .sqrt()
        })
        .collect()
}

/// State-change flag per row: true when the state differs from the prior row.
/// The first row is always false because it has no prior state.
pub fn state_changes(states: &[String]) -> Vec<bool> {
    (0..states.len())
        .map(|index| {
            if index == 0 {
                false
            } else {
                states[index] != states[index - 1]
            }
        })
        .collect()
}

/// Derivative over ordered rows: value[i] - value[i-1], with 0.0 for row 0.
pub fn derivative(values: &[f64]) -> Vec<f64> {
    (0..values.len())
        .map(|index| {
            if index == 0 {
                0.0
            } else {
                values[index] - values[index - 1]
            }
        })
        .collect()
}

/// QUALIFY: keep rows whose post-window predicate holds.
pub fn qualify<T>(rows: &[T], predicate: impl Fn(usize, &T) -> bool) -> Vec<T>
where
    T: Clone,
{
    rows.iter()
        .enumerate()
        .filter(|(index, row)| predicate(*index, row))
        .map(|(_, row)| row.clone())
        .collect()
}
