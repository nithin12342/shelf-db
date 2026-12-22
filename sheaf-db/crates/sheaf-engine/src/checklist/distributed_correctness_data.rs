// Timestamp: 2026-12-21_13-14-30 +05:30
// Request idempotency, bounded ring backpressure, and two-phase aggregation.

use std::collections::{HashMap, VecDeque};

// ---------------------------------------------------------------------------
// 9. Request idempotency
// ---------------------------------------------------------------------------

/// The outcome of an idempotent apply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// The request ran now. The result is new.
    Applied { result: String },
    /// The request ran before. The result is the original result.
    AlreadyApplied { result: String },
}

/// A request-id table that applies each request once.
#[derive(Clone, Debug, Default)]
pub struct IdempotencyTable {
    results: HashMap<u64, String>,
}

impl IdempotencyTable {
    /// Create an empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply a request once. A replay returns the original result.
    pub fn apply(&mut self, request_id: u64, result: String) -> ApplyOutcome {
        if let Some(previous) = self.results.get(&request_id) {
            return ApplyOutcome::AlreadyApplied { result: previous.clone() };
        }
        self.results.insert(request_id, result.clone());
        ApplyOutcome::Applied { result }
    }

    /// Return the stored result for a request.
    pub fn result(&self, request_id: u64) -> Option<&str> {
        self.results.get(&request_id).map(String::as_str)
    }
}

// ---------------------------------------------------------------------------
// 10. Bounded ring backpressure
// ---------------------------------------------------------------------------

/// A named ring error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RingError {
    /// The ring holds its capacity. The item was not accepted.
    Full { capacity: usize },
}

/// A bounded first-in first-out ring. A full ring rejects the item and keeps it.
#[derive(Clone, Debug)]
pub struct BoundedRing<T> {
    capacity: usize,
    items: VecDeque<T>,
}

impl<T> BoundedRing<T> {
    /// Create a ring with the given capacity.
    pub fn new(capacity: usize) -> Self {
        BoundedRing { capacity, items: VecDeque::new() }
    }

    /// Push an item. A full ring returns the item and a named error.
    pub fn push(&mut self, item: T) -> Result<(), (T, RingError)> {
        if self.items.len() >= self.capacity {
            return Err((item, RingError::Full { capacity: self.capacity }));
        }
        self.items.push_back(item);
        Ok(())
    }

    /// Pop the oldest item.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// Return the number of stored items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Return true when the ring is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

// ---------------------------------------------------------------------------
// 11. Query pushdown and two-phase aggregation
// ---------------------------------------------------------------------------

/// The aggregate to compute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AggregateKind {
    Count,
    Sum,
}

/// One aggregate over one column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AggregateSpec {
    pub column: usize,
    pub kind: AggregateKind,
}

/// A partial aggregate from one shard.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PartialAggregate {
    pub count: u64,
    pub sum: f64,
}

/// Named aggregation errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AggregateError {
    /// A row is shorter than the requested column.
    MissingColumn { row: usize, column: usize },
    /// A cell is not a number.
    BadNumber { row: usize, column: usize, text: String },
    /// The shard count is zero.
    NoShards,
}

impl AggregateError {
    /// Return the stable cause name for this error.
    pub fn cause(&self) -> &'static str {
        match self {
            AggregateError::MissingColumn { .. } => "aggregate missing column",
            AggregateError::BadNumber { .. } => "aggregate bad number",
            AggregateError::NoShards => "aggregate has no shards",
        }
    }
}

/// Compute a partial aggregate for one shard.
pub fn partial_aggregate(rows: &[Vec<String>], spec: AggregateSpec) -> Result<PartialAggregate, AggregateError> {
    let mut out = PartialAggregate::default();
    for (index, row) in rows.iter().enumerate() {
        let cell = row.get(spec.column).ok_or(AggregateError::MissingColumn {
            row: index,
            column: spec.column,
        })?;
        out.count += 1;
        if spec.kind == AggregateKind::Sum {
            let value: f64 = cell.trim().parse().map_err(|_| AggregateError::BadNumber {
                row: index,
                column: spec.column,
                text: cell.clone(),
            })?;
            out.sum += value;
        }
    }
    Ok(out)
}

/// Merge partial aggregates from all shards.
pub fn merge_partials(parts: &[PartialAggregate]) -> PartialAggregate {
    let mut out = PartialAggregate::default();
    for part in parts {
        out.count += part.count;
        out.sum += part.sum;
    }
    out
}

/// Compute the aggregate over all rows on one node.
pub fn central_aggregate(rows: &[Vec<String>], spec: AggregateSpec) -> Result<PartialAggregate, AggregateError> {
    partial_aggregate(rows, spec)
}

/// Split rows into shards by row index.
pub fn shard_rows(rows: &[Vec<String>], shards: usize) -> Vec<Vec<Vec<String>>> {
    let mut out = vec![Vec::new(); shards];
    if shards == 0 {
        return out;
    }
    for (index, row) in rows.iter().enumerate() {
        out[index % shards].push(row.clone());
    }
    out
}

/// Filter rows before they leave the shard.
pub fn pushdown_filter<F>(rows: &[Vec<String>], predicate: F) -> Vec<Vec<String>>
where
    F: Fn(&[String]) -> bool,
{
    rows.iter().filter(|row| predicate(row)).cloned().collect()
}

/// Run the two-phase aggregation: partial on each shard, then merge.
pub fn distributed_aggregate(
    rows: &[Vec<String>],
    shards: usize,
    spec: AggregateSpec,
) -> Result<PartialAggregate, AggregateError> {
    if shards == 0 {
        return Err(AggregateError::NoShards);
    }
    let mut parts = Vec::new();
    for shard in shard_rows(rows, shards) {
        parts.push(partial_aggregate(&shard, spec)?);
    }
    Ok(merge_partials(&parts))
}
