// Timestamp: 2026-12-23_20-21-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// metadata_filters.rs - Rust metadata filter contracts matching:
//   - Zig `native/storage-zig/src/metadata/bcsf_block.zig` (4D bounding-box pushdown)
//   - C++23 `native/kernel-cpp/src/metadata/validity.cpp` (64-bit validity bitmasks)

/// Closed 4D bounding box used to prune disjoint blocks before reading payloads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox4D {
    pub min: [f32; 4],
    pub max: [f32; 4],
    pub dims: usize,
}

impl BBox4D {
    pub fn new(mins: &[f32], maxs: &[f32]) -> Result<Self, String> {
        if mins.is_empty() || mins.len() > 4 || mins.len() != maxs.len() {
            return Err("BBox4D requires 1..=4 matching min/max dimensions".into());
        }
        let mut lo = [f32::NEG_INFINITY; 4];
        let mut hi = [f32::INFINITY; 4];
        for d in 0..mins.len() {
            if mins[d] > maxs[d] {
                return Err(format!("inverted bounding box on dim {d}"));
            }
            lo[d] = mins[d];
            hi[d] = maxs[d];
        }
        Ok(Self { min: lo, max: hi, dims: mins.len() })
    }

    /// True iff `query` intersects `self` on every active dimension.
    /// Matches Zig `sheaf_bcsf_block_matches` (closed intervals).
    pub fn matches(&self, query: &BBox4D) -> bool {
        if self.dims == 0 || self.dims > 4 || query.dims != self.dims {
            return false;
        }
        for d in 0..self.dims {
            if query.max[d] < self.min[d] || query.min[d] > self.max[d] {
                return false;
            }
        }
        true
    }
}

/// Compact values selected by a little-endian 64-bit validity bitmask.
/// Word `i` covers slots `64*i .. 64*i+63`, matching C++23 `sheaf_compact_valid`.
pub fn compact_valid_bits(values: &[f32], mask_bits: &[u64]) -> Result<Vec<f32>, String> {
    let needed_words = values.len().div_ceil(64);
    if mask_bits.len() < needed_words {
        return Err(format!(
            "validity mask has {} words, needs at least {}",
            mask_bits.len(),
            needed_words
        ));
    }
    let mut out = Vec::with_capacity(values.len());
    for (i, &v) in values.iter().enumerate() {
        let word = mask_bits[i / 64];
        if ((word >> (i % 64)) & 1) == 1 {
            out.push(v);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bbox4d_accepts_overlap_and_prunes_disjoint_blocks() {
        let block = BBox4D::new(&[0.0, 10.0], &[5.0, 20.0]).unwrap();
        let hit = BBox4D::new(&[4.0, 19.0], &[9.0, 30.0]).unwrap();
        let miss = BBox4D::new(&[6.0, 10.0], &[9.0, 20.0]).unwrap();
        let touch = BBox4D::new(&[5.0, 20.0], &[8.0, 25.0]).unwrap();
        assert!(block.matches(&hit));
        assert!(!block.matches(&miss));
        assert!(block.matches(&touch));
        assert!(BBox4D::new(&[10.0], &[5.0]).is_err());
    }

    #[test]
    fn validity_bitmask_compacts_selected_slots() {
        let values = [10.0f32, 20.0, 30.0, 40.0, 50.0];
        let mask = [0b10101u64]; // slots 0, 2, 4
        let out = compact_valid_bits(&values, &mask).unwrap();
        assert_eq!(out, vec![10.0, 30.0, 50.0]);
        assert!(compact_valid_bits(&values, &[]).is_err());
    }
}
