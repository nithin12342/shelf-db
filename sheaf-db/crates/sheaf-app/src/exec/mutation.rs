// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/mutation.rs - row UPDATE, DELETE, MERGE/upsert, and label morphs for
// G45, G46, G47, and G49. Each function returns a new row set and the count
// of changed rows.

use crate::model::{Row, Value};

/// Result of one mutation with the affected row count.
#[derive(Clone, Debug, PartialEq)]
pub struct MutationOutcome {
    pub rows: Vec<Row>,
    pub affected: usize,
}

/// UPDATE: for each row whose predicate holds, set one column to a computed
/// value.
pub fn update_rows(
    columns: &[String],
    rows: &[Row],
    column: &str,
    predicate: impl Fn(&Row) -> bool,
    compute: impl Fn(&Row) -> Value,
) -> Result<MutationOutcome, String> {
    let index = columns
        .iter()
        .position(|name| name == column)
        .ok_or_else(|| format!("UPDATE column not found: {column}"))?;
    let mut affected = 0usize;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        if predicate(row) {
            let mut next = row.clone();
            let value = compute(row);
            if index < next.len() {
                next[index] = value;
            } else {
                next.push(value);
            }
            out.push(next);
            affected += 1;
        } else {
            out.push(row.clone());
        }
    }
    Ok(MutationOutcome { rows: out, affected })
}

/// DELETE: remove every row whose predicate holds.
pub fn delete_rows(rows: &[Row], predicate: impl Fn(&Row) -> bool) -> MutationOutcome {
    let mut kept = Vec::new();
    let mut removed = 0usize;
    for row in rows {
        if predicate(row) {
            removed += 1;
        } else {
            kept.push(row.clone());
        }
    }
    MutationOutcome { rows: kept, affected: removed }
}

/// MERGE / upsert: merge incoming rows into existing rows on a key column.
/// An existing key replaces the old row; a new key appends the incoming row.
pub fn merge_rows(
    columns: &[String],
    existing: &[Row],
    incoming: &[Row],
    key_column: &str,
) -> Result<MutationOutcome, String> {
    let index = columns
        .iter()
        .position(|name| name == key_column)
        .ok_or_else(|| format!("MERGE key column not found: {key_column}"))?;
    let mut out = existing.to_vec();
    let mut affected = 0usize;
    for row in incoming {
        let key = row.get(index);
        if let Some(position) = out.iter().position(|existing_row| existing_row.get(index) == key) {
            let mut merged = out[position].clone();
            for (column, value) in row.iter().enumerate() {
                if column == index {
                    continue;
                }
                if column < merged.len() {
                    merged[column] = value.clone();
                } else {
                    merged.push(value.clone());
                }
            }
            out[position] = merged;
        } else {
            out.push(row.clone());
        }
        affected += 1;
    }
    Ok(MutationOutcome { rows: out, affected })
}

/// Label morph: add a label to one row and remove another.
pub fn set_label(
    rows: &[Row],
    labels: &mut Vec<Vec<String>>,
    row_index: usize,
    label: &str,
) -> Result<(), String> {
    if row_index >= rows.len() || row_index >= labels.len() {
        return Err(format!("label row {row_index} is absent"));
    }
    if !labels[row_index].iter().any(|existing| existing == label) {
        labels[row_index].push(label.to_owned());
    }
    Ok(())
}

/// Remove a label from one row when present.
pub fn remove_label(
    rows: &[Row],
    labels: &mut [Vec<String>],
    row_index: usize,
    label: &str,
) -> Result<bool, String> {
    if row_index >= rows.len() || row_index >= labels.len() {
        return Err(format!("label row {row_index} is absent"));
    }
    let before = labels[row_index].len();
    labels[row_index].retain(|existing| existing != label);
    Ok(labels[row_index].len() != before)
}
