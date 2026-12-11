// crates/sheaf-query/src/ir/tir.rs — lower AST to TIR graph
// FILE-033. Depends on FILE-032. The 12-opcode topological plan from the
// architecture: every query lowers to exactly these steps in canonical
// order; Phase-5's optimizer rewrites them, never invents new ones.
use super::super::syntax::ast::{Expr, Query};
use super::super::syntax::topological_ast::TopoStmt;

#[derive(Clone, Debug, PartialEq)]
pub enum TirOp {
    BcsfScan { hyper_type: String },
    DiscreteFilter { expr: Option<Expr> },
    Gather,
    ApplyMask,
    VecGather,
    LoadMorphisms,
    BuildLaplacian { regularization: f64 },
    SolvePcg { max_iterations: usize },
    EvalEnergy,
    FilterThreshold { energy_threshold: f64 },
    Materialize,
    Yield,
    /// First-class topological operators lower to one leaf opcode each.
    FrontierBfs { source: String, depth: usize },
    PullbackJoin { left: String, right: String },
    GlueSections { a: String, b: String },
    SampleBy { interval: i64 },
    LatestOn { key: String },
    AsOfJoin { left: String, right: String },
}

/// Lower one topological statement to its single-opcode plan. The statement
/// already passed the validator, so its operands are resolved before lowering.
pub fn lower_topological(stmt: &TopoStmt) -> Vec<TirOp> {
    vec![match stmt {
        TopoStmt::FrontierBfs { source, depth } => TirOp::FrontierBfs {
            source: source.clone(),
            depth: *depth,
        },
        TopoStmt::PullbackJoin { left, right } => TirOp::PullbackJoin {
            left: left.clone(),
            right: right.clone(),
        },
        TopoStmt::GlueSections { a, b } => TirOp::GlueSections {
            a: a.clone(),
            b: b.clone(),
        },
        TopoStmt::SampleBy { interval } => TirOp::SampleBy { interval: *interval },
        TopoStmt::LatestOn { key } => TirOp::LatestOn { key: key.clone() },
        TopoStmt::AsOfJoin { left, right } => TirOp::AsOfJoin {
            left: left.clone(),
            right: right.clone(),
        },
    }]
}

/// Lower one query to the canonical 12-opcode plan. DDL/DML statements are
/// catalog effects, not query plans — they lower to the empty sequence
/// (documented; optimizer input is always a lowered query).
pub fn lower_query(q: &Query) -> Vec<TirOp> {
    vec![
        TirOp::BcsfScan { hyper_type: q.hyper_type.clone() },
        TirOp::DiscreteFilter { expr: q.where_clause.clone() },
        TirOp::Gather,
        TirOp::ApplyMask,
        TirOp::VecGather,
        TirOp::LoadMorphisms,
        TirOp::BuildLaplacian { regularization: q.solve.regularization },
        TirOp::SolvePcg { max_iterations: q.solve.max_iterations },
        TirOp::EvalEnergy,
        TirOp::FilterThreshold { energy_threshold: q.solve.energy_threshold },
        TirOp::Materialize,
        TirOp::Yield,
    ]
}
