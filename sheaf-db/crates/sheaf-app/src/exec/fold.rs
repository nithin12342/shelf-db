// Timestamp: 2026-12-06_18-30-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// fold.rs - the GROUP BY aggregate path of the Topological Query Language
// (TQL) executor.
//
// The fold groups matched sections by key, folds each aggregate, applies
// HAVING to the finished group row, and emits the group key, the aggregate
// values, and scalar expressions (G04, G06, G34).
//
// A group row is the group key plus one finished aggregate column per
// aggregate emit item. HAVING reads that row, so `HAVING COUNT(x) > 3` reads
// the finished COUNT column. A NULL passes no filter, as Structured Query
// Language (SQL) does.

use std::collections::HashMap;
use std::time::Instant;

use sheaf_query::syntax::ast;

use crate::exec::acc::Acc;
use crate::exec::expr_map;
use crate::model::{ExecutionStats, Expr, QueryOutput, Result, Row, Value};
use crate::topological::{column, layout, values, Local};

/// Fold matched sections into groups. The harmonic solve is not executed
/// because no emitted column reads its energy or solved stalk.
pub(crate) fn aggregate(
    local: &Local<'_>,
    query: &ast::Query,
    emitted: &[&ast::EmitItem],
    filter: Option<&Expr>,
    having: Option<&Expr>,
    mut out: QueryOutput,
    start: Instant,
) -> Result<QueryOutput> {
    let specs = aggregate_specs(query);
    let mut groups: Vec<(Vec<Value>, Vec<Acc>)> = Vec::new();
    let mut lookup: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut output_bytes = 0usize;
    let columns = layout(local, query)?;
    for id in &local.order {
        let h = local.cells.get(id).ok_or("missing local cell")?;
        if h.typ != query.hyper_type {
            continue;
        }
        out.stats.scanned_rows += 1;
        if h.boundary.len() != query.overs.len()
            || h.boundary.iter().zip(&query.overs).any(|(f, (_, t))| &f.type_name != t)
        {
            continue;
        }
        let row = values(local, query, h)?;
        if let Some(e) = filter {
            if !matches!(crate::tql_eval::eval(e, &columns, &row)?, Value::Bool(true)) {
                continue;
            }
        }
        out.stats.candidate_rows += 1;
        let mut key = Vec::new();
        for path in &query.group_by {
            key.push(crate::tql_eval::eval(&column(path)?, &columns, &row)?);
        }
        let hash = crate::tql_eval::value::hash(&key)?;
        let mut found = None;
        if let Some(bucket) = lookup.get(&hash) {
            for &index in bucket {
                if crate::tql_eval::value::same(&groups[index].0, &key)? {
                    found = Some(index);
                    break;
                }
            }
        }
        let index = match found {
            Some(index) => index,
            None => {
                let index = groups.len();
                groups.push((key, specs.iter().map(|(function, _)| Acc::new(*function)).collect()));
                lookup.entry(hash).or_default().push(index);
                index
            }
        };
        for (next, (_, path)) in specs.iter().enumerate() {
            let value = crate::tql_eval::eval(&column(path)?, &columns, &row)?;
            groups[index].1[next].add(value)?;
        }
    }
    out.plan.push(format!(
        "Rust aggregate fold: typed local scan, ordered boundary match, WHERE, GROUP BY ({} keys), {}, EMIT. The harmonic solve is not executed because the aggregate projection does not use its output.",
        query.group_by.len(),
        if having.is_some() { "HAVING" } else { "no HAVING" }
    ));
    out.plan.push(format!(
        "cells={}, group_rows={}, aggregate_items={}",
        local.cells.len(),
        groups.len(),
        specs.len()
    ));
    // Report the reported fallback counter of the COUNT DISTINCT adapter.
    // The flag is computed before groups are consumed by the emit loop.
    if specs.iter().any(|(function, _)| *function == ast::AggFn::CountDistinct) {
        let fallback = groups
            .iter()
            .any(|(_, states)| states.iter().any(|state| state.used_fallback()));
        out.plan.push(format!(
            "COUNT DISTINCT: dense bit-plane index, fallback observed={fallback}"
        ));
    }
    for (key, states) in groups {
        let (group_columns, group_row, finished) = group_row(query, &specs, &key, states)?;
        if let Some(h) = having {
            let keep = crate::tql_eval::truth(crate::tql_eval::eval(h, &group_columns, &group_row)?)?;
            if !keep {
                continue;
            }
        }
        let mut values = Row::new();
        for item in emitted {
            values.push(match item {
                ast::EmitItem::Field(path) => {
                    let position = query
                        .group_by
                        .iter()
                        .position(|g| g == path)
                        .ok_or("grouped emit field is not a group key")?;
                    key[position].clone()
                }
                ast::EmitItem::Aggregate(function, path) => {
                    // The specs keep declaration order, so the position of the
                    // matching (function, path) selects the finished value
                    // (G06, G34).
                    let position = specs
                        .iter()
                        .position(|(f, p)| f == function && p == path)
                        .ok_or("missing aggregate state")?;
                    finished
                        .get(position)
                        .ok_or("missing aggregate state")?
                        .clone()
                }
                ast::EmitItem::Expr(expr) => {
                    let lowered = expr_map::predicate(expr)?;
                    crate::tql_eval::eval(&lowered, &group_columns, &group_row)?
                }
                ast::EmitItem::SectionEnergy | ast::EmitItem::CohomologyState => {
                    return Err("aggregate mode cannot emit solve output".into());
                }
            });
        }
        output_bytes += values.iter().map(Value::bytes).sum::<usize>();
        if output_bytes > 8 * 1024 * 1024 {
            return Err("topological output limit exceeded".into());
        }
        out.rows.push(values);
    }
    out.stats = ExecutionStats {
        output_rows: out.rows.len(),
        elapsed_us: start.elapsed().as_micros(),
        ..out.stats
    };
    Ok(out)
}

