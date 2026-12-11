// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// glue - local cocycle check for two named sections. A section is one column
// of a declared relation. The two sections restrict to a shared base at the
// integer id of each row. Agreement is value equality on that overlap.

use super::result::OpResult;
use super::table::{column, column_index, lit_eq, lit_int, FlatTable};
use crate::syntax::ast::Lit;
use std::collections::HashMap;

/// Compare two sections on their shared ids and label each overlap.
pub fn check(a: &str, b: &str, tables: &[FlatTable]) -> Result<OpResult, String> {
    let (left, left_index) = column(tables, a)?;
    let (right, right_index) = column(tables, b)?;
    let left_key = column_index(left, "id")?;
    let right_key = column_index(right, "id")?;

    let mut right_values: HashMap<i64, Lit> = HashMap::new();
    for (index, row) in right.rows.iter().enumerate() {
        let key = lit_int(&row[right_key])
            .ok_or_else(|| format!("section '{b}' row {index} has no integer id"))?;
        if right_values.insert(key, row[right_index].clone()).is_some() {
            return Err(format!("section '{b}' has duplicate id {key}"));
        }
    }

    let mut rows: Vec<Vec<Lit>> = Vec::new();
    for (index, row) in left.rows.iter().enumerate() {
        let key = lit_int(&row[left_key])
            .ok_or_else(|| format!("section '{a}' row {index} has no integer id"))?;
        if let Some(other) = right_values.get(&key) {
            let agree = lit_eq(&row[left_index], other);
            let label = if agree { "AGREE" } else { "NON_AGREEMENT" };
            rows.push(vec![
                Lit::Int(key),
                row[left_index].clone(),
                other.clone(),
                Lit::Str(label.into()),
            ]);
        }
    }

    if rows.is_empty() {
        return Err(format!(
            "GLUE SECTIONS '{a}' WITH '{b}' has no shared id: the local cocycle check has no common base"
        ));
    }

    Ok(OpResult::new(
        vec!["id".into(), "a".into(), "b".into(), "agreement".into()],
        rows,
    ))
}
