// Timestamp: 2026-12-11_15-33-22 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// incidence_csr - compressed adjacency for an unweighted incidence graph.

use std::collections::BTreeSet;

/// Compressed adjacency that stores the sorted outgoing neighbours of each vertex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncidenceCsr {
    vertex_count: usize,
    offsets: Vec<usize>,
    adjacency: Vec<usize>,
}

impl IncidenceCsr {
    /// Build compressed adjacency from directed edges over `vertex_count` vertices.
    pub fn from_edges(vertex_count: usize, edges: &[(usize, usize)]) -> Self {
        let mut unique: BTreeSet<(usize, usize)> = BTreeSet::new();
        for &(from, to) in edges {
            assert!(
                from < vertex_count && to < vertex_count,
                "edge ({}, {}) is outside a universe of {} vertices",
                from,
                to,
                vertex_count
            );
            unique.insert((from, to));
        }

        let mut offsets = vec![0usize; vertex_count + 1];
        for (from, _) in &unique {
            offsets[*from + 1] += 1;
        }
        for vertex in 0..vertex_count {
            offsets[vertex + 1] += offsets[vertex];
        }

        let mut adjacency = vec![0usize; offsets[vertex_count]];
        let mut cursor = offsets.clone();
        for (from, to) in unique {
            adjacency[cursor[from]] = to;
            cursor[from] += 1;
        }

        Self {
            vertex_count,
            offsets,
            adjacency,
        }
    }

    /// Return the sorted outgoing neighbours of one vertex.
    pub fn neighbors(&self, vertex: usize) -> &[usize] {
        assert!(
            vertex < self.vertex_count,
            "vertex {} is outside a universe of {} vertices",
            vertex,
            self.vertex_count
        );
        &self.adjacency[self.offsets[vertex]..self.offsets[vertex + 1]]
    }

    /// Return the size of the universe.
    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// Return the number of unique directed edges.
    pub fn edge_count(&self) -> usize {
        self.adjacency.len()
    }

    /// Return the compressed offset array.
    pub fn offsets(&self) -> &[usize] {
        &self.offsets
    }

    /// Return the compressed adjacency array.
    pub fn adjacency(&self) -> &[usize] {
        &self.adjacency
    }
}
