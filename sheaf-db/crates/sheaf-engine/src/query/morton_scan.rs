// Timestamp: 2026-12-20_21-15-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 911f542877629a0d2e43ec1862ee3610ca4a3915
//
// query/morton_scan.rs - Morton cache tiling for scan blocks (F21).

use sheaf_native::kernel::detect;

/// One Morton-ordered scan block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MortonBlock {
    pub key: u64,
    pub row: u32,
    pub column: u32,
}

/// Encode a grid of scan blocks in Morton order and return the sorted order.
pub fn plan_morton_blocks(rows: u32, columns: u32) -> Vec<MortonBlock> {
    let backend = detect();
    let mut blocks = Vec::with_capacity((rows.min(4096) * columns.min(4096)) as usize);
    for row in 0..rows.min(4096) {
        for column in 0..columns.min(4096) {
            blocks.push(MortonBlock { key: backend.morton_encode(row, column), row, column });
        }
    }
    blocks.sort_unstable_by_key(|block| block.key);
    blocks
}

/// Decode a Morton key back to its block coordinates through the backend.
pub fn decode_block(key: u64) -> (u32, u32) {
    detect().morton_decode(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morton_blocks_round_trip_and_are_sorted() {
        let blocks = plan_morton_blocks(4, 4);
        assert_eq!(blocks.len(), 16);
        assert!(blocks.windows(2).all(|pair| pair[0].key <= pair[1].key));
        for block in blocks {
            assert_eq!(decode_block(block.key), (block.row, block.column));
        }
    }
}
