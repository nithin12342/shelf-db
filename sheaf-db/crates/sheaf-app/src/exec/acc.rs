// Timestamp: 2026-12-06_18-10-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// acc.rs - aggregate state for the Topological Query Language (TQL) fold.
//
// AVG, SUM, MIN, MAX, COUNT, and LAST keep their measured behavior. The extra
// states add COUNT(DISTINCT x), MEDIAN, STDDEV, and QUANTILE (G06, G34).
// Every aggregate skips a NULL value, as Structured Query Language (SQL) does.

use crate::exec::cardinality::ExactCardinality;
use crate::model::{Result, Value};
use crate::tql_eval::value;
use sheaf_query::syntax::ast::AggFn;
use std::cmp::Ordering;
use std::collections::HashMap;

pub(crate) fn numeric(value: &Value, what: &str) -> Result<f64> {
    match value {
        Value::Int(v) => Ok(*v as f64),
        Value::Float(v) if v.is_finite() => Ok(*v),
        _ => Err(format!("{what} requires a finite numeric value")),
    }
}

/// The largest key that the dense bit-plane index accepts. This bound caps
/// the index at 262,144 words (2 MiB), so a key outside the range reports
/// `unsupported` instead of resizing the vector to a huge length.
const DENSE_KEY_MAX: u64 = 1 << 24;

/// Map a non-negative integer or an integral non-negative float to a dense
/// key. Both families share one u64 space, so `Int(5)` and `Float(5.0)` map to
/// the same key and compare equal, as `tql_eval::value::compare` does. Other
/// values return `None` and keep the hash bucket state. A numeric value past
/// `DENSE_KEY_MAX` returns an explicit `unsupported` error.
fn dense_key(value: &Value) -> Result<Option<u64>> {
    let candidate = match value {
        Value::Int(v) if *v >= 0 => Some(*v as u64),
        Value::Float(v) if v.is_finite() && *v >= 0.0 && v.fract() == 0.0 => Some(*v as u64),
        _ => None,
    };
    match candidate {
        Some(key) if key > DENSE_KEY_MAX => Err(format!(
            "unsupported: COUNT DISTINCT dense key {key} exceeds {DENSE_KEY_MAX}"
        )),
        Some(key) => Ok(Some(key)),
        None => Ok(None),
    }
}

/// One accumulator per aggregate emit item. SUM keeps an integer result while
/// every input is an integer, so an integer column does not become a float.
pub(crate) enum Acc {
    Avg { sum: f64, count: u64 },
    Sum { int: i64, float: f64, is_float: bool, count: u64 },
    Min(Option<Value>),
    Max(Option<Value>),
    Count(u64),
    Last(Value),
    /// Non-negative integers and integral non-negative floats use the dense
    /// bit-plane index. Other values keep the hash bucket state.
    CountDistinct {
        dense: ExactCardinality,
        buckets: HashMap<u64, Vec<Value>>,
        fallback_keys: u64,
    },
    Median(Vec<Value>),
    StdDev { count: u64, sum: f64, sum_sq: f64 },
    Quantile { q: f64, values: Vec<Value> },
}

impl Acc {
    pub(crate) fn new(function: AggFn) -> Self {
        match function {
            AggFn::Avg => Self::Avg { sum: 0.0, count: 0 },
            AggFn::Sum => Self::Sum { int: 0, float: 0.0, is_float: false, count: 0 },
            AggFn::Min => Self::Min(None),
            AggFn::Max => Self::Max(None),
            AggFn::Count => Self::Count(0),
            AggFn::Last => Self::Last(Value::Null),
            AggFn::CountDistinct => Self::CountDistinct {
                dense: ExactCardinality::new(),
                buckets: HashMap::new(),
                fallback_keys: 0,
            },
            AggFn::Median => Self::Median(Vec::new()),
            AggFn::StdDev => Self::StdDev { count: 0, sum: 0.0, sum_sq: 0.0 },
            AggFn::Quantile(q) => Self::Quantile { q, values: Vec::new() },
        }
    }

