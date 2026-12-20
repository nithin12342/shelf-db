// Timestamp: 2026-12-20_21-34-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// sharding/mod.rs - open-cover sharding, recovery, fan-out, glue, replication,
// and agreement modules.

pub mod agreement;
pub mod distributed_lock;
pub mod fanout;
pub mod ghost_persist;
pub mod glue;
pub mod manifest;
pub mod recovery;
pub mod replication;

pub use agreement::{check_boundary_agreement, BoundaryAgreement, BoundaryCertificate};
pub use distributed_lock::{acquire_distributed_lock, DistributedLock};
pub use fanout::{execute_sharded, ShardQueryResult};
pub use glue::{conflict_cells, glue_manifest, glue_shards, ShardingConflict};
pub use manifest::{persist_and_reload, read_manifest};
pub use recovery::{recover_shard, replicate_and_recover, RecoveryConfig, RecoveryReport, RecoveredShard};
pub use replication::{replicate_deltas, ReplicationReport};
