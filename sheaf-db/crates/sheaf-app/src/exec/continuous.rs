// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/continuous.rs - continuous aggregate and rollup job for G53. One
// rollup bucket holds the count and sum of its window; a new run replaces
// only the buckets that the new rows touch and keeps an explicit state.

use std::collections::BTreeMap;

/// One materialized rollup bucket.
#[derive(Clone, Debug, PartialEq)]
pub struct RollupBucket {
    pub window_start: i64,
    pub count: u64,
    pub sum: f64,
}

/// Materialized rollup store keyed by bucket start.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContinuousRollup {
    pub step: i64,
    pub buckets: BTreeMap<i64, RollupBucket>,
    pub last_processed: Option<i64>,
}

impl ContinuousRollup {
    pub fn new(step: i64) -> Result<Self, String> {
        if step <= 0 {
            return Err(format!("rollup step must be positive, got {step}"));
        }
        Ok(Self { step, buckets: BTreeMap::new(), last_processed: None })
    }

    /// Incorporate every row with timestamp greater than last_processed.
    /// Return the number of rows folded into the rollup.
    pub fn refresh(&mut self, rows: &[(i64, f64)]) -> usize {
        let mut folded = 0usize;
        let mut ordered: Vec<(i64, f64)> = rows.to_vec();
        ordered.sort_by_key(|(time, _)| *time);
        for (time, value) in ordered {
            if self.last_processed.map_or(false, |last| time <= last) {
                continue;
            }
            let start = time - time.rem_euclid(self.step);
            let bucket = self.buckets.entry(start).or_insert(RollupBucket {
                window_start: start,
                count: 0,
                sum: 0.0,
            });
            bucket.count += 1;
            bucket.sum += value;
            self.last_processed = Some(time);
            folded += 1;
        }
        folded
    }

    /// Read the rollup at one window start.
    pub fn read(&self, window_start: i64) -> Option<&RollupBucket> {
        self.buckets.get(&window_start)
    }
}
