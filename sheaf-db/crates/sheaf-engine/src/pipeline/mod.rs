// Timestamp: 2026-12-21_13-14-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
//
//! Horizontal assembly line for the ShelfDB engine.
//!
//! The line has five stages and one direction:
//!
//! ```text
//! [ingress] -> stage0 -> stage1 -> stage2 -> stage3 -> stage4 -> [egress]
//!                          |          |          ^          ^
//!                          |          +----------+          |
//!                          +---------------- read path -----+
//! ```
//!
//! Stage 0 is ingress and the manifest ledger. Stage 1 is route and dispatch.
//! Stage 2 is the single writer domain engine. Stage 3 is the write ahead log
//! batcher. Stage 4 is emit and the egress pacer.
//!
//! Every ring is single producer and single consumer. Every work item is one
//! 64 byte cache line. The arena is allocated once at startup. The domain
//! engine is the only writer of domain state, so the data path has no mutex,
//! rwlock, or spinlock.

#![allow(unused_imports)]
#![allow(dead_code)]

pub mod metrics;
pub mod ring;
pub mod scheduler;
pub mod stages;
pub mod work_item;

pub use metrics::{
    begin_allocation_counting, current_core_id, end_allocation_counting, record_allocation, Metrics,
    StageMetrics, StageSnapshot, STAGE_COUNT,
};
pub use ring::{Ring, Singleflight};
pub use scheduler::{Arena, Pipeline, PipelineConfig, Span};
pub use stages::{
    is_row, stage_domain, stage_egress, stage_ingress, stage_route, stage_wal, DomainContext,
    DomainEngine, EgressPacer, ManifestLedger, Stage, WalBatch, WAL_BLOCK_BYTES,
};
pub use work_item::{
    crc32, fnv1a32, fnv1a32_update, Fnv1a32, Manifest, WorkItem, FLAG_FINGERPRINT_CHECK,
    FLAG_LEDGERED, OP_COMMIT, OP_END, OP_INSERT, OP_READ, OP_ROW, OP_STATE_FRESH, OP_WAL,
};
