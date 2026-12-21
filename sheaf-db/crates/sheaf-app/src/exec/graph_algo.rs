// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/graph_algo.rs - PageRank centrality and label-propagation community
// detection for G23 and G24. Both functions iterate over the directed edges.

use std::collections::BTreeMap;

/// PageRank with damping `damping` for `iterations` steps and uniform
/// teleport. Returns one score per node in sorted node order.
pub fn pagerank(
    nodes: &[u64],
    edges: &[(u64, u64)],
    damping: f64,
    iterations: usize,
) -> BTreeMap<u64, f64> {
    if nodes.is_empty() {
        return BTreeMap::new();
    }
    let count = nodes.len() as f64;
    let mut ranks: BTreeMap<u64, f64> = nodes.iter().map(|node| (*node, 1.0 / count)).collect();
    let mut outgoing: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (from, to) in edges {
        outgoing.entry(*from).or_default().push(*to);
    }
    for _ in 0..iterations {
        let mut next: BTreeMap<u64, f64> = nodes
            .iter()
            .map(|node| (*node, (1.0 - damping) / count))
            .collect();
        let mut dangling = 0.0;
        for node in nodes {
            let rank = ranks.get(node).copied().unwrap_or(0.0);
            match outgoing.get(node) {
                Some(targets) if !targets.is_empty() => {
                    let share = damping * rank / targets.len() as f64;
                    for target in targets {
                        if let Some(slot) = next.get_mut(target) {
                            *slot += share;
                        }
                    }
                }
                _ => dangling += damping * rank,
            }
        }
        let extra = dangling / count;
        for value in next.values_mut() {
            *value += extra;
        }
        ranks = next;
    }
    ranks
}

/// Label propagation: start with one community per node. In each pass a node
/// takes the smallest label among its neighbours when that label is smaller
/// than its own. Returns the final label per node.
pub fn label_propagation(
    nodes: &[u64],
    edges: &[(u64, u64)],
    iterations: usize,
) -> BTreeMap<u64, u64> {
    let mut labels: BTreeMap<u64, u64> = nodes.iter().map(|node| (*node, *node)).collect();
    let mut neighbours: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (from, to) in edges {
        neighbours.entry(*from).or_default().push(*to);
        neighbours.entry(*to).or_default().push(*from);
    }
    for _ in 0..iterations {
        let mut changed = false;
        for node in nodes {
            let own = labels.get(node).copied().unwrap_or(*node);
            let candidate = neighbours
                .get(node)
                .into_iter()
                .flatten()
                .map(|neighbour| labels.get(neighbour).copied().unwrap_or(*neighbour))
                .min()
                .unwrap_or(own);
            if candidate < own {
                labels.insert(*node, candidate);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    labels
}
