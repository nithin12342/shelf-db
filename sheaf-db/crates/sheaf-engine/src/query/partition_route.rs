// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/partition_route.rs - partition to worker core routing (F26).

use sheaf_runtime::hardware::partition_route::PartitionRouter;
use sheaf_runtime::nerve_partition_map::IndexError;

/// Route partition identifiers to logical worker cores.
pub fn build_router(
    partition_starts: &[u64],
    cores: usize,
) -> Result<PartitionRouter, IndexError> {
    let routes: Vec<(u64, usize)> = partition_starts
        .iter()
        .enumerate()
        .map(|(index, start)| (*start, index % cores.max(1)))
        .collect();
    PartitionRouter::from_routes(&routes, cores)
}

/// One route result with the explicit exact flag from the router.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoutedPartition {
    pub partition: u64,
    pub core: usize,
    pub exact: bool,
}

/// Route every partition through the real partition router.
pub fn route_partitions(
    partition_starts: &[u64],
    partitions: u64,
    cores: usize,
) -> Result<Vec<RoutedPartition>, IndexError> {
    let router = build_router(partition_starts, cores)?;
    Ok((0..partitions)
        .map(|partition| {
            let (core, exact) = router.route(partition);
            RoutedPartition { partition, core, exact }
        })
        .collect())
}
