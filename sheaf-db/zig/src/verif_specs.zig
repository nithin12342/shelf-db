// Timestamp: 2026-12-11_19-53-30 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
//
// verif_specs.zig - runtime safety specification tests for the two kernels.

const std = @import("std");
const lib = @import("lib.zig");

test "abi version is pinned" {
    @setRuntimeSafety(true);
    try std.testing.expectEqual(@as(u32, 1), lib.sheaf_zig_abi_version());
}

test "pullback complement excludes only named bits" {
    @setRuntimeSafety(true);
    var excluded = [_]u64{0b0011};
    var out = [_]u64{0};
    const code = lib.sheaf_zig_pullback_sieve(&excluded, &out, 1, 4);
    try std.testing.expectEqual(@as(i32, 0), code);
    try std.testing.expectEqual(@as(u64, 0b1100), out[0]);
}

test "frontier expansion on an empty frontier stays empty" {
    @setRuntimeSafety(true);
    var frontier_words = [_]u64{0};
    var sieve_words = [_]u64{0b1111};
    var visited_words = [_]u64{0};
    var offsets = [_]usize{ 0, 0 };
    var adjacency = [_]usize{};
    var out_words = [_]u64{0};
    var word_ops: u64 = 0;
    var touches: u64 = 0;
    const code = lib.sheaf_zig_frontier_layer(
        &frontier_words,
        &sieve_words,
        &visited_words,
        &offsets,
        &adjacency,
        1,
        4,
        0,
        &out_words,
        &word_ops,
        &touches,
    );
    try std.testing.expectEqual(@as(i32, 0), code);
    try std.testing.expectEqual(@as(u64, 0), out_words[0]);
    try std.testing.expectEqual(@as(u64, 0), touches);
}