    pub(crate) fn add(&mut self, value: Value) -> Result<()> {
        if matches!(value, Value::Null) {
            if let Self::Last(slot) = self {
                *slot = Value::Null;
            }
            return Ok(());
        }
        match self {
            Self::Avg { sum, count } => {
                *sum += numeric(&value, "AVG")?;
                *count = count.checked_add(1).ok_or("AVG count overflow")?;
            }
            Self::Sum { int, float, is_float, count } => {
                *count = count.checked_add(1).ok_or("SUM count overflow")?;
                match (&value, *is_float) {
                    (Value::Int(v), false) => {
                        *int = int.checked_add(*v).ok_or("SUM integer overflow")?;
                    }
                    _ => {
                        if !*is_float {
                            *float = *int as f64;
                            *is_float = true;
                        }
                        *float += numeric(&value, "SUM")?;
                    }
                }
            }
            Self::Min(best) => {
                let replace = match best {
                    None => true,
                    Some(old) => value::compare(&value, old)? == Ordering::Less,
                };
                if replace {
                    *best = Some(value);
                }
            }
            Self::Max(best) => {
                let replace = match best {
                    None => true,
                    Some(old) => value::compare(&value, old)? == Ordering::Greater,
                };
                if replace {
                    *best = Some(value);
                }
            }
            Self::Count(count) => {
                *count = count.checked_add(1).ok_or("COUNT overflow")?;
            }
            Self::Last(slot) => *slot = value,
            Self::CountDistinct { dense, buckets, fallback_keys } => {
                if let Some(key) = dense_key(&value)? {
                    dense.insert(key);
                } else {
                    let key = value::hash(std::slice::from_ref(&value))?;
                    let bucket = buckets.entry(key).or_default();
                    if bucket
                        .iter()
                        .all(|old| value::compare(&value, old) != Ok(Ordering::Equal))
                    {
                        bucket.push(value);
                        *fallback_keys = fallback_keys
                            .checked_add(1)
                            .ok_or("COUNT DISTINCT overflow")?;
                    }
                }
            }
            Self::Median(values) => values.push(value),
            Self::StdDev { count, sum, sum_sq } => {
                let value = numeric(&value, "STDDEV")?;
                *count = count.checked_add(1).ok_or("STDDEV count overflow")?;
                *sum += value;
                *sum_sq += value * value;
            }
            Self::Quantile { values, .. } => values.push(value),
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<Value> {
        Ok(match self {
            Self::Avg { sum, count } => {
                if count == 0 {
                    Value::Null
                } else {
                    Value::Float(sum / count as f64)
                }
            }
            Self::Sum { int, float, is_float, count } => {
                if count == 0 {
                    Value::Null
                } else if is_float {
                    Value::Float(float)
                } else {
                    Value::Int(int)
                }
            }
            Self::Min(value) | Self::Max(value) => value.unwrap_or(Value::Null),
            Self::Count(count) => Value::Int(count as i64),
            Self::Last(value) => value,
            Self::CountDistinct { dense, fallback_keys, .. } => {
                let total = dense
                    .count()
                    .checked_add(fallback_keys)
                    .ok_or("COUNT DISTINCT overflow")?;
                Value::Int(i64::try_from(total).map_err(|_| "COUNT DISTINCT result exceeds i64")?)
            }
            Self::Median(values) => quantile(values, 0.5)?,
            Self::StdDev { count, sum, sum_sq } => {
                if count < 2 {
                    Value::Null
                } else {
                    let n = count as f64;
                    let variance = (sum_sq - (sum * sum) / n) / (n - 1.0);
                    Value::Float(variance.max(0.0).sqrt())
                }
            }
            Self::Quantile { q, values } => quantile(values, q)?,
        })
    }

    /// Report whether any COUNT DISTINCT value used the hash bucket fallback.
    pub fn used_fallback(&self) -> bool {
        match self {
            Self::CountDistinct { fallback_keys, .. } => *fallback_keys > 0,
            _ => false,
        }
    }

    pub(crate) fn function(&self) -> AggFn {
        match self {
            Self::Avg { .. } => AggFn::Avg,
            Self::Sum { .. } => AggFn::Sum,
            Self::Min(_) => AggFn::Min,
            Self::Max(_) => AggFn::Max,
            Self::Count(_) => AggFn::Count,
            Self::Last(_) => AggFn::Last,
            Self::CountDistinct { .. } => AggFn::CountDistinct,
            Self::Median(_) => AggFn::Median,
            Self::StdDev { .. } => AggFn::StdDev,
            Self::Quantile { q, .. } => AggFn::Quantile(*q),
        }
    }
}

/// Linear-interpolation quantile, the same definition that PostgreSQL
/// `percentile_cont` uses. The values are sorted first and the result is a
/// float even when every input is an integer.
fn quantile(mut values: Vec<Value>, q: f64) -> Result<Value> {
    if values.is_empty() {
        return Ok(Value::Null);
    }
    values.sort_by(|left, right| value::compare(left, right).unwrap_or(Ordering::Equal));
    let position = q.clamp(0.0, 1.0) * (values.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    let low = numeric(&values[lower], "QUANTILE")?;
    let high = numeric(&values[upper], "QUANTILE")?;
    Ok(Value::Float(low + (high - low) * (position - lower as f64)))
}
