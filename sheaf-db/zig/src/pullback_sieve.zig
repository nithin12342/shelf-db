// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// pullback_sieve - native complement kernel for the frontier admissibility set.
//
// A sieve admits a vertex exactly when an excluded set does not hold it. The
// input and output are dense bitsets over the same fixed universe. The last
// word is masked so vertices beyond the universe stay absent.

pub const STATUS_OK: i32 = 0;
pub const STATUS_NULL_POINTER: i32 = 1;
pub const STATUS_INVALID_SHAPE: i32 = 2;

fn isNull(pointer: anytype) bool {
    return @intFromPtr(pointer) == 0;
}

fn wordsFor(vertex_count: usize) usize {
    return vertex_count / 64 + @intFromBool(vertex_count % 64 != 0);
}

/// Write the complement of `excluded_words` into `out_words`.
///
/// Both slices hold `word_count` words. The mask on the final word limits the
/// result to `vertex_count` vertices.
pub fn complement(
    excluded_words: [*]const u64,
    out_words: [*]u64,
    word_count: usize,
    vertex_count: usize,
) i32 {
    if (isNull(excluded_words) or isNull(out_words)) {
        return STATUS_NULL_POINTER;
    }
    if (word_count != wordsFor(vertex_count)) {
        return STATUS_INVALID_SHAPE;
    }

    for (0..word_count) |word_index| {
        out_words[word_index] = ~excluded_words[word_index];
    }
    const remainder = vertex_count % 64;
    if (remainder != 0) {
        const valid_bits: u6 = @intCast(remainder);
        out_words[word_count - 1] &= (@as(u64, 1) << valid_bits) - 1;
    }
    return STATUS_OK;
}
