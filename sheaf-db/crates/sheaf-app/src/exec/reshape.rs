// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/reshape.rs - PIVOT and UNPIVOT for G28 and G29 over typed rows.

use crate::model::{Row, Value};
use std::collections::BTreeMap;

fn cell_key(row: &Row, index: usize) -> String {
    row.get(index).map(|value| value.text()).unwrap_or_default()
}

/// Pivot: rows are grouped by the row-key column. Each distinct column-key
/// becomes one output column and the value column fills its cell.
pub fn pivot(
    rows: &[Row],
    row_key: usize,
    column_key: usize,
    value_index: usize,
) -> (Vec<String>, Vec<Row>) {
    let mut row_keys: Vec<String> = Vec::new();
    let mut column_keys: Vec<String> = Vec::new();
    for row in rows {
        let rk = cell_key(row, row_key);
        if !row_keys.contains(&rk) {
            row_keys.push(rk);
        }
        let ck = cell_key(row, column_key);
        if !column_keys.contains(&ck) {
            column_keys.push(ck);
        }
    }
    column_keys.sort();
    let mut cells: BTreeMap<(String, String), Value> = BTreeMap::new();
    for row in rows {
        let key = (cell_key(row, row_key), cell_key(row, column_key));
        let value = row.get(value_index).cloned().unwrap_or(Value::Null);
        cells.insert(key, value);
    }
    let mut header = vec!["row_key".to_string()];
    header.extend(column_keys.iter().cloned());
    let data = row_keys
        .iter()
        .map(|rk| {
            let mut out = vec![Value::Text(rk.clone())];
            for ck in &column_keys {
                out.push(
                    cells
                        .get(&(rk.clone(), ck.clone()))
                        .cloned()
                        .unwrap_or(Value::Null),
                );
            }
            out
        })
        .collect();
    (header, data)
}

/// Unpivot: for each row, emit one output row per named value column.
pub fn unpivot(
    columns: &[String],
    rows: &[Row],
    keep: &[usize],
    value_columns: &[usize],
) -> (Vec<String>, Vec<Row>) {
    let mut header: Vec<String> = keep
        .iter()
        .map(|index| columns.get(*index).cloned().unwrap_or_default())
        .collect();
    header.push("name".into());
    header.push("value".into());
    let mut data = Vec::new();
    for row in rows {
        for index in value_columns {
            let mut out: Row = keep.iter().filter_map(|k| row.get(*k).cloned()).collect();
            out.push(Value::Text(columns.get(*index).cloned().unwrap_or_default()));
            out.push(row.get(*index).cloned().unwrap_or(Value::Null));
            data.push(out);
        }
    }
    (header, data)
}
