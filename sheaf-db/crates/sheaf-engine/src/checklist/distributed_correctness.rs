// Timestamp: 2026-12-21_13-14-30 +05:30
// Distributed correctness primitives for the shelf database.
// Each primitive is deterministic and in-process. Each failure returns a named cause.

#[path = "distributed_correctness_consensus.rs"]
pub mod consensus;
#[path = "distributed_correctness_data.rs"]
pub mod data;
#[path = "distributed_correctness_routing.rs"]
pub mod routing;
#[path = "distributed_correctness_time.rs"]
pub mod time;

pub use consensus::*;
pub use data::*;
pub use routing::*;
pub use time::*;

/// One key/value row used by the in-memory primitives.
pub type Row = (String, String);
