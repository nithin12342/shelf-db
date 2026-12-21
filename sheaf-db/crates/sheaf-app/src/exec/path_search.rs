// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/path_search.rs - shortest path and lowest common ancestor for G18 and
// G19. The search uses breadth-first order over the directed edge list.

use std::collections::{HashMap, VecDeque};

/// Shortest directed path from `start` to `goal` in edge count. Returns the
/// node list including both endpoints, or None when no path exists.
pub fn shortest_path(edges: &[(u64, u64)], start: u64, goal: u64) -> Option<Vec<u64>> {
    if start == goal {
        return Some(vec![start]);
    }
    let mut parents: HashMap<u64, u64> = HashMap::new();
    let mut queue = VecDeque::new();
    queue.push_back(start);
    parents.insert(start, start);
    while let Some(node) = queue.pop_front() {
        for (from, to) in edges {
            if *from != node || parents.contains_key(to) {
                continue;
            }
            parents.insert(*to, node);
            if *to == goal {
                let mut path = vec![goal];
                let mut current = goal;
                while current != start {
                    current = *parents.get(&current).expect("parent exists");
                    path.push(current);
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(*to);
        }
    }
    None
}

/// Ancestor chain from node to the root (node first, root last). A missing
/// parent ends the chain.
pub fn ancestor_chain(parents: &[(u64, Option<u64>)], node: u64) -> Vec<u64> {
    let map: HashMap<u64, Option<u64>> = parents.iter().copied().collect();
    let mut chain = Vec::new();
    let mut current = Some(node);
    while let Some(step) = current {
        if chain.contains(&step) {
            break;
        }
        chain.push(step);
        current = map.get(&step).copied().flatten();
    }
    chain
}

/// Lowest common ancestor of two nodes in a parent map. Returns None when
/// the chains share no node.
pub fn lowest_common_ancestor(
    parents: &[(u64, Option<u64>)],
    left: u64,
    right: u64,
) -> Option<u64> {
    let left_chain = ancestor_chain(parents, left);
    let right_chain = ancestor_chain(parents, right);
    left_chain
        .iter()
        .find(|node| right_chain.contains(node))
        .copied()
}
