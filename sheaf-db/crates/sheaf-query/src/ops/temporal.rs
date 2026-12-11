// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// temporal - sampling and as-of operators over monotonic integer ids. The id
// column of each declared relation is the monotonic time. A bucket samples
// the first id in each interval; LATEST keeps the greatest id per key; ASOF
// JOIN keeps the greatest right id not later than each left id.

use super::result::OpResult;
use super::table::{column, column_index, lit_eq, lit_int, FlatTable};
use crate::syntax::ast::Lit;
use std::collections::{BTreeMap, HashMap};

/// One row per interval bucket, holding the smallest id in that bucket.
pub fn sample(interval: i64, tables: &[FlatTable]) -> Result<OpResult, String> {
    if interval < 1 {
        return Err(format!("SAMPLE BY interval {interval} must be a positive integer"));
    }
    let mut rows: Vec<Vec<Lit>> = Vec::new();
    for table in tables {
        let time = column_index(table, "id")?;
        let mut buckets: BTreeMap<i64, i64> = BTreeMap::new();
        for (index, row) in table.rows.iter().enumerate() {
            let id = lit_int(&row[time])
                .ok_or_else(|| format!("relation '{}' row {index} has no integer id", table.name))?;
            let bucket = id.div_euclid(interval);
            buckets.entry(bucket).and_modify(|v| *v = (*v).min(id)).or_insert(id);
        }
        for (bucket, id) in buckets {
            rows.push(vec![
                Lit::Str(table.name.clone()),
                Lit::Int(bucket),
                Lit::Int(id),
            ]);
        }
    }
    if rows.is_empty() {
        return Err("SAMPLE BY found no monotonic rows".into());
    }
    Ok(OpResult::new(
        vec!["relation".into(), "bucket".into(), "id".into()],
        rows,
    ))
}

fn key_of(lit: &Lit) -> String {
    match lit {
        Lit::Int(v) => format!("i:{v}"),
        Lit::Float(v) if v.is_finite() && v.fract() == 0.0 => format!("i:{}", *v as i64),
        Lit::Float(v) => format!("f:{}", v.to_bits()),
        Lit::Str(v) => format!("s:{v}"),
        Lit::Bool(v) => format!("b:{v}"),
        Lit::Null => "n".into(),
    }
}

/// The row with the greatest id for each distinct value of one key column.
pub fn latest(key: &str, tables: &[FlatTable]) -> Result<OpResult, String> {
    let (table, key_index) = column(tables, key)?;
    let time = column_index(table, "id")?;
    let mut best: HashMap<String, (Lit, i64)> = HashMap::new();
    for (index, row) in table.rows.iter().enumerate() {
        let id = lit_int(&row[time])
            .ok_or_else(|| format!("relation '{}' row {index} has no integer id", table.name))?;
        let value = &row[key_index];
        let slot = best.entry(key_of(value)).or_insert_with(|| (value.clone(), id));
        if id > slot.1 {
            *slot = (value.clone(), id);
        }
    }
    let mut rows: Vec<Vec<Lit>> = best
        .into_values()
        .map(|(value, id)| vec![value, Lit::Int(id)])
        .collect();
    rows.sort_by(|a, b| key_of(&a[0]).cmp(&key_of(&b[0])));
    if rows.is_empty() {
        return Err(format!("LATEST ON '{key}' has no rows"));
    }
    Ok(OpResult::new(vec!["key".into(), "latest_id".into()], rows))
}

/// For each left row, keep the greatest right id whose key agrees and whose
/// id is not later than the left id. No row is synthesized for a miss.
pub fn asof_join(left: &str, right: &str, tables: &[FlatTable]) -> Result<OpResult, String> {
    let (left_table, left_index) = column(tables, left)?;
    let (right_table, right_index) = column(tables, right)?;
    let left_time = column_index(left_table, "id")?;
    let right_time = column_index(right_table, "id")?;

    let mut rows: Vec<Vec<Lit>> = Vec::new();
    for (left_row_no, left_row) in left_table.rows.iter().enumerate() {
        let left_id = lit_int(&left_row[left_time])
            .ok_or_else(|| format!("left row {left_row_no} has no integer id"))?;
        let key = &left_row[left_index];
        if matches!(key, Lit::Null) {
            continue;
        }
        let mut chosen: Option<i64> = None;
        for (right_row_no, right_row) in right_table.rows.iter().enumerate() {
            let right_id = lit_int(&right_row[right_time])
                .ok_or_else(|| format!("right row {right_row_no} has no integer id"))?;
            if right_id <= left_id && lit_eq(key, &right_row[right_index]) {
                chosen = Some(chosen.map_or(right_id, |best: i64| best.max(right_id)));
            }
        }
        if let Some(right_id) = chosen {
            rows.push(vec![Lit::Int(left_id), key.clone(), Lit::Int(right_id)]);
        }
    }
    if rows.is_empty() {
        return Err(format!(
            "ASOF JOIN '{left}' WITH '{right}' has no matching monotonic pair"
        ));
    }
    Ok(OpResult::new(
        vec!["left_id".into(), "key".into(), "right_id".into()],
        rows,
    ))
}
