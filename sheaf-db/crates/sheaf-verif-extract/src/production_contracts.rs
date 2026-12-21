// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// production_contracts.rs - production contracts beyond the 7 extracted
// helpers (F29). Each pure function mirrors one theorem in
// proofs/after-code-lean-verification/AfterCodeVerification/Contracts.lean.
// The Lean proofs cover these exact arithmetic and boolean relations.

/// A request is valid when the language is `tql` and the query fits the limit.
pub fn request_valid(language: &str, query_len: usize, max_request_bytes: usize) -> bool {
    language == "tql" && query_len <= max_request_bytes
}

/// A fiber plan step count fits when the work stays inside the budget.
pub fn plan_fits(step_count: usize, max_work: usize) -> bool {
    step_count <= max_work
}

/// The next plan step is accepted when it stays within max_work.
pub fn plan_step_fits(step_count: usize, max_work: usize) -> bool {
    step_count <= max_work
}

/// A WAL frame applies exactly when its sequence is the next one.
pub fn wal_sequence_next(frame_sequence: u64, last_applied: u64) -> bool {
    frame_sequence == last_applied.saturating_add(1)
}

/// A XOR section delta is invertible: applying it twice returns the input.
pub fn xor_delta_round_trip(base: u64, delta: u64) -> bool {
    ((base ^ delta) ^ delta) == base
}

/// Every cell has at least one owning shard when each cell row is nonempty.
pub fn cover_complete(cell_count: usize, owners_per_cell: &[usize]) -> bool {
    if owners_per_cell.len() != cell_count {
        return false;
    }
    owners_per_cell.iter().all(|count| *count > 0)
}

/// A boundary ghost agrees with its owner when both carry the same value.
pub fn ghost_agrees(owner: u64, ghost: u64) -> bool {
    owner == ghost
}

/// Two local values agree when their cocycle residual is zero.
pub fn gluing_residual(local_a: u64, local_b: u64) -> u64 {
    if local_a == local_b { 0 } else { 1 }
}

/// A tile fits in a tier when its byte length is at most the tier capacity.
pub fn tile_fits(tile_bytes: u64, capacity_bytes: u64) -> bool {
    tile_bytes <= capacity_bytes
}

/// A set of tile lengths covers a segment when their sum is at least the
/// segment byte length.
pub fn tiles_cover(segment_bytes: u64, tile_lengths: &[u64]) -> bool {
    tile_lengths
        .iter()
        .try_fold(0u64, |sum, length| sum.checked_add(*length))
        .map(|covered| covered >= segment_bytes)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_contract_accepts_tql_within_limit_only() {
        assert!(request_valid("tql", 10, 65_536));
        assert!(!request_valid("sql", 10, 65_536));
        assert!(!request_valid("tql", 65_537, 65_536));
    }

    #[test]
    fn fiber_plan_contract_accepts_within_budget() {
        assert!(plan_fits(4, 10));
        assert!(!plan_fits(11, 10));
    }

    #[test]
    fn wal_contract_accepts_next_sequence_and_reversible_delta() {
        assert!(wal_sequence_next(8, 7));
        assert!(!wal_sequence_next(9, 7));
        assert!(xor_delta_round_trip(0xAA, 0x55));
    }

    #[test]
    fn sharding_contract_requires_owner_and_agreement() {
        assert!(cover_complete(3, &[1, 2, 1]));
        assert!(!cover_complete(3, &[1, 0, 1]));
        assert!(ghost_agrees(42, 42));
        assert_eq!(gluing_residual(42, 42), 0);
        assert_ne!(gluing_residual(42, 43), 0);
    }

    #[test]
    fn tier_contract_requires_fit_and_coverage() {
        assert!(tile_fits(4096, 4096));
        assert!(!tile_fits(4097, 4096));
        assert!(tiles_cover(8192, &[4096, 4096]));
        assert!(!tiles_cover(8193, &[4096, 4096]));
    }
}
