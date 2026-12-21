// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/mod.rs - measured host facts and tier planning (F15-F20, F24-F26).

pub mod calibration;
pub mod capability;
pub mod dram_cache;
pub mod eviction;
pub mod partition_route;
pub mod placement;
#[cfg(target_os = "linux")]
pub mod probe_linux;
#[cfg(not(any(windows, target_os = "linux")))]
pub mod probe_unsupported;
#[cfg(windows)]
pub mod probe_windows;
pub mod tile_budget;
pub mod topology;

pub use calibration::verify_nvme_block;
pub use capability::{probe_host, Capability, HardwareProbe, HostFacts};
pub use dram_cache::{CacheEntry, CacheError, DramCache};
pub use eviction::{choose_victims, EvictionError};
pub use partition_route::PartitionRouter;
pub use placement::{Placement, TieredPlacementScheduler};
pub use tile_budget::{plan_tiles, SegmentShape, TilePlan};
pub use topology::{Tier, TierTopology};
