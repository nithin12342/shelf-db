// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// join - the pullback equalizer path. Two column maps form a pullback over
// their common value set; the equalizer keeps exactly the pairs with one
// value. No pair is invented and NULL never equalizes.

use super::result::OpResult;
use super::table::{column, lit_eq, parse_path, FlatTable};
use crate::syntax::ast::Lit;

/// Equalize the two paths and return one output row per matched pair.
pub fn pullback(left: &str, right: &str, tables: &[FlatTable]) -> Result<OpResult, String> {
    let (left_table, left_index) = column(tables, left)?;
    let (right_table, right_index) = column(tables, right)?;
    let (left_rel, left_field) = parse_path(left)?;
    let (right_rel, right_field) = parse_path(right)?;

    let mut rows: Vec<Vec<Lit>> = Vec::new();
    for left_row in &left_table.rows {
        let left_value = &left_row[left_index];
        if matches!(left_value, Lit::Null) {
            continue;
        }
        for right_row in &right_table.rows {
            let right_value = &right_row[right_index];
            if lit_eq(left_value, right_value) {
                rows.push(vec![left_value.clone(), right_value.clone()]);
            }
        }
    }

    Ok(OpResult::new(
        vec![
            format!("{left_rel}.{left_field}"),
            format!("{right_rel}.{right_field}"),
        ],
        rows,
    ))
}
