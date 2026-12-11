// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// topological_validator - validate the operands of the six topological
// statements. Field paths must name a declared relation and a declared field.
// Range limits name the failing value. No error is inferred from a default.

use super::validator::ValidationError;
use crate::syntax::topological_ast::TopoStmt;
use std::collections::HashMap;

fn error(msg: String) -> Vec<ValidationError> {
    vec![ValidationError { line: 1, col: 1, msg }]
}

fn check_path(
    path: &str,
    types: &HashMap<String, Vec<String>>,
) -> Result<(), String> {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(format!("operand '{path}' needs relation.field form"));
    }
    let fields = types
        .get(parts[0])
        .ok_or_else(|| format!("operand '{path}' names unknown relation '{}'", parts[0]))?;
    if !fields.iter().any(|name| name == parts[1]) {
        return Err(format!("operand '{path}' names unknown field '{}'", parts[1]));
    }
    Ok(())
}

/// Validate one topological statement against the declared cell types.
pub fn validate_topological(
    statement: &TopoStmt,
    types: &HashMap<String, Vec<String>>,
) -> Vec<ValidationError> {
    match statement {
        TopoStmt::FrontierBfs { source, depth } => {
            if *depth < 1 {
                return error(format!("FRONTIER BFS DEPTH {depth} must be at least 1"));
            }
            let name = source.to_ascii_lowercase();
            if !matches!(name.as_str(), "customer" | "orders" | "lineitem") {
                return error(format!(
                    "FRONTIER BFS source '{source}' must be customer, orders, or lineitem"
                ));
            }
            Vec::new()
        }
        TopoStmt::PullbackJoin { left, right }
        | TopoStmt::AsOfJoin { left, right } => {
            for path in [left, right] {
                if let Err(message) = check_path(path, types) {
                    return error(message);
                }
            }
            Vec::new()
        }
        TopoStmt::GlueSections { a, b } => {
            for path in [a, b] {
                if let Err(message) = check_path(path, types) {
                    return error(message);
                }
            }
            Vec::new()
        }
        TopoStmt::SampleBy { interval } => {
            if *interval < 1 {
                return error(format!("SAMPLE BY interval {interval} must be at least 1"));
            }
            Vec::new()
        }
        TopoStmt::LatestOn { key } => match check_path(key, types) {
            Ok(()) => Vec::new(),
            Err(message) => error(message),
        },
    }
}
