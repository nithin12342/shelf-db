// Timestamp: 2026-12-20_20-51-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// ir/fiber_plan.rs - fiber execution plan lowered from TIR or PrunedPlan (F05).
//
// The plan is the neutral hand-off between TQL lowering and the engine bridge.
// It preserves the canonical scan, filter, solve, materialize, and yield phases.
// Optimizer costs are estimates and are kept in an explicit estimate field.

use super::optimizer::{PlanNode, PrunedPlan};
use super::tir::{lower_query, lower_topological, TirOp};
use crate::syntax::ast;
use crate::syntax::lexer::lex;
use crate::syntax::parser::Parser;

/// One phase of a fiber plan.
#[derive(Clone, Debug, PartialEq)]
pub enum FiberOp {
    Scan { hyper_type: String },
    Filter { has_predicate: bool },
    Gather,
    BuildLaplacian { regularization: f32 },
    SolvePcg { max_iterations: usize },
    EvalEnergy,
    FilterThreshold { energy_threshold: f32 },
    Materialize,
    Aggregate { group_by: Vec<String> },
    Topological { operator: String },
    Emit { columns: Vec<String> },
    Yield,
}

/// A lowered fiber plan with explicit cost-estimate provenance.
#[derive(Clone, Debug, PartialEq)]
pub struct FiberPlan {
    pub ops: Vec<FiberOp>,
    pub source_bytes: usize,
    pub estimated_rows: Option<usize>,
    pub origin: String,
}

impl FiberPlan {
    /// Lower a canonical TIR sequence to a fiber plan.
    pub fn from_tir(tir: &[TirOp]) -> Self {
        let ops = tir.iter().map(tir_to_fiber).collect();
        Self {
            ops,
            source_bytes: 0,
            estimated_rows: None,
            origin: "tir".into(),
        }
    }

    /// Lower a pruned optimizer plan to a fiber plan.
    pub fn from_pruned(plan: &PrunedPlan) -> Self {
        let mut ops = Vec::new();
        for node in &plan.nodes {
            match node {
                PlanNode::Scan { hyper_type, .. } => ops.push(FiberOp::Scan { hyper_type: hyper_type.clone() }),
                PlanNode::Filter { .. } => ops.push(FiberOp::Filter { has_predicate: true }),
                PlanNode::Join { .. } => ops.push(FiberOp::Gather),
                PlanNode::Solve { .. } => ops.push(FiberOp::SolvePcg { max_iterations: 0 }),
                PlanNode::Yield => ops.push(FiberOp::Yield),
            }
        }
        Self {
            ops,
            source_bytes: 0,
            estimated_rows: None,
            origin: format!("pruned:{}", plan.total_slices),
        }
    }

    /// Parse and lower a real TQL program source. The last query or topological
    /// statement is lowered, which matches the production executor contract.
    pub fn lower_source(source: &str) -> Result<Self, String> {
        let tokens = lex(source).map_err(|e| format!("{}:{}: {}", e.line, e.col, e.msg))?;
        let program = Parser::new(tokens)
            .parse_program()
            .map_err(|e| e.to_string())?;
        let last = program
            .stmts
            .last()
            .ok_or_else(|| "a program requires a final statement".to_owned())?;
        let mut plan = match last {
            ast::Stmt::Query(query) => {
                let tir = lower_query(query);
                let mut plan = Self::from_tir(&tir);
                plan.add_query_phases(query);
                plan
            }
            ast::Stmt::Topological(stmt) => {
                let tir = lower_topological(stmt);
                let mut plan = Self::from_tir(&tir);
                plan.ops.insert(0, FiberOp::Topological { operator: format!("{stmt:?}") });
                plan
            }
            _ => return Err("the final statement is not a query or topological operator".into()),
        };
        plan.source_bytes = source.len();
        plan.origin = "tql-lowering".into();
        Ok(plan)
    }

    fn add_query_phases(&mut self, query: &ast::Query) {
        if !query.group_by.is_empty() {
            self.ops.push(FiberOp::Aggregate {
                group_by: query.group_by.iter().map(|path| path.join(".")).collect(),
            });
        }
        let columns = query
            .emit
            .iter()
            .map(|item| match item {
                ast::EmitItem::Field(path) => path.join("."),
                ast::EmitItem::Aggregate(function, path) => {
                    format!("{:?}({})", function, path.join("."))
                }
                ast::EmitItem::AggregateExpr(function, _) => {
                    format!("{:?}(expr)", function)
                }
                ast::EmitItem::Expr(_) => "expr".into(),
                ast::EmitItem::SectionEnergy => "SECTION_ENERGY".into(),
                ast::EmitItem::CohomologyState => "COHOMOLOGY_STATE".into(),
            })
            .collect();
        self.ops.push(FiberOp::Emit { columns });
    }

    /// The number of phases in the plan.
    pub fn phase_count(&self) -> usize {
        self.ops.len()
    }

    /// True when the plan contains a scan phase.
    pub fn has_scan(&self) -> bool {
        self.ops.iter().any(|op| matches!(op, FiberOp::Scan { .. }))
    }

    /// Render plan lines. Cost fields are estimates and are labelled so.
    pub fn explain(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "fiber plan: origin={}, source_bytes={}, phases={}, estimated_rows={}",
            self.origin,
            self.source_bytes,
            self.ops.len(),
            self.estimated_rows
                .map(|rows| format!("~{rows} (estimate)"))
                .unwrap_or_else(|| "unmeasured".into())
        )];
        for (index, op) in self.ops.iter().enumerate() {
            lines.push(format!("fiber[{index}]: {op:?}"));
        }
        lines
    }
}

fn tir_to_fiber(op: &TirOp) -> FiberOp {
    match op {
        TirOp::BcsfScan { hyper_type } => FiberOp::Scan { hyper_type: hyper_type.clone() },
        TirOp::DiscreteFilter { expr } => FiberOp::Filter { has_predicate: expr.is_some() },
        TirOp::Gather | TirOp::ApplyMask | TirOp::VecGather | TirOp::LoadMorphisms => FiberOp::Gather,
        TirOp::BuildLaplacian { regularization } => FiberOp::BuildLaplacian {
            regularization: *regularization as f32,
        },
        TirOp::SolvePcg { max_iterations } => FiberOp::SolvePcg {
            max_iterations: *max_iterations,
        },
        TirOp::EvalEnergy => FiberOp::EvalEnergy,
        TirOp::FilterThreshold { energy_threshold } => FiberOp::FilterThreshold {
            energy_threshold: *energy_threshold as f32,
        },
        TirOp::Materialize => FiberOp::Materialize,
        TirOp::Yield => FiberOp::Yield,
        other => FiberOp::Topological { operator: format!("{other:?}") },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_query_source_lowers_to_a_scan_and_solve_plan() {
        let source = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, SUM(t.size) };";
        let plan = FiberPlan::lower_source(source).expect("lower");
        assert!(plan.has_scan());
        assert!(plan.ops.iter().any(|op| matches!(op, FiberOp::SolvePcg { .. })));
        assert_eq!(plan.source_bytes, source.len());
        assert_eq!(plan.origin, "tql-lowering");
    }
}
