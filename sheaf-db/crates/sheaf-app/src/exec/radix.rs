// Timestamp: 2026-12-11_15-17-15 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 467515fae7a620c3f346de7e5d724a3a267a262f
//
// radix.rs - exact O(N) radix order, quantile, and bucket edges for a fixed
// 64-bit key width. The model bound is proved in QuantileStride.lean.

/// Explicit errors. No silent fallback exists in this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuantileError {
    EmptyInput,
    InvalidQuantile,
    InvalidBucketCount,
}

/// A stable radix order over a fixed set of real values.
pub struct RadixHistogram {
    values: Vec<f64>,
    order: Vec<u32>,
    scratch: Vec<u32>,
}

impl RadixHistogram {
    /// Build an unsorted index over the given values. Cost is O(N).
    pub fn from_values(values: Vec<f64>) -> Self {
        let n = values.len();
        Self {
            values,
            order: (0..n as u32).collect(),
            scratch: vec![0; n],
        }
    }

    /// Sort by a monotonic 64-bit key. Cost is eight counting passes plus one
    /// scatter pass, so O(N) for a fixed key width.
    pub fn sort(&mut self) {
        let n = self.values.len();
        if n < 2 {
            return;
        }
        for shift in [0u32, 8, 16, 24, 32, 40, 48, 56] {
            let mut counts = [0usize; 256];
            for index in &self.order {
                let key = self.values[*index as usize].total_cmp_bits();
                counts[((key >> shift) & 0xff) as usize] += 1;
            }
            let mut offsets = [0usize; 256];
            let mut running = 0usize;
            for (bucket, count) in counts.iter().enumerate() {
                offsets[bucket] = running;
                running += *count;
            }
            for index in &self.order {
                let key = self.values[*index as usize].total_cmp_bits();
                let bucket = ((key >> shift) & 0xff) as usize;
                self.scratch[offsets[bucket]] = *index;
                offsets[bucket] += 1;
            }
            std::mem::swap(&mut self.order, &mut self.scratch);
        }
    }

    /// Return the linear-interpolation quantile. Cost is O(1) after sort.
    pub fn quantile(&self, q: f64) -> Result<f64, QuantileError> {
        if self.values.is_empty() {
            return Err(QuantileError::EmptyInput);
        }
        if !q.is_finite() || q < 0.0 || q > 1.0 {
            return Err(QuantileError::InvalidQuantile);
        }
        let n = self.values.len();
        let position = q * (n - 1) as f64;
        let lower = position.floor() as usize;
        let upper = position.ceil() as usize;
        let a = self.values[self.order[lower] as usize];
        let b = self.values[self.order[upper] as usize];
        Ok(a + (b - a) * (position - lower as f64))
    }

    /// Return B-1 increasing bucket edges. Cost is O(B) after sort.
    pub fn bucket_edges(&self, buckets: usize) -> Result<Vec<f64>, QuantileError> {
        if self.values.is_empty() {
            return Err(QuantileError::EmptyInput);
        }
        if buckets < 2 {
            return Err(QuantileError::InvalidBucketCount);
        }
        let mut edges = Vec::with_capacity(buckets - 1);
        for step in 1..buckets {
            edges.push(self.quantile(step as f64 / buckets as f64)?);
        }
        Ok(edges)
    }
}

/// A private monotonic bit transform. Numeric order becomes integer order.
trait TotalKey {
    fn total_cmp_bits(self) -> u64;
}

impl TotalKey for f64 {
    fn total_cmp_bits(self) -> u64 {
        let bits = self.to_bits();
        if self.is_sign_negative() {
            !bits
        } else {
            bits ^ (1u64 << 63)
        }
    }
}
