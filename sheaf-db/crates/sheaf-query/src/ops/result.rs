// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// result - the common output shape of a topological operator kernel. The
// executor converts each Lit to its model value and fills a QueryOutput.

use crate::syntax::ast::Lit;

#[derive(Clone, Debug, PartialEq)]
pub struct OpResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Lit>>,
}

impl OpResult {
    pub fn new(columns: Vec<String>, rows: Vec<Vec<Lit>>) -> Self {
        Self { columns, rows }
    }
}
