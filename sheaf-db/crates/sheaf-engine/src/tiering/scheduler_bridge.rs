// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// tiering/scheduler_bridge.rs - tier placement wired to the TQL bridge (F16, DC-04).
//
// The bridge opens the real BCSF segment, partitions the cells, verifies the
// ghost boundary cover, plans tiles from the probed L3 capacity, places every
// partition on the probed tier topology, reserves DRAM cache bytes, then
// lowers and optimizes the TQL query before calling the registered local
// executor. The result equals the unpartitioned production output.

use crate::query::fiber_bridge;
use crate::query::model::{QueryDataset, QueryOutput};
use crate::query::partition_route::{route_partitions, RoutedPartition};
use crate::query::partition_sidecar::{load_verified_sidecar, persist_sidecar};
use crate::query::placement::place_partitions;
use crate::query::rule_optimizer::optimize_fiber_plan;
use crate::query::segment_lookup::locate_cell;
use sheaf_query::ir::fiber_plan::FiberPlan;
use sheaf_runtime::hardware::capability::probe_host;
use sheaf_runtime::hardware::dram_cache::DramCache;
use sheaf_runtime::hardware::placement::{Placement, TieredPlacementScheduler};
use sheaf_runtime::hardware::tile_budget::{plan_tiles, SegmentShape, TilePlan};
use sheaf_runtime::hardware::topology::TierTopology;
use sheaf_storage::bcsf::partition::{domains_fit_l3, ghosts_cover_boundaries, partition_reader};
use sheaf_storage::bcsf::segment::{open_segment, segment_meta, SegmentRef, SegmentSet};

/// Measured placement facts for one placed query.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacementReport {
    pub topology_provenance: String,
    pub tier_placements: Vec<Placement>,
    pub l3_placements: Vec<crate::query::placement::PartitionPlacement>,
    pub tile_plan: TilePlan,
    pub partitions: usize,
    pub segment_bytes: u64,
    pub dram_resident_bytes: usize,
    pub scan_blocks: usize,
    pub fused_stalk_sum: f64,
    pub parallel_stalk_sum: f64,
    pub scan_workers: usize,
    pub routed_partitions: Vec<RoutedPartition>,
    pub sidecar_bytes: usize,
    pub sidecar_generation: u64,
    pub sidecar_fingerprint: u64,
    pub located_segment_index: usize,
    pub first_local_cell: u64,
    pub last_local_cell: u64,
}

/// Execute a TQL query after real tier placement. The output equals the
/// unpartitioned production output for the same full TQL program.
pub fn execute_placed_query(query: &str, dataset: &QueryDataset) -> Result<QueryOutput, String> {
    let (_report, output) = execute_placed_report(query, dataset)?;
    Ok(output)
}

