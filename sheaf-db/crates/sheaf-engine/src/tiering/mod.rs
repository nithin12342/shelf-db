// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// tiering/mod.rs - tier placement, cache accounting, and tier backends.

pub mod backends;
pub mod cache;
pub mod scheduler_bridge;

pub use backends::{verify_tier_io, TierIoReport};
pub use cache::TierCache;
pub use scheduler_bridge::{execute_placed_query, execute_placed_report, PlacementReport};
