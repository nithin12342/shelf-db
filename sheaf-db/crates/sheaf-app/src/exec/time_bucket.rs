// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/time_bucket.rs - named on-the-fly time bucket for G11 (xbar,
// DATE_BIN). Each timestamp maps to the start of its fixed-width bucket.

/// Floor the timestamp to the start of its bucket of width `step`. A step of
/// zero or less returns the input unchanged with no bucket.
pub fn time_bucket(timestamp: i64, step: i64) -> Option<i64> {
    if step <= 0 {
        return None;
    }
    let remainder = timestamp.rem_euclid(step);
    Some(timestamp - remainder)
}

/// Bucket label `<floor>/<step>` for one timestamp.
pub fn bucket_label(timestamp: i64, step: i64) -> String {
    match time_bucket(timestamp, step) {
        Some(floor) => format!("{floor}/{step}"),
        None => format!("{timestamp}/invalid"), // explicit named invalid step
    }
}

/// Map a column of timestamps to bucket starts.
pub fn bucket_column(timestamps: &[i64], step: i64) -> Result<Vec<i64>, String> {
    if step <= 0 {
        return Err(format!("time bucket step must be positive, got {step}"));
    }
    timestamps.iter().map(|ts| time_bucket(*ts, step).ok_or_else(|| "step".into())).collect()
}
