// Timestamp: 2026-12-20_20-51-46 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// ir/rule_planner.rs - proof-gated rewrite planner (F31).
//
// A rewrite runs only when the proof-backed oracle verifies its rule id.
// A missing proof is an explicit error. The planner never guesses that a
// rewrite is safe and never reports an optimizer cost as an execution time.

use super::rewrite::{rewrite, rule_id, Expr, RewriteError};
use super::rule_oracle::{is_proof_backed, production_oracle};
use sheaf_proofs::oracle::RuleOracle;

/// The rewrite rules in the production order.
pub const PRODUCTION_RULES: [u16; 5] = [
    rule_id::RESTRICTION_PUSHDOWN,
    rule_id::COLIMIT_ASSOC,
    rule_id::RESTRICTION_COMP,
    rule_id::FILTER_RESTRICT_COMMUTE,
    rule_id::IDENTITY_RESTRICTION,
];

/// The result of applying proof-backed rules to an expression.
#[derive(Clone, Debug, PartialEq)]
pub struct RulePlan {
    pub before: Expr,
    pub after: Expr,
    pub applied: Vec<u16>,
    pub proof_source: String,
    pub proof_digest: u64,
}

impl RulePlan {
    /// True when every applied rule preserved the expression value on the
    /// supplied sample inputs. A pushdown rewrite can add a node, so size is
    /// not a correctness condition.
    pub fn preserves_values(&self, samples: &[f64]) -> bool {
        samples
            .iter()
            .all(|x| self.before.eval(*x) == self.after.eval(*x))
    }
}

/// A planner bound to the proof-backed generated oracle.
pub struct RulePlanner {
    oracle: sheaf_proofs::oracle::GeneratedRules,
}

impl RulePlanner {
    /// Build a planner. A non-proof-backed oracle is rejected.
    pub fn production() -> Result<Self, String> {
        let oracle = production_oracle()?;
        if !is_proof_backed(&oracle) {
            return Err("the rule oracle is not proof-backed".into());
        }
        Ok(Self { oracle })
    }

    /// Apply exactly one rule. Missing verification is an explicit error.
    pub fn apply_once(&self, expr: &Expr, rule: u16) -> Result<Expr, RewriteError> {
        rewrite(expr, rule, &self.oracle)
    }

    /// Apply the production rules in order until no rule matches. The loop is
    /// bounded so an oscillating rule set cannot run forever.
    pub fn optimize(&self, expr: &Expr) -> RulePlan {
        let before = expr.clone();
        let mut current = expr.clone();
        let mut applied = Vec::new();
        const MAX_PASSES: usize = 8;
        for _ in 0..MAX_PASSES {
            let mut changed = false;
            for &rule in &PRODUCTION_RULES {
                if let Ok(next) = self.apply_once(&current, rule) {
                    if next != current {
                        current = next;
                        applied.push(rule);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        RulePlan {
            before,
            after: current,
            applied,
            proof_source: self.oracle.source().to_owned(),
            proof_digest: self.oracle.digest(),
        }
    }
}

/// Shortcut for the production planner.
pub fn optimize_expression(expr: &Expr) -> Result<RulePlan, String> {
    let planner = RulePlanner::production()?;
    Ok(planner.optimize(expr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_planner_applies_only_verified_rules() {
        let planner = RulePlanner::production().expect("planner");
        let expr = Expr::Restrict(
            Box::new(Expr::Colimit(Box::new(Expr::Input), Box::new(Expr::Value(2.0)))),
            3.0,
        );
        let plan = planner.optimize(&expr);
        assert!(!plan.applied.is_empty());
        assert_eq!(plan.proof_source, "lean-emitted-header");
        assert!(plan.preserves_values(&[-2.5, 0.0, 1.0, 7.25]));
    }

    #[test]
    fn an_unverified_rule_is_rejected() {
        let planner = RulePlanner::production().expect("planner");
        let error = planner.apply_once(&Expr::Input, 9999).expect_err("rejected");
        assert_eq!(error, RewriteError::Unverified(9999));
    }
}
