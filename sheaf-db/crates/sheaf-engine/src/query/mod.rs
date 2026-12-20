// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/mod.rs - query lowering, optimizer, placement, and scan wiring.

pub mod fma_scan;
pub mod fiber_bridge;
pub mod h1_quotient;
pub mod model;
pub mod morton_scan;
pub mod parallel_scan;
pub mod partition_route;
pub mod partition_sidecar;
pub mod placement;
pub mod rule_optimizer;
pub mod segment_lookup;

pub use model::{EngineRow, EngineValue, ExecutionStats, QueryDataset, QueryOutput};
