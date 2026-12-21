// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/compose.rs - subquery composition, semi/anti join, set algebra, and
// write-back for G13, G14, and G55. Rows are compared by full value equality
// and the order of the left input is preserved.

use crate::model::{Row, Value};

fn row_eq(left: &Row, right: &Row) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(a, b)| match (a, b) {
            (Value::Null, Value::Null) => true,
            (Value::Int(x), Value::Float(y)) | (Value::Float(y), Value::Int(x)) => {
                (*x as f64) == *y
            }
            _ => a == b,
        })
}

/// UNION: all distinct rows from both sides in first-seen order.
pub fn union(left: &[Row], right: &[Row]) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for row in left.iter().chain(right.iter()) {
        if !out.iter().any(|existing| row_eq(existing, row)) {
            out.push(row.clone());
        }
    }
    out
}

/// INTERSECT: rows present on both sides, in left order.
pub fn intersect(left: &[Row], right: &[Row]) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for row in left {
        if right.iter().any(|other| row_eq(row, other))
            && !out.iter().any(|existing| row_eq(existing, row))
        {
            out.push(row.clone());
        }
    }
    out
}

/// EXCEPT: rows on the left with no equal row on the right, in left order.
pub fn except(left: &[Row], right: &[Row]) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for row in left {
        if !right.iter().any(|other| row_eq(row, other))
            && !out.iter().any(|existing| row_eq(existing, row))
        {
            out.push(row.clone());
        }
    }
    out
}

/// Key columns for one row projected from the key indices.
pub fn key_of(row: &Row, key_indices: &[usize]) -> Row {
    key_indices
        .iter()
        .filter_map(|index| row.get(*index).cloned())
        .collect()
}

/// Semi-join: left rows whose key exists in the right keys.
pub fn semi_join(left: &[Row], right: &[Row], key_indices: &[usize]) -> Vec<Row> {
    let keys: Vec<Row> = right.iter().map(|row| key_of(row, key_indices)).collect();
    left.iter()
        .filter(|row| {
            let key = key_of(row, key_indices);
            keys.iter().any(|candidate| row_eq(candidate, &key))
        })
        .cloned()
        .collect()
}

/// Anti-join: left rows whose key is absent from the right keys.
pub fn anti_join(left: &[Row], right: &[Row], key_indices: &[usize]) -> Vec<Row> {
    let keys: Vec<Row> = right.iter().map(|row| key_of(row, key_indices)).collect();
    left.iter()
        .filter(|row| {
            let key = key_of(row, key_indices);
            !keys.iter().any(|candidate| row_eq(candidate, &key))
        })
        .cloned()
        .collect()
}

/// Write-back for set algebra: store the result rows under a target key in
/// a map, replacing an older row with the same key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowSetStore {
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

impl RowSetStore {
    pub fn new(columns: Vec<String>, rows: Vec<Row>) -> Self {
        Self { columns, rows }
    }

    /// Replace the stored rows with the union, intersection, or difference.
    pub fn store(&mut self, rows: Vec<Row>) -> usize {
        self.rows = rows;
        self.rows.len()
    }

    pub fn union_with(&mut self, other: &[Row]) -> usize {
        self.store(union(&self.rows, other))
    }

    pub fn intersect_with(&mut self, other: &[Row]) -> usize {
        self.store(intersect(&self.rows, other))
    }

    pub fn except_with(&mut self, other: &[Row]) -> usize {
        self.store(except(&self.rows, other))
    }
}
