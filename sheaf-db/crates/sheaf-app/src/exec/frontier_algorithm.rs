// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// frontier_algorithm - layered frontier expansion with typed failure causes.
// The Rust reference backend is named "prototype". The native Zig backend is
// selected by an explicit caller request. Its archive is linked by build.rs,
// so an absent kernel is a link error and never a runtime fallback.

use super::frontier::Frontier;
use super::incidence_csr::IncidenceCsr;
use super::sieve::Sieve;

/// Largest universe that the word-based frontier can address in this build.
pub const MAX_UNIVERSE: usize = 1_048_576;

/// ABI version pinned by the Rust tier for the linked Zig archive.
pub const ZIG_ABI_VERSION: u32 = 1;

/// Success status returned by every Zig kernel entry point.
pub const ZIG_OK: i32 = 0;

// C ABI of the static archive that build.rs links into this crate.
//
// These declarations are the only path from Rust to native code. build.rs
// compiles the Zig sources and fails the build when the archive is absent.
// The link attribute makes the requirement travel with the crate, including
// when the declarations are included by path into an integration test.
#[link(name = "sheaf_zig", kind = "static")]
extern "C" {
    fn sheaf_zig_abi_version() -> u32;
    fn sheaf_zig_frontier_layer(
        frontier_words: *const u64,
        sieve_words: *const u64,
        visited_words: *const u64,
        offsets: *const usize,
        adjacency: *const usize,
        word_count: usize,
        vertex_count: usize,
        adjacency_count: usize,
        out_words: *mut u64,
        out_word_ops: *mut u64,
        out_incidence_touches: *mut u64,
    ) -> i32;
    fn sheaf_zig_pullback_sieve(
        excluded_words: *const u64,
        out_words: *mut u64,
        word_count: usize,
        vertex_count: usize,
    ) -> i32;
}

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

/// Report the ABI version of the linked Zig archive.
///
/// build.rs links the archive, so this call always reaches native code. A
/// missing archive is a link error, never a runtime availability result.
pub fn native_zig_abi_version() -> u32 {
    unsafe { sheaf_zig_abi_version() }
}

/// Report that the native backend is present.
///
/// The static archive is a build dependency, not a runtime choice. This
/// function keeps the call site explicit without adding a fallback path.
pub fn native_backend_available() -> Result<(), Unsupported> {
    assert_eq!(native_zig_abi_version(), ZIG_ABI_VERSION);
    Ok(())
}

/// Call the Zig pullback-sieve kernel on raw bit words.
///
/// This helper is the typed Rust surface for parity tests of the second
/// native kernel. Both word slices must have the same length.
pub fn native_pullback_sieve_words(
    excluded_words: &[u64],
    out_words: &mut [u64],
    vertex_count: usize,
) -> i32 {
    assert_eq!(
        excluded_words.len(),
        out_words.len(),
        "sieve word arrays must have equal length"
    );
    unsafe {
        sheaf_zig_pullback_sieve(
            excluded_words.as_ptr(),
            out_words.as_mut_ptr(),
            out_words.len(),
            vertex_count,
        )
    }
}

/// Compute one layer with the native Zig expansion kernel.
fn expand_native_zig(
    incidence: &IncidenceCsr,
    sieve: &Sieve,
    frontier: &Frontier,
    visited: &Frontier,
) -> ExpansionResult {
    check_shape(incidence, sieve, frontier);
    let vertex_count = incidence.vertex_count();
    let word_count = frontier.word_count();
    let mut out_words = vec![0u64; word_count];
    let mut word_ops = 0u64;
    let mut incidence_touches = 0u64;
    let status = unsafe {
        sheaf_zig_frontier_layer(
            frontier.words().as_ptr(),
            sieve.as_frontier().words().as_ptr(),
            visited.words().as_ptr(),
            incidence.offsets().as_ptr(),
            incidence.adjacency().as_ptr(),
            word_count,
            vertex_count,
            incidence.adjacency().len(),
            out_words.as_mut_ptr(),
            &mut word_ops,
            &mut incidence_touches,
        )
    };
    assert_eq!(
        status, ZIG_OK,
        "Zig frontier kernel rejected a valid shape with status {}",
        status
    );
    let mut candidates = Frontier::new(vertex_count);
    for vertex in 0..vertex_count {
        if (out_words[vertex / 64] >> (vertex % 64)) & 1u64 == 1u64 {
            candidates.insert(vertex);
        }
    }
    ExpansionResult {
        frontier: candidates,
        depth: 1,
        word_ops,
        incidence_touches,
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
/// backend runs the linked Zig kernel. The operation never substitutes one
/// backend for the other without an explicit caller request.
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
        Backend::NativeZig => Ok(expand_native_zig(incidence, sieve, frontier, visited)),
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
