// Timestamp: 2026-12-05_12-23-57 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: affcfaaa6526cec441ec5f1b885c41d913da626e
//
// model.rs - the shared value and result types for the Topological Query
// Language (TQL) hypercell executor. These types carry query output and
// expression nodes. They do not carry a relational schema or a SQL tree.

use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, String>;
pub type Row = Vec<Value>;
pub const MAX_REQUEST_BYTES: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

impl Value {
    pub fn text(&self) -> String {
        match self {
            Self::Null => "NULL".into(),
            Self::Bool(v) => v.to_string(),
            Self::Int(v) => v.to_string(),
            Self::Float(v) => v.to_string(),
            Self::Text(v) => v.clone(),
        }
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match self {
                Self::Text(v) => v.len(),
                _ => 0,
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinaryOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Column {
        relation: Option<String>,
        name: String,
    },
    Literal(Value),
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    Not(Box<Expr>),
    IsNull {
        expr: Box<Expr>,
        negated: bool,
    },
    /// A bounded substring test. `%` matches any run and `_` matches one
    /// character. `case_insensitive` selects ILIKE (G08).
    Like {
        expr: Box<Expr>,
        pattern: String,
        negated: bool,
        case_insensitive: bool,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExecutionStats {
    pub scanned_rows: usize,
    pub candidate_rows: usize,
    pub output_rows: usize,
    pub elapsed_us: u128,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct QueryOutput {
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
    pub affected: usize,
    pub tql: Option<String>,
    pub plan: Vec<String>,
    pub stats: ExecutionStats,
}
