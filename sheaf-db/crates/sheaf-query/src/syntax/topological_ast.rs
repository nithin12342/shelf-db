// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// topological_ast - plain data for the six first-class topological TQL
// statements. Each node stores only the operands that the grammar accepts.
// The parser builds it, the validator checks it, the TIR lowers it, and the
// executor evaluates it against the declared rows.

#[derive(Clone, Debug, PartialEq)]
pub enum TopoStmt {
    FrontierBfs { source: String, depth: usize },
    PullbackJoin { left: String, right: String },
    GlueSections { a: String, b: String },
    SampleBy { interval: i64 },
    LatestOn { key: String },
    AsOfJoin { left: String, right: String },
}

impl TopoStmt {
    /// Stable name used in plan diagnostics and error messages.
    pub fn name(&self) -> &'static str {
        match self {
            Self::FrontierBfs { .. } => "FRONTIER BFS",
            Self::PullbackJoin { .. } => "PULLBACK JOIN",
            Self::GlueSections { .. } => "GLUE SECTIONS",
            Self::SampleBy { .. } => "SAMPLE BY",
            Self::LatestOn { .. } => "LATEST ON",
            Self::AsOfJoin { .. } => "ASOF JOIN",
        }
    }
}