/// Collect every aggregate the query needs: one per aggregate emit item, one
/// per aggregate call inside a scalar emit expression, and one per aggregate
/// call in HAVING. The walk reads the syntax tree, because the lowered tree
/// replaces each aggregate with its output column label (G04, G06).
fn aggregate_specs(query: &ast::Query) -> Vec<(ast::AggFn, Vec<String>)> {
    let mut specs: Vec<(ast::AggFn, Vec<String>)> = Vec::new();
    for item in &query.emit {
        match item {
            ast::EmitItem::Aggregate(function, path) => push_spec(&mut specs, *function, path),
            ast::EmitItem::Expr(expr) => collect_specs(expr, &mut specs),
            _ => {}
        }
    }
    if let Some(expr) = &query.having {
        collect_specs(expr, &mut specs);
    }
    specs
}

fn push_spec(specs: &mut Vec<(ast::AggFn, Vec<String>)>, function: ast::AggFn, path: &[String]) {
    if !specs.iter().any(|(f, p)| f == &function && p == path) {
        specs.push((function, path.to_vec()));
    }
}

fn collect_specs(expr: &ast::Expr, specs: &mut Vec<(ast::AggFn, Vec<String>)>) {
    match expr {
        ast::Expr::And(a, b) | ast::Expr::Or(a, b) => {
            collect_specs(a, specs);
            collect_specs(b, specs);
        }
        ast::Expr::Not(inner) => collect_specs(inner, specs),
        ast::Expr::Cmp { .. } => {}
        ast::Expr::Rich(inner) => collect_rich_specs(inner, specs),
    }
}

fn collect_rich_specs(e: &ast::RichExpr, specs: &mut Vec<(ast::AggFn, Vec<String>)>) {
    match e {
        ast::RichExpr::Agg(function, path) => push_spec(specs, *function, path),
        ast::RichExpr::Cmp { left, right, .. } | ast::RichExpr::Arith { left, right, .. } => {
            collect_rich_specs(left, specs);
            collect_rich_specs(right, specs);
        }
        ast::RichExpr::IsNull { operand, .. } | ast::RichExpr::Like { operand, .. } => {
            collect_rich_specs(operand, specs)
        }
        ast::RichExpr::Path(_) | ast::RichExpr::Literal(_) => {}
    }
}

/// Build the finished group row: the group key columns first, then one column
/// per aggregate emit item under the aggregate column label. HAVING and scalar
/// EMIT items both read this row.
fn group_row(
    query: &ast::Query,
    specs: &[(ast::AggFn, Vec<String>)],
    key: &[Value],
    states: Vec<Acc>,
) -> Result<(Vec<String>, Row, Vec<Value>)> {
    let mut columns = Vec::with_capacity(key.len() + specs.len());
    let mut row = Row::with_capacity(key.len() + specs.len());
    for (path, value) in query.group_by.iter().zip(key) {
        columns.push(path.join("."));
        row.push(value.clone());
    }
    let mut finished = Vec::with_capacity(specs.len());
    for ((function, path), state) in specs.iter().zip(states) {
        if state.function() != *function {
            return Err("aggregate state order mismatch".into());
        }
        let value = state.finish()?;
        columns.push(function.column_name(path));
        row.push(value.clone());
        finished.push(value);
    }
    Ok((columns, row, finished))
}
