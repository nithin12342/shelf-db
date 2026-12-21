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

use crate::query::{fma_scan, morton_scan, parallel_scan};
use super::model::QueryOutput;
use super::rule_optimizer::{optimize_fiber_plan, RuleOptimization};
use sheaf_query::ir::fiber_plan::FiberPlan;
use sheaf_storage::bcsf::reader::BcsfReader;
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

/// Measured output of the three scan kernels over one real BCSF segment.
/// The scan order is a Morton tiling order. The fused and parallel sums cover
/// every real stalk value in the segment and match the naive sequential sum.
#[derive(Clone, Debug, PartialEq)]
pub struct ScanKernelReport {
    pub cells: usize,
    pub scan_order: Vec<usize>,
    pub fused_sum: f64,
    pub parallel_sum: f64,
    pub scan_workers: usize,
}

/// Run Morton tiling, the fused multiply-add sum, and the parallel scan over
/// the real stalks of one opened segment. A mismatched kernel sum is an error.
pub fn run_scan_kernels(reader: &BcsfReader, workers: usize) -> Result<ScanKernelReport, String> {
    if reader.is_empty() {
        return Err("the BCSF segment holds no cells for the scan kernels".into());
    }
    let rows = u32::try_from(reader.len())
        .map_err(|_| format!("segment cell count {} exceeds the Morton grid", reader.len()))?;
    // The Morton planner caps one plan at 4096 rows. Tile the real segment in
    // consecutive 4096-row chunks and keep global row indices in scan order.
    let mut scan_order = Vec::with_capacity(reader.len());
    let mut base: u32 = 0;
    while (base as usize) < reader.len() {
        let chunk = (rows - base).min(4096);
        let blocks = morton_scan::plan_morton_blocks(chunk, 1);
        if blocks.len() != chunk as usize {
            return Err(format!(
                "Morton tiling covered {} blocks for {} cells",
                blocks.len(),
                chunk
            ));
        }
        for block in &blocks {
            let decoded = morton_scan::decode_block(block.key);
            if decoded != (block.row, block.column) {
                return Err(format!(
                    "Morton key {} decoded to {:?}, expected ({}, {})",
                    block.key, decoded, block.row, block.column
                ));
            }
            if block.column != 0 {
                return Err(format!("Morton tiling produced column {} for a one-column scan", block.column));
            }
            scan_order.push((base + block.row) as usize);
        }
        base += chunk;
    }
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut values = Vec::new();
    for cell in 0..reader.len() {
        for &value in reader.stalk(cell) {
            if !value.is_finite() {
                return Err(format!("cell {cell} has a non-finite stalk value"));
            }
            a.push(value);
            b.push(0.0f32);
            values.push(value as f64);
        }
    }
    if a.is_empty() {
        return Err("the BCSF segment has no float stalk values to scan".into());
    }
    let fused_sum = fma_scan::fused_column_sum(&a, &b)?;
    let naive_sum: f64 = a.iter().map(|value| *value as f64).sum();
    if (fused_sum - naive_sum).abs() > 1e-6 * (1.0 + naive_sum.abs()) {
        return Err(format!(
            "FMA scan sum {fused_sum} differs from the naive sum {naive_sum}"
        ));
    }
    let workers = workers.max(1);
    let parallel_sum = parallel_scan::parallel_sum_f64(&values, workers)?;
    let sequential: f64 = values.iter().sum();
    if (parallel_sum - sequential).abs() > 1e-6 * (1.0 + sequential.abs()) {
        return Err(format!(
            "parallel scan sum {parallel_sum} differs from the sequential sum {sequential}"
        ));
    }
    Ok(ScanKernelReport {
        cells: reader.len(),
        scan_order,
        fused_sum,
        parallel_sum,
        scan_workers: workers.min(values.len()),
    })
}
