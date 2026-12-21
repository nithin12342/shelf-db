// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/projection.rs - wildcard projection, EXCLUDE, and REPLACE for G44.
// A wildcard keeps every declared column; EXCLUDE removes named columns;
// REPLACE overwrites one column with a computed value.

use crate::model::{Row, Value};

/// Keep all columns except those named in `exclude`. The output keeps the
/// declared column order.
pub fn exclude_columns(
    columns: &[String],
    rows: &[Row],
    exclude: &[&str],
) -> (Vec<String>, Vec<Row>) {
    let keep: Vec<usize> = columns
        .iter()
        .enumerate()
        .filter(|(_, name)| !exclude.contains(&name.as_str()))
        .map(|(index, _)| index)
        .collect();
    let names = keep.iter().map(|index| columns[*index].clone()).collect();
    let data = rows
        .iter()
        .map(|row| keep.iter().filter_map(|index| row.get(*index).cloned()).collect())
        .collect();
    (names, data)
}

/// Replace one column by the value computed from each source row.
pub fn replace_column(
    columns: &[String],
    rows: &[Row],
    column: &str,
    compute: impl Fn(&Row) -> Value,
) -> Result<(Vec<String>, Vec<Row>), String> {
    let index = columns
        .iter()
        .position(|name| name == column)
        .ok_or_else(|| format!("REPLACE column not found: {column}"))?;
    let data = rows
        .iter()
        .map(|row| {
            let mut next = row.clone();
            let value = compute(row);
            if index < next.len() {
                next[index] = value;
            } else {
                next.push(value);
            }
            next
        })
        .collect();
    Ok((columns.to_vec(), data))
}

/// Project the listed output columns in the requested order.
pub fn project_columns(
    columns: &[String],
    rows: &[Row],
    select: &[&str],
) -> Result<(Vec<String>, Vec<Row>), String> {
    let indices: Result<Vec<usize>, String> = select
        .iter()
        .map(|wanted| {
            columns
                .iter()
                .position(|name| name == wanted)
                .ok_or_else(|| format!("projection column not found: {wanted}"))
        })
        .collect();
    let indices = indices?;
    let names = select.iter().map(|name| (*name).to_owned()).collect();
    let data = rows
        .iter()
        .map(|row| indices.iter().filter_map(|index| row.get(*index).cloned()).collect())
        .collect();
    Ok((names, data))
}
