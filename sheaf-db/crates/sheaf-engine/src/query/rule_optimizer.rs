// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/rule_optimizer.rs - production entry to the proof-gated planner (F31).
//
// Every rewrite must be accepted by the proof-backed oracle. An unverified
// rule is an explicit error. The planner cost is an estimate and is never an
// execution time.

use sheaf_query::ir::fiber_plan::{FiberOp, FiberPlan};
use sheaf_query::ir::rewrite::Expr;
use sheaf_query::ir::rule_planner::{optimize_expression, RulePlan};

/// Result of optimizing the linear stalk model of one fiber plan.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleOptimization {
    pub plan: RulePlan,
    pub applied_rules: Vec<u16>,
    pub proof_source: String,
    pub proof_digest: u64,
    pub estimate_note: String,
}

/// Build the linear stalk expression for the solve regularization of a plan.
/// A plan with no solve phase has the identity expression.
pub fn stalk_expression(plan: &FiberPlan) -> Expr {
    let weight = plan
        .ops
        .iter()
        .find_map(|op| match op {
            FiberOp::BuildLaplacian { regularization } => Some(*regularization as f64),
            _ => None,
        })
        .unwrap_or(1.0);
    if weight == 1.0 {
        Expr::Input
    } else {
        Expr::Restrict(
            Box::new(Expr::Colimit(
                Box::new(Expr::Input),
                Box::new(Expr::Value(0.0)),
            )),
            weight,
        )
    }
}

/// Optimize the linear stalk model of one lowered fiber plan.
pub fn optimize_fiber_plan(plan: &FiberPlan) -> Result<RuleOptimization, String> {
    let expr = stalk_expression(plan);
    let rule_plan = optimize_expression(&expr)?;
    let samples = [-2.5, 0.0, 1.0, 7.25];
    if !rule_plan.preserves_values(&samples) {
        return Err("proof-gated optimizer changed the stalk value on a sample input".into());
    }
    Ok(RuleOptimization {
        applied_rules: rule_plan.applied.clone(),
        proof_source: rule_plan.proof_source.clone(),
        proof_digest: rule_plan.proof_digest,
        estimate_note: format!(
            "optimizer cost is an estimate: rules_applied={}, proof_digest={:#x}",
            rule_plan.applied.len(),
            rule_plan.proof_digest
        ),
        plan: rule_plan,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_query_plan_uses_the_proof_gated_planner() {
        let source = "MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket };";
        let plan = FiberPlan::lower_source(source).expect("lower");
        let result = optimize_fiber_plan(&plan).expect("optimize");
        assert!(!result.applied_rules.is_empty());
        assert_eq!(result.proof_source, "lean-emitted-header");
        assert!(result.estimate_note.contains("estimate"));
    }
}
