// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// lib.zig - C ABI surface for the two native SheafDB kernels.
//
// The kernels live in frontier_bfs.zig and pullback_sieve.zig. This file only
// declares the exported C symbols. A missing symbol is a link error in Cargo,
// never a runtime fallback in Rust.

const frontier = @import("frontier_bfs.zig");
const pullback = @import("pullback_sieve.zig");

/// ABI version returned by sheaf_zig_abi_version. The Rust tier pins this value.
pub const ABI_VERSION: u32 = 1;

/// Report the ABI version of the linked archive.
pub export fn sheaf_zig_abi_version() u32 {
    return ABI_VERSION;
}

/// Compute one frontier expansion layer. See frontier_bfs.expandLayer.
pub export fn sheaf_zig_frontier_layer(
    frontier_words: [*]const u64,
    sieve_words: [*]const u64,
    visited_words: [*]const u64,
    offsets: [*]const usize,
    adjacency: [*]const usize,
    word_count: usize,
    vertex_count: usize,
    adjacency_count: usize,
    out_words: [*]u64,
    out_word_ops: *u64,
    out_incidence_touches: *u64,
) i32 {
    return frontier.expandLayer(
        frontier_words,
        sieve_words,
        visited_words,
        offsets,
        adjacency,
        word_count,
        vertex_count,
        adjacency_count,
        out_words,
        out_word_ops,
        out_incidence_touches,
    );
}

/// Compute the pullback sieve complement. See pullback_sieve.complement.
pub export fn sheaf_zig_pullback_sieve(
    excluded_words: [*]const u64,
    out_words: [*]u64,
    word_count: usize,
    vertex_count: usize,
) i32 {
    return pullback.complement(excluded_words, out_words, word_count, vertex_count);
}
