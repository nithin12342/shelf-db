// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// tql_eval.rs - expression evaluation for the Topological Query Language
// (TQL) hypercell executor. The functions resolve a column name, evaluate a
// scalar expression against one row, and compare, hash, and combine values.
// This module belongs to TQL. It holds no Structured Query Language (SQL)
// tree and no relational scan.

use crate::model::{BinaryOp, Expr, Result, Row, Value};
use std::cmp::Ordering;

pub mod value {
    use crate::model::{BinaryOp, Result, Value};
    use std::cmp::Ordering;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    /// Reject a floating point value that is not finite.
    pub fn finite(value: &Value) -> Result<()> {
        if matches!(value, Value::Float(v) if !v.is_finite()) {
            return Err("Non-finite floating point value".into());
        }
        Ok(())
    }

    // Compare without rounding an integer through f64. The upper bound is exclusive.
    fn int_float(integer: i64, float: f64) -> Ordering {
        if float >= 9_223_372_036_854_775_808.0 {
            return Ordering::Less;
        }
        if float < -9_223_372_036_854_775_808.0 {
            return Ordering::Greater;
        }
        match integer.cmp(&(float as i64)) {
            Ordering::Equal if float.fract() > 0.0 => Ordering::Less,
            Ordering::Equal if float.fract() < 0.0 => Ordering::Greater,
            order => order,
        }
    }

