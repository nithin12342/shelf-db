// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/placement.rs - L3 domain and partition placement (F24, F25).
//
// The partition locator maps each BCSF partition domain to the physical L3
// domain that holds most of its cells. The cell owner table maps a cell to a
// logical core. Discovery is measured on this host, never a constant.

use sheaf_storage::bcsf::partition::Partition;
use sheaf_storage::topology::map::{CellCoreTable, PartitionLocator};
use sheaf_storage::topology::{CacheTopology, L3Domain, SystemCacheTopology, TopologyError};

/// Placement of one partition domain on one physical L3 domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionPlacement {
    pub partition: usize,
    pub cells: usize,
    pub l3_domain: usize,
}

/// Discover the host L3 domains through the storage topology port.
pub fn discover_l3_domains() -> Result<Vec<L3Domain>, TopologyError> {
    SystemCacheTopology::new().l3_domains()
}

/// Build a cell owner table that spreads cells over `cores` logical workers.
pub fn cell_core_table(cells: usize, cores: usize) -> CellCoreTable {
    let cores = cores.max(1);
    CellCoreTable::new((0..cells).map(|cell| cell % cores).collect())
}

/// Map every partition domain to its owning L3 domain.
pub fn place_partitions(
    partition: &Partition,
    cells: usize,
    cores: usize,
) -> Result<Vec<PartitionPlacement>, String> {
    let domains = discover_l3_domains().map_err(|error| error.to_string())?;
    let locator = PartitionLocator::new(&domains).map_err(|error| error.to_string())?;
    let owner = cell_core_table(cells, cores);
    let mut placements = Vec::with_capacity(partition.domains.len());
    for domain in &partition.domains {
        let l3_domain = locator
            .domain_for_partition(domain, &owner)
            .map_err(|error| error.to_string())?;
        placements.push(PartitionPlacement {
            partition: domain.id,
            cells: domain.cell_range.len(),
            l3_domain,
        });
    }
    Ok(placements)
}
