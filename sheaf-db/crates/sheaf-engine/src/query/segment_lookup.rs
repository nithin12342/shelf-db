// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/segment_lookup.rs - production segment set lookup (F28).

use sheaf_storage::bcsf::segment::{SegmentRef, SegmentSet};

/// Result of locating a cell in a sharded segment set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocatedSegment {
    pub segment_index: usize,
    pub local_cell: u64,
    pub segment: SegmentRef,
}

/// Locate a cell before a segment read. A missing cell is an explicit error.
pub fn locate_cell(set: &SegmentSet, cell: u64) -> Result<LocatedSegment, String> {
    let (segment_index, local_cell) = set
        .locate(cell)
        .ok_or_else(|| format!("cell {cell} is outside the segment set of {} cells", set.total_cells()))?;
    let segment = set
        .segments
        .get(segment_index)
        .cloned()
        .ok_or_else(|| format!("segment index {segment_index} is absent"))?;
    Ok(LocatedSegment { segment_index, local_cell, segment })
}