    pub fn compare(left: &Value, right: &Value) -> Result<Ordering> {
        finite(left)?;
        finite(right)?;
        Ok(match (left, right) {
            (Value::Int(a), Value::Int(b)) => a.cmp(b),
            (Value::Float(a), Value::Float(b)) => a.partial_cmp(b).ok_or("Invalid float")?,
            (Value::Int(a), Value::Float(b)) => int_float(*a, *b),
            (Value::Float(a), Value::Int(b)) => int_float(*b, *a).reverse(),
            (Value::Text(a), Value::Text(b)) => a.cmp(b),
            (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
            (Value::Null, Value::Null) => Ordering::Equal,
            _ => return Err("Cannot compare incompatible value types".into()),
        })
    }

    pub fn same(left: &[Value], right: &[Value]) -> Result<bool> {
        if left.len() != right.len() {
            return Ok(false);
        }
        for (a, b) in left.iter().zip(right) {
            match (a, b) {
                (Value::Null, Value::Null) => (),
                (Value::Null, _) | (_, Value::Null) => return Ok(false),
                _ if compare(a, b)? != Ordering::Equal => return Ok(false),
                _ => (),
            }
        }
        Ok(true)
    }

    // Hashes only select candidate buckets. Equality always resolves collisions.
    // Integral floats share integer hashes, including negative zero.
    pub fn hash(values: &[Value]) -> Result<u64> {
        let mut hasher = DefaultHasher::new();
        values.len().hash(&mut hasher);
        for value in values {
            finite(value)?;
            match value {
                Value::Null => 0u8.hash(&mut hasher),
                Value::Bool(v) => {
                    1u8.hash(&mut hasher);
                    v.hash(&mut hasher);
                }
                Value::Int(v) => {
                    2u8.hash(&mut hasher);
                    v.hash(&mut hasher);
                }
                Value::Float(v)
                    if v.fract() == 0.0
                        && *v >= -9_223_372_036_854_775_808.0
                        && *v < 9_223_372_036_854_775_808.0 =>
                {
                    2u8.hash(&mut hasher);
                    (*v as i64).hash(&mut hasher);
                }
                Value::Float(v) => {
                    3u8.hash(&mut hasher);
                    v.to_bits().hash(&mut hasher);
                }
                Value::Text(v) => {
                    4u8.hash(&mut hasher);
                    v.hash(&mut hasher);
                }
            }
        }
        Ok(hasher.finish())
    }

    pub fn as_float(value: &Value) -> Result<f64> {
        match value {
            Value::Float(v) if v.is_finite() => Ok(*v),
            Value::Int(v) if int_float(*v, *v as f64) == Ordering::Equal => Ok(*v as f64),
            Value::Int(_) => Err("Integer cannot convert to float without precision loss".into()),
            _ => Err("Expected a finite number".into()),
        }
    }

    pub fn arithmetic(left: &Value, op: BinaryOp, right: &Value) -> Result<Value> {
        use BinaryOp::*;
        if let (Value::Int(a), Value::Int(b)) = (left, right) {
            let result = match op {
                Add => a.checked_add(*b),
                Sub => a.checked_sub(*b),
                Mul => a.checked_mul(*b),
                Div if *b == 0 => return Err("Division by zero".into()),
                Div => a.checked_div(*b),
                _ => return Err("Expected arithmetic operator".into()),
            };
            return result.map(Value::Int).ok_or_else(|| "Integer arithmetic overflow".into());
        }
        let a = as_float(left)?;
        let b = as_float(right)?;
        let result = match op {
            Add => a + b,
            Sub => a - b,
            Mul => a * b,
            Div if b == 0.0 => return Err("Division by zero".into()),
            Div => a / b,
            _ => return Err("Expected arithmetic operator".into()),
        };
        finite(&Value::Float(result))?;
        Ok(Value::Float(result))
    }
}

/// Resolve a column name to its position in the current column list.
pub fn resolve(relation: Option<&str>, name: &str, columns: &[String]) -> Result<usize> {
    if name == "*" {
        return Err("Wildcard is not valid in a TQL projection".into());
    }
    let mut found = None;
    for (index, column) in columns.iter().enumerate() {
        let matches = match relation {
            Some(relation) => column == &format!("{relation}.{name}"),
            None => column == name || column.rsplit('.').next() == Some(name),
        };
        if matches {
            if found.is_some() {
                return Err(format!("Ambiguous column: {name}"));
            }
            found = Some(index);
        }
    }
    found.ok_or_else(|| {
        format!(
            "Unknown column: {}{name}",
            relation.map(|r| format!("{r}.")).unwrap_or_default()
        )
    })
}

/// Check every column reference and every literal before evaluation.
pub fn validate(expr: &Expr, columns: &[String]) -> Result<()> {
    fn visit(expr: &Expr, columns: &[String], depth: usize) -> Result<()> {
        if depth > 128 {
            return Err("Expression nesting exceeds 128".into());
        }
        match expr {
            Expr::Column { relation, name } => {
                resolve(relation.as_deref(), name, columns)?;
            }
            Expr::Literal(value) => value::finite(value)?,
            Expr::Binary { left, right, .. } => {
                visit(left, columns, depth + 1)?;
                visit(right, columns, depth + 1)?;
            }
            Expr::Not(inner) | Expr::IsNull { expr: inner, .. } => {
                visit(inner, columns, depth + 1)?
            }
            Expr::Like { expr: inner, .. } => visit(inner, columns, depth + 1)?,
        }
        Ok(())
    }
    visit(expr, columns, 0)
}

/// NULL does not pass a filter. Another non-boolean result is an error.
pub fn truth(value: Value) -> Result<bool> {
    Ok(boolean(&value)?.unwrap_or(false))
}

fn boolean(value: &Value) -> Result<Option<bool>> {
    match value {
        Value::Null => Ok(None),
        Value::Bool(v) => Ok(Some(*v)),
        _ => Err("A predicate requires a boolean or NULL".into()),
    }
}

/// Evaluate one scalar expression against one row.
pub fn eval(expr: &Expr, columns: &[String], row: &Row) -> Result<Value> {
    validate(expr, columns)?;
    eval_checked(expr, columns, row)
}

fn eval_checked(expr: &Expr, columns: &[String], row: &Row) -> Result<Value> {
    match expr {
        Expr::Column { relation, name } => {
            let index = resolve(relation.as_deref(), name, columns)?;
            let value = row.get(index).ok_or("Row width does not match its columns")?;
            value::finite(value)?;
            Ok(value.clone())
        }
        Expr::Literal(value) => {
            value::finite(value)?;
            Ok(value.clone())
        }
        Expr::Not(inner) => Ok(match boolean(&eval_checked(inner, columns, row)?)? {
            Some(v) => Value::Bool(!v),
            None => Value::Null,
        }),
        Expr::IsNull { expr: inner, negated } => {
            let is_null = matches!(eval_checked(inner, columns, row)?, Value::Null);
            Ok(Value::Bool(is_null != *negated))
        }
        Expr::Like { expr: inner, pattern, negated, case_insensitive } => {
            let value = eval_checked(inner, columns, row)?;
            if matches!(value, Value::Null) {
                return Ok(Value::Null);
            }
            let text = match value {
                Value::Text(v) => v,
                other => other.text(),
            };
            let matched = crate::exec::string_pred::like(&text, pattern, *case_insensitive);
            Ok(Value::Bool(matched != *negated))
        }
        Expr::Binary { left, op, right } => {
            let left = eval_checked(left, columns, row)?;
            let right = eval_checked(right, columns, row)?;
            binary(&left, *op, &right)
        }
    }
}

pub fn binary(left: &Value, op: BinaryOp, right: &Value) -> Result<Value> {
    use BinaryOp::*;
    if matches!(op, And | Or) {
        let a = boolean(left)?;
        let b = boolean(right)?;
        return Ok(match (op, a, b) {
            (And, Some(false), _) | (And, _, Some(false)) => Value::Bool(false),
            (And, Some(true), Some(true)) => Value::Bool(true),
            (Or, Some(true), _) | (Or, _, Some(true)) => Value::Bool(true),
            (Or, Some(false), Some(false)) => Value::Bool(false),
            _ => Value::Null,
        });
    }
    value::finite(left)?;
    value::finite(right)?;
    if matches!(left, Value::Null) || matches!(right, Value::Null) {
        return Ok(Value::Null);
    }
    if matches!(op, Add | Sub | Mul | Div) {
        return value::arithmetic(left, op, right);
    }
    let ordering = value::compare(left, right)?;
    Ok(Value::Bool(match op {
        Eq => ordering == Ordering::Equal,
        Ne => ordering != Ordering::Equal,
        Lt => ordering == Ordering::Less,
        Le => ordering != Ordering::Greater,
        Gt => ordering == Ordering::Greater,
        Ge => ordering != Ordering::Less,
        _ => unreachable!(),
    }))
}
