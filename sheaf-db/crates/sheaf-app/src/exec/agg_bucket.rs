// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/agg_bucket.rs - automatic bucket edges for G34 ($bucketAuto). The
// edges come from the input minimum and maximum, never from a constant table.

/// One automatic bucket with a lower bound (inclusive) and upper bound
/// (inclusive for the last bucket, exclusive for earlier buckets).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bucket {
    pub min: f64,
    pub max: f64,
}

/// Compute up to `count` equal-width bucket edges over the input values.
/// Fewer buckets are returned when the values hold no range or `count` is 0.
pub fn bucket_auto(values: &[f64], count: usize) -> Vec<Bucket> {
    if count == 0 || values.is_empty() {
        return Vec::new();
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for value in values.iter().copied().filter(|v| v.is_finite()) {
        if value < min {
            min = value;
        }
        if value > max {
            max = value;
        }
    }
    if !min.is_finite() || !max.is_finite() {
        return Vec::new();
    }
    if min == max {
        return vec![Bucket { min, max }];
    }
    let width = (max - min) / count as f64;
    let mut buckets = Vec::with_capacity(count);
    for index in 0..count {
        let lo = min + width * index as f64;
        let hi = if index + 1 == count { max } else { min + width * (index + 1) as f64 };
        buckets.push(Bucket { min: lo, max: hi });
    }
    buckets
}

/// Assign each input value to the bucket index. The last bucket includes its
/// upper bound. A value outside every bucket returns None.
pub fn assign_bucket(values: &[f64], buckets: &[Bucket]) -> Vec<Option<usize>> {
    values
        .iter()
        .map(|value| {
            buckets.iter().position(|bucket| {
                if bucket.max == buckets[buckets.len() - 1].max {
                    *value >= bucket.min && *value <= bucket.max
                } else {
                    *value >= bucket.min && *value < bucket.max
                }
            })
        })
        .collect()
}
