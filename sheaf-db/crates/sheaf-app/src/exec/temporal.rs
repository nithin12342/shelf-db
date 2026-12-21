// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/temporal.rs - as-of join, bounded window join, and gap fill for G35,
// G36, and G37. Timestamps are integer ticks in strictly sorted order.

/// As-of join: for each left (time, label), return the right label with the
/// greatest right time <= left time. Pairs are (left index, right label).
pub fn asof_join(
    left: &[(i64, String)],
    right: &[(i64, String)],
) -> Vec<(usize, Option<String>)> {
    let mut sorted: Vec<(i64, String)> = right.to_vec();
    sorted.sort_by_key(|(time, _)| *time);
    left.iter()
        .enumerate()
        .map(|(index, (time, _))| {
            let found = sorted
                .iter()
                .rev()
                .find(|(right_time, _)| *right_time <= *time)
                .map(|(_, label)| label.clone());
            (index, found)
        })
        .collect()
}

/// Window join: return every (left index, right index) pair whose times are
/// within the inclusive distance `bound` ticks.
pub fn window_join(
    left: &[(i64, String)],
    right: &[(i64, String)],
    bound: i64,
) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (left_index, (left_time, _)) in left.iter().enumerate() {
        for (right_index, (right_time, _)) in right.iter().enumerate() {
            if (*left_time - *right_time).abs() <= bound {
                pairs.push((left_index, right_index));
            }
        }
    }
    pairs
}

/// Gap fill: emit one row for every tick from start to end inclusive. A
/// missing tick takes the last observed value when `locf` is true, otherwise
/// None. When `interpolate` is true, interior missing values use linear
/// interpolation between the neighbouring observed ticks.
pub fn gap_fill(
    observed: &[(i64, f64)],
    start: i64,
    end: i64,
    step: i64,
    locf: bool,
    interpolate: bool,
) -> Result<Vec<(i64, Option<f64>)>, String> {
    if step <= 0 {
        return Err(format!("gap fill step must be positive, got {step}"));
    }
    if start > end {
        return Ok(Vec::new());
    }
    let mut sorted = observed.to_vec();
    sorted.sort_by_key(|(time, _)| *time);
    let mut out = Vec::new();
    let mut cursor = start;
    while cursor <= end {
        let exact = sorted.iter().find(|(time, _)| *time == cursor).map(|(_, v)| *v);
        let value = if exact.is_some() {
            exact
        } else if interpolate {
            let before = sorted.iter().rev().find(|(time, _)| *time < cursor);
            let after = sorted.iter().find(|(time, _)| *time > cursor);
            match (before, after) {
                (Some((t0, v0)), Some((t1, v1))) => {
                    let ratio = (cursor - t0) as f64 / (t1 - t0) as f64;
                    Some(v0 + (v1 - v0) * ratio)
                }
                _ => None,
            }
        } else {
            None
        };
        let value = if value.is_some() || !locf {
            value
        } else {
            sorted
                .iter()
                .rev()
                .find(|(time, _)| *time <= cursor)
                .map(|(_, v)| *v)
        };
        out.push((cursor, value));
        cursor += step;
    }
    Ok(out)
}

/// Chronological order for out-of-order ingestion (G58): stable sort by the
/// timestamp column keeps equal timestamps in insertion order.
pub fn chronological_order(timestamps: &[i64]) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..timestamps.len()).collect();
    indices.sort_by_key(|index| timestamps[*index]);
    indices
}
