// Timestamp: 2026-12-11_15-33-22 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// frontier_algorithm - layered frontier expansion with typed failure causes.
// The Rust reference backend is named "prototype". The native Zig backend is
// selected only by an explicit caller request and never by a silent fallback.

use super::frontier::Frontier;
use super::incidence_csr::IncidenceCsr;
use super::sieve::Sieve;

/// Largest universe that the word-based frontier can address in this build.
pub const MAX_UNIVERSE: usize = 1_048_576;

/// Named cause for the absent native expansion kernel.
pub const NATIVE_BACKEND_CAUSE: &str = "Zig static library libfrontier_expand.a is not linked: sheaf-app has no build.rs link directive and no compiled static library in this build";

/// Explicit backend choice. No backend is chosen implicitly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// Rust reference backend. Named "prototype" in logs and errors.
    Prototype,
    /// Native expansion kernel written in Zig 0.17.0.
    NativeZig,
}

impl Backend {
    /// Return the stable name of the backend.
    pub fn as_str(&self) -> &'static str {
        match self {
            Backend::Prototype => "prototype",
            Backend::NativeZig => "native-zig",
        }
    }
}

/// Typed reason why a frontier operation can not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsupported {
    /// The requested backend is not linked into this build.
    BackendUnavailable { cause: &'static str },
    /// The requested depth exceeds the largest simple path in the universe.
    DepthLimitExceeded { limit: usize, requested: usize },
    /// The universe exceeds the addressable word range.
    UniverseTooLarge { vertices: usize, max: usize },
}

/// One expansion layer and the work that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpansionResult {
    /// Vertices admitted by this expansion.
    pub frontier: Frontier,
    /// Number of layers that the operation processed.
    pub depth: usize,
    /// Number of unsigned 64-bit words scanned by set operations.
    pub word_ops: u64,
    /// Number of adjacency entries read.
    pub incidence_touches: u64,
}

/// Report whether the native Zig expansion kernel is linked in this build.
pub fn native_backend_available() -> Result<(), Unsupported> {
    Err(native_backend_unavailable())
}

fn native_backend_unavailable() -> Unsupported {
    Unsupported::BackendUnavailable {
        cause: NATIVE_BACKEND_CAUSE,
    }
}

fn check_universe(vertex_count: usize) -> Result<(), Unsupported> {
    if vertex_count > MAX_UNIVERSE {
        return Err(Unsupported::UniverseTooLarge {
            vertices: vertex_count,
            max: MAX_UNIVERSE,
        });
    }
    Ok(())
}

fn check_shape(
    incidence: &IncidenceCsr,
    sieve: &Sieve,
    frontier: &Frontier,
) {
    assert_eq!(
        incidence.vertex_count(),
        sieve.vertex_count(),
        "sieve and incidence universes differ"
    );
    assert_eq!(
        incidence.vertex_count(),
        frontier.vertex_count(),
        "frontier and incidence universes differ"
    );
}

/// Compute one layer with the explicitly named prototype backend.
fn expand_prototype(
    incidence: &IncidenceCsr,
    sieve: &Sieve,
    frontier: &Frontier,
    visited: &Frontier,
) -> ExpansionResult {
    check_shape(incidence, sieve, frontier);
    let mut candidates = Frontier::new(incidence.vertex_count());
    let mut incidence_touches = 0u64;
    for vertex in frontier.set_bits() {
        for &neighbor in incidence.neighbors(vertex) {
            incidence_touches += 1;
            candidates.insert(neighbor);
        }
    }
    candidates.intersect_with(sieve.as_frontier());
    candidates.and_not(visited);
    let word_ops = 2u64 * candidates.word_count() as u64;
    ExpansionResult {
        frontier: candidates,
        depth: 1,
        word_ops,
        incidence_touches,
    }
}

/// Compute `next = (neighbors(frontier) and sieve) and not visited`.
///
/// The prototype backend runs the Rust reference implementation. The native
/// backend returns `Unsupported::BackendUnavailable` when the Zig static
/// library is absent. The operation never substitutes one backend for the
/// other without an explicit caller request.
pub fn anti_semi_join(
    incidence: &IncidenceCsr,
    sieve: &Sieve,
    frontier: &Frontier,
    visited: &Frontier,
    backend: Backend,
) -> Result<ExpansionResult, Unsupported> {
    check_universe(incidence.vertex_count())?;
    check_shape(incidence, sieve, frontier);
    match backend {
        Backend::Prototype => Ok(expand_prototype(incidence, sieve, frontier, visited)),
        Backend::NativeZig => Err(native_backend_unavailable()),
    }
}

/// Expand seed vertices layer by layer until the frontier is empty or depth runs out.
///
/// The first layer uses the seed vertices already admitted by the sieve. Each
/// later layer excludes vertices that an earlier layer visited. A requested
/// depth above the universe size is rejected as `DepthLimitExceeded`.
pub fn frontier_bfs(
    incidence: &IncidenceCsr,
    sieve: &Sieve,
    seeds: &Frontier,
    max_depth: usize,
    backend: Backend,
) -> Result<ExpansionResult, Unsupported> {
    let vertex_count = incidence.vertex_count();
    check_universe(vertex_count)?;
    if max_depth > vertex_count {
        return Err(Unsupported::DepthLimitExceeded {
            limit: vertex_count,
            requested: max_depth,
        });
    }
    check_shape(incidence, sieve, seeds);

    let mut visited = Frontier::new(vertex_count);
    visited.union_with(seeds);
    visited.intersect_with(sieve.as_frontier());
    let mut current = visited.clone();
    let mut total_word_ops = 0u64;
    let mut total_touches = 0u64;
    let mut depth = 0usize;

    while depth < max_depth && !current.is_empty() {
        let layer = anti_semi_join(incidence, sieve, &current, &visited, backend)?;
        total_word_ops += layer.word_ops;
        total_touches += layer.incidence_touches;
        depth += 1;
        if layer.frontier.is_empty() {
            break;
        }
        visited.union_with(&layer.frontier);
        current = layer.frontier;
    }

    Ok(ExpansionResult {
        frontier: current,
        depth,
        word_ops: total_word_ops,
        incidence_touches: total_touches,
    })
}
