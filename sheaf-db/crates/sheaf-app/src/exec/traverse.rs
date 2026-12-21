// Timestamp: 2026-12-21_09-29-08 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
//
// exec/traverse.rs - multi-table, recursive, variable-length, and hierarchical
// traversal for G15, G16, G17, G20, G21, G22, and G32. All edges are directed
// pairs over u64 node ids. Every result is derived from the edge list.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// Directed adjacency list in sorted order.
pub fn adjacency(edges: &[(u64, u64)]) -> BTreeMap<u64, Vec<u64>> {
    let mut map: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (from, to) in edges {
        let entry = map.entry(*from).or_default();
        if !entry.contains(to) {
            entry.push(*to);
        }
    }
    for targets in map.values_mut() {
        targets.sort();
    }
    map
}

/// All nodes that appear in any edge, either as source or target.
pub fn nodes(edges: &[(u64, u64)]) -> BTreeSet<u64> {
    edges.iter().flat_map(|(a, b)| [*a, *b]).collect()
}

/// Recursive reachability (recursive CTE / CONNECT BY) from one start node.
pub fn reachable(edges: &[(u64, u64)], start: u64) -> BTreeSet<u64> {
    let adj = adjacency(edges);
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while let Some(node) = queue.pop_front() {
        if !seen.insert(node) {
            continue;
        }
        if let Some(targets) = adj.get(&node) {
            for target in targets {
                queue.push_back(*target);
            }
        }
    }
    seen
}

/// Variable-length path enumeration: every simple path from `start` with
/// edge length in [min_hops, max_hops].
pub fn variable_length_paths(
    edges: &[(u64, u64)],
    start: u64,
    min_hops: usize,
    max_hops: usize,
) -> Vec<Vec<u64>> {
    let adj = adjacency(edges);
    let mut out = Vec::new();
    let mut path = vec![start];
    fn walk(
        adj: &BTreeMap<u64, Vec<u64>>,
        path: &mut Vec<u64>,
        min_hops: usize,
        max_hops: usize,
        out: &mut Vec<Vec<u64>>,
    ) {
        let depth = path.len() - 1;
        if depth >= min_hops {
            out.push(path.clone());
        }
        if depth >= max_hops {
            return;
        }
        let current = *path.last().expect("path has a node");
        for target in adj.get(&current).into_iter().flatten() {
            if path.contains(target) {
                continue;
            }
            path.push(*target);
            walk(adj, path, min_hops, max_hops, out);
            path.pop();
        }
    }
    walk(&adj, &mut path, min_hops, max_hops, &mut out);
    out
}

/// Depth of every node in a rooted tree (parent -> child edges), starting at
/// root depth 0. Unreachable nodes are absent.
pub fn depth_map(edges: &[(u64, u64)], root: u64) -> BTreeMap<u64, usize> {
    let adj = adjacency(edges);
    let mut depths = BTreeMap::new();
    let mut queue = VecDeque::new();
    queue.push_back((root, 0usize));
    while let Some((node, depth)) = queue.pop_front() {
        if depths.contains_key(&node) {
            continue;
        }
        depths.insert(node, depth);
        if let Some(children) = adj.get(&node) {
            for child in children {
                queue.push_back((*child, depth + 1));
            }
        }
    }
    depths
}

/// Leaf nodes: nodes with no outgoing edge.
pub fn leaves(edges: &[(u64, u64)]) -> BTreeSet<u64> {
    let adj = adjacency(edges);
    nodes(edges)
        .into_iter()
        .filter(|node| adj.get(node).map_or(true, |targets| targets.is_empty()))
        .collect()
}

/// Hierarchical rollup: sum each node's value into itself and every ancestor
/// reachable by reversed edges. Returns a map with every rolled-up total.
pub fn rollup(edges: &[(u64, u64)], values: &HashMap<u64, f64>) -> BTreeMap<u64, f64> {
    let reverse: Vec<(u64, u64)> = edges.iter().map(|(parent, child)| (*child, *parent)).collect();
    let mut totals = BTreeMap::new();
    for (node, value) in values {
        for ancestor in reachable(&reverse, *node) {
            *totals.entry(ancestor).or_insert(0.0) += *value;
        }
    }
    totals
}

/// Return every cycle back edge found by a depth-first walk. An empty result
/// proves the edge list is acyclic.
pub fn cycle_edges(edges: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let adj = adjacency(edges);
    let mut state: HashMap<u64, u8> = HashMap::new();
    let mut cycles = Vec::new();
    fn visit(
        node: u64,
        adj: &BTreeMap<u64, Vec<u64>>,
        state: &mut HashMap<u64, u8>,
        cycles: &mut Vec<(u64, u64)>,
    ) {
        state.insert(node, 1);
        for target in adj.get(&node).into_iter().flatten() {
            match state.get(target).copied().unwrap_or(0) {
                1 => cycles.push((node, *target)),
                0 => visit(*target, adj, state, cycles),
                _ => {}
            }
        }
        state.insert(node, 2);
    }
    for node in nodes(edges) {
        if state.get(&node).copied().unwrap_or(0) == 0 {
            visit(node, &adj, &mut state, &mut cycles);
        }
    }
    cycles
}

/// Lookup join (G32): nest every right row under each matching left key.
pub fn graph_lookup(
    left_keys: &[(u64, u64)],
    right: &[(u64, u64)],
) -> BTreeMap<u64, Vec<u64>> {
    let mut out: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (node, key) in left_keys {
        let matches: Vec<u64> = right
            .iter()
            .filter(|(r_key, _)| r_key == key)
            .map(|(_, r_value)| *r_value)
            .collect();
        out.insert(*node, matches);
    }
    out
}
