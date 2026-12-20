// Timestamp: 2026-12-20_20-31-53 +05:30
// hardware/tile_budget.rs - tile planning from probed tier capacity (F16, DC-03).

use super::topology::TierTopology;

/// The real byte shape of one segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentShape {
    pub total_bytes: u64,
    pub page_bytes: u64,
    pub partitions: usize,
}

impl SegmentShape {
    pub fn new(total_bytes: u64, partitions: usize) -> Self {
        Self { total_bytes, page_bytes: 4096, partitions: partitions.max(1) }
    }
}

/// A tile plan. `covered_bytes` always equals the input segment byte length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TilePlan {
    pub capacity_bytes: u64,
    pub tile_bytes: u64,
    pub tile_count: u64,
    pub covered_bytes: u64,
}

/// Plan tiles that each fit in the probed L3 budget.
pub fn plan_tiles(topology: &TierTopology, shape: &SegmentShape) -> Result<TilePlan, String> {
    let capacity = topology.domain_budget_bytes();
    if shape.total_bytes == 0 {
        return Ok(TilePlan { capacity_bytes: capacity, tile_bytes: 0, tile_count: 0, covered_bytes: 0 });
    }
    let page = shape.page_bytes.max(1);
    let mut tile = capacity.min(shape.total_bytes);
    if tile >= page {
        tile = (tile / page) * page;
    }
    if tile == 0 {
        tile = capacity.min(shape.total_bytes);
    }
    let tile_count = shape.total_bytes.div_ceil(tile);
    // Sum the real tile lengths so the last partial tile is counted exactly.
    let mut covered = 0u64;
    for index in 0..tile_count {
        let remaining = shape.total_bytes - index * tile;
        covered = covered.saturating_add(remaining.min(tile));
    }
    debug_assert_eq!(covered, shape.total_bytes);
    Ok(TilePlan { capacity_bytes: capacity, tile_bytes: tile, tile_count, covered_bytes: covered })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::capability::probe_host;

    #[test]
    fn tiles_cover_the_segment_and_fit_the_probed_l3() {
        let topology = TierTopology::from_host(&probe_host());
        let shape = SegmentShape::new(10 * 1024 * 1024 + 123, 3);
        let plan = plan_tiles(&topology, &shape).expect("plan");
        assert_eq!(plan.covered_bytes, shape.total_bytes);
        assert!(plan.tile_bytes <= topology.domain_budget_bytes());
        assert_eq!(plan.tile_count, shape.total_bytes.div_ceil(plan.tile_bytes));
    }
}
