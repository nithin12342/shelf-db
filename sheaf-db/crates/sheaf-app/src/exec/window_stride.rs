// Timestamp: 2026-12-11_15-17-15 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 467515fae7a620c3f346de7e5d724a3a267a262f
//
// window_stride.rs - monotonic time bucket accumulation with one push and at
// most one flush per row. The model bound is proved in QuantileStride.lean.

/// Explicit errors. No silent fallback exists in this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrideError {
    ZeroStride,
    NonMonotonicTimestamp,
    TimestampBeforeOrigin,
}

/// One finished time bucket.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowValue {
    pub start: u64,
    pub end: u64,
    pub count: u64,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
}

/// Accumulator over timestamps that never move backward.
pub struct MonotonicWindowStride {
    origin: u64,
    stride: u64,
    last_ts: Option<u64>,
    current: Option<(u64, u64, f64, f64, f64, f64)>,
}

impl MonotonicWindowStride {
    /// Create an accumulator. A zero stride is an explicit error.
    pub fn new(origin: u64, stride: u64) -> Result<Self, StrideError> {
        if stride == 0 {
            return Err(StrideError::ZeroStride);
        }
        Ok(Self {
            origin,
            stride,
            last_ts: None,
            current: None,
        })
    }

    /// Push one point. Return one finished bucket when the bucket changes.
    pub fn push(&mut self, ts: u64, value: f64) -> Result<Option<WindowValue>, StrideError> {
        if let Some(last) = self.last_ts {
            if ts < last {
                return Err(StrideError::NonMonotonicTimestamp);
            }
        }
        self.last_ts = Some(ts);
        if ts < self.origin {
            return Err(StrideError::TimestampBeforeOrigin);
        }
        let bucket = (ts - self.origin) / self.stride;
        let emitted = match self.current {
            Some((index, _, _, _, _, _)) if index != bucket => Some(self.flush()?),
            _ => None,
        };
        match &mut self.current {
            Some((_, count, _, sum, min, max)) => {
                *count += 1;
                *sum += value;
                *min = min.min(value);
                *max = max.max(value);
            }
            None => {
                self.current = Some((bucket, 1, value, value, value, value));
            }
        }
        Ok(emitted)
    }

    /// Finish the last bucket, if any.
    pub fn finish(mut self) -> Result<Option<WindowValue>, StrideError> {
        match self.current {
            Some(_) => Ok(Some(self.flush()?)),
            None => Ok(None),
        }
    }

    fn flush(&mut self) -> Result<WindowValue, StrideError> {
        let (index, count, first, sum, min, max) = self
            .current
            .take()
            .ok_or(StrideError::NonMonotonicTimestamp)?;
        let start = self.origin + index * self.stride;
        Ok(WindowValue {
            start,
            end: start + self.stride,
            count,
            sum,
            min: min.min(first),
            max: max.max(first),
        })
    }
}
