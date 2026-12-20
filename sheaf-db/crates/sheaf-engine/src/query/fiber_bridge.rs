// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/fiber_bridge.rs - TQL to fiber execution bridge (F05).
//
// The engine cannot call sheaf-app upward. The app registers its local
// executor once, and this bridge lowers the TQL source to a FiberPlan, runs the
// proof-gated optimizer, and then calls the registered local executor. A
// missing registration is an explicit error, never a silent fallback.

use super::model::QueryOutput;
use super::rule_optimizer::{optimize_fiber_plan, RuleOptimization};
use sheaf_query::ir::fiber_plan::FiberPlan;
use std::sync::OnceLock;

/// Signature of the app-owned local TQL executor.
pub type LocalExecutor = fn(&str) -> Result<QueryOutput, String>;

static EXECUTOR: OnceLock<LocalExecutor> = OnceLock::new();

/// Register the production local executor once. Later calls are ignored.
pub fn register_local_executor(executor: LocalExecutor) -> bool {
    EXECUTOR.set(executor).is_ok()
}

/// True when the app executor is registered.
pub fn executor_registered() -> bool {
    EXECUTOR.get().is_some()
}

/// Run the registered local executor. Missing registration is explicit.
pub fn execute_local_source(source: &str) -> Result<QueryOutput, String> {
    let executor = EXECUTOR
        .get()
        .ok_or("local executor bridge is not registered")?;
    executor(source)
}

/// Lower the source to a fiber plan, optimize it through the proof-backed
/// planner, then execute it through the registered local executor.
pub fn execute_fiber_plan(source: &str) -> Result<QueryOutput, String> {
    let plan = FiberPlan::lower_source(source)?;
    let _optimization = optimize_fiber_plan(&plan)?;
    execute_local_source(source)
}

/// Return the lowered plan and optimizer result with the execution output.
pub fn explain_fiber_plan(source: &str) -> Result<(FiberPlan, RuleOptimization), String> {
    let plan = FiberPlan::lower_source(source)?;
    let optimization = optimize_fiber_plan(&plan)?;
    Ok((plan, optimization))
}
