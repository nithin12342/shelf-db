// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// frontier_bfs - native frontier expansion kernel for the SheafDB layer walk.
//
// The kernel computes one layer of the anti-semi-join:
//   next = ( neighbours(frontier) and sieve ) and not visited
// It reads a compressed adjacency array and writes a dense bitset. The Rust
// orchestration tier keeps the layer loop and the typed depth and universe
// errors. This tier only computes the set and its two operation counters.

pub const STATUS_OK: i32 = 0;
pub const STATUS_NULL_POINTER: i32 = 1;
pub const STATUS_INVALID_SHAPE: i32 = 2;
pub const STATUS_VERTEX_OUT_OF_RANGE: i32 = 3;

/// Return the number of 64-bit words that a universe of `vertex_count` needs.
pub fn wordsFor(vertex_count: usize) usize {
    return vertex_count / 64 + @intFromBool(vertex_count % 64 != 0);
}

fn isNull(pointer: anytype) bool {
    return @intFromPtr(pointer) == 0;
}

/// Compute one expansion layer.
///
/// `frontier_words`, `sieve_words`, and `visited_words` each hold `word_count`
/// words. `offsets` holds `vertex_count + 1` entries into `adjacency`, which
/// holds `adjacency_count` entries. `out_words` receives `word_count` words.
/// `out_word_ops` and `out_incidence_touches` receive the work counters.
pub fn expandLayer(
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
    if (isNull(frontier_words) or isNull(sieve_words) or isNull(visited_words) or
        isNull(offsets) or isNull(adjacency) or isNull(out_words) or
        isNull(out_word_ops) or isNull(out_incidence_touches))
    {
        return STATUS_NULL_POINTER;
    }
    if (word_count != wordsFor(vertex_count)) {
        return STATUS_INVALID_SHAPE;
    }
    if (word_count == 0) {
        out_word_ops.* = 0;
        out_incidence_touches.* = 0;
        return STATUS_OK;
    }
    if (offsets[vertex_count] != adjacency_count) {
        return STATUS_INVALID_SHAPE;
    }

    // Clear the output before any early return so the caller sees no stale bit.
    for (out_words[0..word_count]) |*word| {
        word.* = 0;
    }

    var touches: u64 = 0;
    for (0..word_count) |word_index| {
        var bits = frontier_words[word_index];
        while (bits != 0) {
            const bit_index: u6 = @intCast(@ctz(bits));
            bits &= bits - 1;
            const vertex = word_index * 64 + @as(usize, bit_index);
            if (vertex >= vertex_count) {
                return STATUS_VERTEX_OUT_OF_RANGE;
            }
            const begin = offsets[vertex];
            const end = offsets[vertex + 1];
            if (end > adjacency_count or begin > end) {
                return STATUS_VERTEX_OUT_OF_RANGE;
            }
            for (adjacency[begin..end]) |neighbor| {
                if (neighbor >= vertex_count) {
                    return STATUS_VERTEX_OUT_OF_RANGE;
                }
                const neighbor_bit: u6 = @intCast(neighbor % 64);
                out_words[neighbor / 64] |= @as(u64, 1) << neighbor_bit;
                touches += 1;
            }
        }
    }

    // The sieve and the visited set are dense bitsets of the same shape.
    for (0..word_count) |word_index| {
        out_words[word_index] &= sieve_words[word_index] & ~visited_words[word_index];
    }

    out_word_ops.* = @intCast(2 * word_count);
    out_incidence_touches.* = touches;
    return STATUS_OK;
}
