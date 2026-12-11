// Timestamp: 2026-12-11_15-33-22 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: dd3cc1623765e58f84b8a6c68885c2aab95d51ea
//
// expand.zig - exported C kernel for one frontier expansion layer.
// Zig 0.17.0. The exported function computes:
//     next = (neighbors(frontier) & sieve) & ~visited
// The caller owns all buffers. The kernel writes the result into out_words.

fn getBit(words: [*]const u64, vertex: usize) bool {
    const word_index = vertex >> 6;
    const bit_index: u6 = @intCast(vertex & 63);
    return ((words[word_index] >> bit_index) & @as(u64, 1)) != 0;
}

fn setBit(words: [*]u64, vertex: usize) void {
    const word_index = vertex >> 6;
    const bit_index: u6 = @intCast(vertex & 63);
    words[word_index] |= @as(u64, 1) << bit_index;
}

/// Expand one frontier layer with a C ABI.
///
/// frontier_words holds word_count bits. offsets and adjacency form a CSR
/// array with offsets of length vertex_count + 1. sieve_words and
/// visited_words each hold word_count bits. out_words receives the result.
/// The return value is the number of vertices in out_words.
export fn expand_layer(
    frontier_words: [*]const u64,
    word_count: usize,
    vertex_count: usize,
    offsets: [*]const usize,
    adjacency: [*]const usize,
    sieve_words: [*]const u64,
    visited_words: [*]const u64,
    out_words: [*]u64,
) usize {
    // Clear the output before any bit is set.
    var i: usize = 0;
    while (i < word_count) : (i += 1) {
        out_words[i] = 0;
    }

    // Visit each set vertex of the input frontier.
    var word_index: usize = 0;
    while (word_index < word_count) : (word_index += 1) {
        var word = frontier_words[word_index];
        while (word != 0) {
            const low: usize = @intCast(@ctz(word));
            const vertex = word_index * 64 + low;
            if (vertex < vertex_count) {
                var edge = offsets[vertex];
                const edge_end = offsets[vertex + 1];
                while (edge < edge_end) : (edge += 1) {
                    const neighbor = adjacency[edge];
                    if (neighbor < vertex_count and getBit(sieve_words, neighbor)) {
                        setBit(out_words, neighbor);
                    }
                }
            }
            word &= word - 1;
        }
    }

    // Anti-semi-join: remove every vertex that an earlier layer visited.
    i = 0;
    while (i < word_count) : (i += 1) {
        out_words[i] &= ~visited_words[i];
    }

    // Clear bits beyond the last vertex of the universe.
    const remainder = vertex_count % 64;
    if (remainder != 0 and word_count > 0) {
        const valid_mask = (@as(u64, 1) << @intCast(remainder)) - 1;
        out_words[word_count - 1] &= valid_mask;
    }

    // Count the admitted vertices for the caller.
    var admitted: usize = 0;
    i = 0;
    while (i < word_count) : (i += 1) {
        admitted += @intCast(@popCount(out_words[i]));
    }
    return admitted;
}
