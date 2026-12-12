// Timestamp: 2026-12-12_11-27-07 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 917d27382936a58e7c95dd98f1be8340af934e66
//
// t_extract_differential.rs - production bitset operators must agree with
// the pure verification kernels used by Charon and Aeneas.

use sheaf_app::exec::frontier::Frontier;
use sheaf_verif_extract::frontier_step_mask;

fn make_frontier(vertices: usize, mask: u64) -> Frontier {
    let mut set = Frontier::new(vertices);
    for vertex in 0..vertices {
        if (mask >> vertex) & 1 == 1 {
            set.insert(vertex);
        }
    }
    set
}

#[test]
fn production_and_not_matches_extracted_frontier_step() {
    let visited_mask = 0b1011_0101u64;
    let adjacency_mask = 0b0110_1100u64;
    let visited = make_frontier(64, visited_mask);
    let adjacency = make_frontier(64, adjacency_mask);

    let mut production = adjacency.clone();
    production.and_not(&visited);
    let (extracted_next, extracted_visited) = frontier_step_mask(visited_mask, adjacency_mask);

    for vertex in 0..64 {
        assert_eq!(
            production.contains(vertex),
            (extracted_next >> vertex) & 1 == 1,
            "next frontier differs at vertex {vertex}"
        );
    }
    assert_eq!(extracted_visited, visited_mask | adjacency_mask);
    assert_eq!(extracted_next & visited_mask, 0);
}

#[test]
fn extracted_frontier_step_handles_empty_and_full_masks() {
    assert_eq!(frontier_step_mask(0, 0), (0, 0));
    let (next, updated) = frontier_step_mask(0, u64::MAX);
    assert_eq!(next, u64::MAX);
    assert_eq!(updated, u64::MAX);
}
