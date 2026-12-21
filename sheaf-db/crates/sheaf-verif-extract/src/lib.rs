// Timestamp: 2026-12-11_19-53-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
//
// sheaf-verif-extract - pure functions for Aeneas extraction. No raw unsafe,
// no inline assembly, and no C foreign function interface calls.

/// Production contracts beyond the 7 extracted helpers (F29).
pub mod production_contracts;

/// Compute the byte offset of one SoA cell. Return None on overflow.
pub fn cell_byte_offset(header_size: u64, index: u64, stride: u64) -> Option<u64> {
    let payload = index.checked_mul(stride)?;
    header_size.checked_add(payload)
}

/// Intersect two incidence masks with the target mask.
pub fn pullback_mask_intersect(mask_r: u64, mask_s: u64, incidence_t: u64) -> u64 {
    (mask_r & mask_s) & incidence_t
}

/// Closed-form SO(2) Cayley numerator and denominator. Return None when the
/// inputs are both zero or any intermediate value overflows.
pub fn cayley_so2_rational(theta_num: i64, theta_den: i64) -> Option<(i64, i64, i64)> {
    cayley_so2_rational_num_den(theta_num, theta_den)
}

/// Named variant used by the formal verification pipeline.
pub fn cayley_so2_rational_num_den(theta_num: i64, theta_den: i64) -> Option<(i64, i64, i64)> {
    let num_sq = theta_num.checked_mul(theta_num)?;
    let den_sq = theta_den.checked_mul(theta_den)?;
    let denominator = num_sq.checked_add(den_sq)?;
    if denominator == 0 {
        return None;
    }
    let cosine = num_sq.checked_sub(den_sq)?;
    let sine = theta_num.checked_mul(theta_den)?.checked_mul(2)?;
    Some((cosine, sine, denominator))
}

/// Compute the slab offset of one monotonic temporal 1-cell. Return None on
/// overflow.
pub fn temporal_1cell_offset(base_offset: u64, tick_index: u64, stride: u64) -> Option<u64> {
    let step = tick_index.checked_mul(stride)?;
    base_offset.checked_add(step)
}

/// Local cocycle residual. Zero means the two local values agree.
pub fn gluing_cocycle_residual(local_a: u64, local_b: u64) -> u64 {
    if local_a == local_b {
        0
    } else {
        1
    }
}

/// One frontier expansion step. The returned pair is
/// `(next_frontier, updated_visited)`. The new frontier is disjoint from the
/// old visited set, and the updated visited set is the union of both.
pub fn frontier_step_mask(visited: u64, adjacency_row: u64) -> (u64, u64) {
    let next_frontier = adjacency_row & !visited;
    (next_frontier, visited | adjacency_row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_reject_overflow() {
        assert_eq!(cell_byte_offset(u64::MAX, 2, 1), None);
        assert_eq!(temporal_1cell_offset(u64::MAX, 1, 1), None);
        assert_eq!(cell_byte_offset(64, 3, 16), Some(112));
    }

    #[test]
    fn masks_and_cocycle_follow_their_definitions() {
        assert_eq!(pullback_mask_intersect(0b1100, 0b1010, 0b1000), 0b1000);
        assert_eq!(gluing_cocycle_residual(7, 7), 0);
        assert_ne!(gluing_cocycle_residual(7, 8), 0);
    }

    #[test]
    fn frontier_step_is_disjoint_and_monotonic() {
        let visited = 0b1010u64;
        let adjacency = 0b0110u64;
        let (next, updated) = frontier_step_mask(visited, adjacency);
        assert_eq!(next, 0b0100);
        assert_eq!(next & visited, 0);
        assert_eq!(updated, visited | adjacency);
    }

    #[test]
    fn cayley_is_none_at_zero_and_some_otherwise() {
        assert_eq!(cayley_so2_rational(0, 0), None);
        assert_eq!(cayley_so2_rational(1, 0), Some((1, 0, 1)));
    }
}