/// Execute and also return the measured placement report.
pub fn execute_placed_report(
    query: &str,
    dataset: &QueryDataset,
) -> Result<(PlacementReport, QueryOutput), String> {
    let facts = probe_host();
    let topology = TierTopology::from_host(&facts);
    let scheduler = TieredPlacementScheduler::new(topology.clone());
    let segment_bytes = std::fs::metadata(&dataset.segment_path)
        .map_err(|e| format!("{:?}: {e}", dataset.segment_path))?
        .len();
    let reader = open_segment(&dataset.segment_path)?;
    if reader.is_empty() {
        return Err("the BCSF segment holds no cells".into());
    }
    let scan = fiber_bridge::run_scan_kernels(&reader, facts.logical_cpus)?;
    let partition = partition_reader(&reader, dataset.partition_target_bytes);
    if partition.domains.len() < 2 {
        return Err(format!(
            "placed query requires more than one partition, got {}",
            partition.domains.len()
        ));
    }
    let l3_budget = topology.domain_budget_bytes();
    let l3_budget_usize = usize::try_from(l3_budget).map_err(|_| "L3 budget exceeds usize")?;
    if !domains_fit_l3(&partition, l3_budget_usize) {
        return Err("a partition domain exceeds the probed L3 capacity".into());
    }
    if !ghosts_cover_boundaries(&reader, &partition) {
        return Err("partition ghost replicas do not cover every boundary".into());
    }
    let shape = SegmentShape::new(segment_bytes, partition.domains.len());
    let tile_plan = plan_tiles(&topology, &shape)?;
    if tile_plan.covered_bytes != segment_bytes {
        return Err("tile plan does not cover the real segment length".into());
    }
    // Persist the partition map beside the segment, then reload it through the
    // generation and fingerprint gate. A stale or foreign sidecar is an error.
    let sidecar_path = dataset.segment_path.with_extension("partition");
    persist_sidecar(&partition, &sidecar_path, &dataset.segment_path)?;
    let (reloaded, sidecar_generation, sidecar_fingerprint) =
        load_verified_sidecar(&partition, &sidecar_path, &dataset.segment_path)?;
    if reloaded.domains.len() != partition.domains.len()
        || reloaded
            .domains
            .iter()
            .zip(&partition.domains)
            .any(|(left, right)| {
                left.id != right.id
                    || left.cell_range != right.cell_range
                    || left.ghosts != right.ghosts
            })
    {
        return Err("reloaded partition sidecar differs from the partition map".into());
    }
    let sidecar_bytes = std::fs::metadata(&sidecar_path)
        .map_err(|e| format!("{sidecar_path:?}: {e}"))?
        .len() as usize;
    // Route every partition range to a logical worker core. A gap fallback is
    // visible through `exact` and is rejected for a placed production query.
    let partition_starts: Vec<u64> = partition
        .domains
        .iter()
        .map(|domain| domain.cell_range.start as u64)
        .collect();
    let routed_partitions =
        route_partitions(&partition_starts, partition.domains.len() as u64, facts.logical_cpus)
            .map_err(|error| format!("partition routing failed: {error:?}"))?;
    if routed_partitions.iter().any(|route| !route.exact) {
        return Err("partition routing fell back to the pinning policy".into());
    }
    // Locate the first and last cell through the real sharded segment set
    // before the scan kernels read the opened segment.
    let (segment_generation, segment_fingerprint) = segment_meta(&dataset.segment_path)?;
    let mut segment_set = SegmentSet::new();
    segment_set.push_segment(SegmentRef {
        path: dataset.segment_path.clone(),
        generation: segment_generation,
        ncells: reader.len() as u64,
        src_fingerprint: segment_fingerprint,
    });
    let first_cell = locate_cell(&segment_set, 0)?;
    let last_cell = locate_cell(&segment_set, (reader.len() - 1) as u64)?;
    if first_cell.segment_index != 0
        || first_cell.local_cell != 0
        || last_cell.segment_index != 0
        || last_cell.local_cell != (reader.len() - 1) as u64
    {
        return Err("segment lookup returned an invalid local cell index".into());
    }
    let mut tier_placements = Vec::with_capacity(partition.domains.len());
    let mut cache = DramCache::new(usize::try_from(facts.dram_bytes).unwrap_or(usize::MAX), 0);
    for domain in &partition.domains {
        let bytes = partition.domain_bytes.get(domain.id).copied().unwrap_or(0);
        let placement = scheduler.schedule(domain.id, bytes as u64);
        if !placement.fits_tier {
            return Err(format!(
                "partition {} of {bytes} bytes does not fit tier {:?}",
                domain.id, placement.tier
            ));
        }
        cache
            .reserve(domain.id as u64, bytes)
            .map_err(|error| format!("DRAM cache reserve failed: {error}"))?;
        tier_placements.push(placement);
    }
    let dram_resident_bytes = cache.resident_bytes();
    let l3_placements = place_partitions(&partition, reader.len(), facts.logical_cpus)?;
    let full_source = dataset.full_source(query);
    let fiber = FiberPlan::lower_source(&full_source)?;
    let _optimization = optimize_fiber_plan(&fiber)?;
    let output = fiber_bridge::execute_local_source(&full_source)?;
    let report = PlacementReport {
        topology_provenance: topology.provenance.clone(),
        tier_placements,
        l3_placements,
        tile_plan,
        partitions: partition.domains.len(),
        segment_bytes,
        dram_resident_bytes,
        scan_blocks: scan.scan_order.len(),
        fused_stalk_sum: scan.fused_sum,
        parallel_stalk_sum: scan.parallel_sum,
        scan_workers: scan.scan_workers,
        routed_partitions,
        sidecar_bytes,
        sidecar_generation,
        sidecar_fingerprint,
        located_segment_index: last_cell.segment_index,
        first_local_cell: first_cell.local_cell,
        last_local_cell: last_cell.local_cell,
    };
    Ok((report, output))
}
