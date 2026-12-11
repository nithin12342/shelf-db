// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// table - flat-table adapter for topological TQL operators. It reads the
// DEFINE CELL and INSERT CELL statements that the executor already parses.
// Every row keeps the declared field order, so a column lookup is a single
// index read and no operator depends on text order inside a DISCRETE map.

use crate::syntax::ast::{Lit, Stmt};
use std::collections::HashMap;

/// One declared relation loaded from a cell type and its inserted cells.
#[derive(Clone, Debug, PartialEq)]
pub struct FlatTable {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Lit>>,
}

/// Build flat tables from the data prefix of one program.
pub fn extract(stmts: &[Stmt]) -> Result<Vec<FlatTable>, String> {
    let mut fields: HashMap<String, Vec<String>> = HashMap::new();
    let mut tables: Vec<FlatTable> = Vec::new();
    for stmt in stmts {
        match stmt {
            Stmt::DefineCell(d) => {
                fields.insert(d.name.clone(), d.discrete_fields.clone());
            }
            Stmt::InsertCell(c) => {
                let declared = fields.get(&c.type_name).ok_or_else(|| {
                    format!("INSERT CELL names undeclared type '{}'", c.type_name)
                })?;
                let mut row = Vec::with_capacity(declared.len());
                for name in declared {
                    let value = c
                        .discrete
                        .iter()
                        .find(|(field, _)| field == name)
                        .map(|(_, lit)| lit.clone())
                        .unwrap_or(Lit::Null);
                    row.push(value);
                }
                if let Some(table) = tables.iter_mut().find(|t| t.name == c.type_name) {
                    table.rows.push(row);
                } else {
                    tables.push(FlatTable {
                        name: c.type_name.clone(),
                        columns: declared.clone(),
                        rows: vec![row],
                    });
                }
            }
            _ => {}
        }
    }
    Ok(tables)
}

/// Split `relation.field`. A bare name or a three-part path is rejected.
pub fn parse_path(path: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(format!("operand '{path}' needs relation.field form"));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Find a table by relation name. Matching ignores letter case.
pub fn find<'a>(tables: &'a [FlatTable], name: &str) -> Result<&'a FlatTable, String> {
    tables
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("unknown relation '{name}'"))
}

/// Find the position of one declared field.
pub fn column_index(table: &FlatTable, field: &str) -> Result<usize, String> {
    table
        .columns
        .iter()
        .position(|name| name == field)
        .ok_or_else(|| format!("unknown field '{field}' on relation '{}'", table.name))
}

/// Resolve a `relation.field` operand to its table and column position.
pub fn column<'a>(tables: &'a [FlatTable], path: &str) -> Result<(&'a FlatTable, usize), String> {
    let (relation, field) = parse_path(path)?;
    let table = find(tables, &relation)?;
    let index = column_index(table, &field)?;
    Ok((table, index))
}

/// Read an integer value. Integral floats are accepted; text and NULL are not.
pub fn lit_int(lit: &Lit) -> Option<i64> {
    match lit {
        Lit::Int(v) => Some(*v),
        Lit::Float(v) if v.is_finite() && v.fract() == 0.0 => Some(*v as i64),
        _ => None,
    }
}

/// Equality used by the equalizer and the cocycle check. NULL agrees with
/// NULL only, and different numeric representations of one number agree.
pub fn lit_eq(left: &Lit, right: &Lit) -> bool {
    match (left, right) {
        (Lit::Null, Lit::Null) => true,
        (Lit::Bool(a), Lit::Bool(b)) => a == b,
        (Lit::Str(a), Lit::Str(b)) => a == b,
        (Lit::Int(_) | Lit::Float(_), Lit::Int(_) | Lit::Float(_)) => {
            match (lit_int(left), lit_int(right)) {
                (Some(a), Some(b)) => a == b,
                _ => match (as_f64(left), as_f64(right)) {
                    (Some(a), Some(b)) => a == b,
                    _ => false,
                },
            }
        }
        _ => false,
    }
}

fn as_f64(lit: &Lit) -> Option<f64> {
    match lit {
        Lit::Int(v) => Some(*v as f64),
        Lit::Float(v) if v.is_finite() => Some(*v),
        _ => None,
    }
}
