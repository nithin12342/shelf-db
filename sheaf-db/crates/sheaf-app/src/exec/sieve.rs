// Timestamp: 2026-12-11_15-33-22 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// sieve - vertex admissibility filter used by the frontier operators.

use super::frontier::Frontier;

/// Set of vertices that an expansion may admit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sieve {
    allowed: Frontier,
}

impl Sieve {
    /// Admit every vertex in a universe of `vertex_count` vertices.
    pub fn all(vertex_count: usize) -> Self {
        let mut allowed = Frontier::new(vertex_count);
        allowed.fill();
        Self { allowed }
    }

    /// Admit every vertex except the ones in `excluded`.
    pub fn from_excluded(vertex_count: usize, excluded: &Frontier) -> Self {
        let mut allowed = Frontier::new(vertex_count);
        allowed.fill();
        allowed.and_not(excluded);
        Self { allowed }
    }

    /// Report whether the sieve admits one vertex.
    pub fn permits(&self, vertex: usize) -> bool {
        self.allowed.contains(vertex)
    }

    /// Return the admitted vertices as a frontier.
    pub fn as_frontier(&self) -> &Frontier {
        &self.allowed
    }

    /// Return the size of the universe.
    pub fn vertex_count(&self) -> usize {
        self.allowed.vertex_count()
    }
}
