// Timestamp: 2026-12-06_18-10-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// expr_map.rs - lower a syntax expression to the executor expression tree.
//
// The syntax layer keeps one `RichExpr` node for paths, literals, arithmetic,
// field-to-field comparison, IS NULL, LIKE, and aggregate calls. This module
// turns each node into `model::Expr`. The evaluator already computes every
// arithmetic and comparison operation.

use crate::model::{BinaryOp, Expr, Result, Value};
use sheaf_query::syntax::ast::{self, ArithOp, CmpOp, Lit, RichExpr};

/// Convert a parsed literal to a runtime value.
pub fn literal(l: &Lit) -> Value {
    match l {
        Lit::Int(v) => Value::Int(*v),
        Lit::Float(v) => Value::Float(*v),
        Lit::Str(v) => Value::Text(v.clone()),
        Lit::Bool(v) => Value::Bool(*v),
        Lit::Null => Value::Null,
    }
}

fn column(path: &[String]) -> Result<Expr> {
    if path.len() != 2 {
        return Err("field paths must have exactly two parts".into());
    }
    Ok(Expr::Column {
        relation: Some(path[0].clone()),
        name: path[1].clone(),
    })
}

fn comparison(op: CmpOp) -> BinaryOp {
    match op {
        CmpOp::Eq => BinaryOp::Eq,
        CmpOp::Ne => BinaryOp::Ne,
        CmpOp::Gt => BinaryOp::Gt,
        CmpOp::Lt => BinaryOp::Lt,
        CmpOp::Ge => BinaryOp::Ge,
        CmpOp::Le => BinaryOp::Le,
    }
}

fn arithmetic(op: ArithOp) -> BinaryOp {
    match op {
        ArithOp::Add => BinaryOp::Add,
        ArithOp::Sub => BinaryOp::Sub,
        ArithOp::Mul => BinaryOp::Mul,
        ArithOp::Div => BinaryOp::Div,
    }
}

/// Lower a scalar expression tree.
pub fn rich(e: &RichExpr) -> Result<Expr> {
    let binary = |left, op, right| Expr::Binary {
        left: Box::new(left),
        op,
        right: Box::new(right),
    };
    Ok(match e {
        RichExpr::Path(path) => column(path)?,
        RichExpr::Literal(l) => Expr::Literal(literal(l)),
        RichExpr::Cmp { left, op, right } => {
            binary(rich(left)?, comparison(*op), rich(right)?)
        }
        RichExpr::Arith { left, op, right } => {
            binary(rich(left)?, arithmetic(*op), rich(right)?)
        }
        RichExpr::IsNull { operand, negated } => Expr::IsNull {
            expr: Box::new(rich(operand)?),
            negated: *negated,
        },
        RichExpr::Like {
            operand,
            pattern,
            negated,
            case_insensitive,
        } => Expr::Like {
            expr: Box::new(rich(operand)?),
            pattern: pattern.clone(),
            negated: *negated,
            case_insensitive: *case_insensitive,
        },
        // HAVING resolves an aggregate call against the emitted aggregate
        // column of the same label (G04).
        RichExpr::Agg(function, path) => Expr::Column {
            relation: None,
            name: function.column_name(path),
        },
    })
}

/// Lower a whole predicate tree, including the boolean nodes.
pub fn predicate(e: &ast::Expr) -> Result<Expr> {
    let binary = |left, op, right| Expr::Binary {
        left: Box::new(left),
        op,
        right: Box::new(right),
    };
    Ok(match e {
        ast::Expr::And(a, b) => binary(predicate(a)?, BinaryOp::And, predicate(b)?),
        ast::Expr::Or(a, b) => binary(predicate(a)?, BinaryOp::Or, predicate(b)?),
        ast::Expr::Not(inner) => Expr::Not(Box::new(predicate(inner)?)),
        ast::Expr::Cmp { path, op, lit } => {
            binary(column(path)?, comparison(*op), Expr::Literal(literal(lit)))
        }
        ast::Expr::Rich(inner) => rich(inner)?,
    })
}
