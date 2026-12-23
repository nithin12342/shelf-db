// Timestamp: 2026-12-23_14-46-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// dict_arena.zig - Contiguous dictionary byte arena (Tier 2, Zig).
//
// Stores variable-length dictionary entries sequentially in a caller-owned
// buffer with zero system allocation. Callers keep returned (offset, len).

const std = @import("std");

pub const SheafDictArena = extern struct {
    base: ?[*]u8,
    capacity: usize,
    used: usize,
    entry_count: u64,
};

pub fn init(a: *SheafDictArena, buffer: [*]u8, capacity: usize) void {
    a.base = buffer;
    a.capacity = capacity;
    a.used = 0;
    a.entry_count = 0;
}

/// Append one byte slice into the contiguous dictionary arena.
/// Returns false if the buffer has insufficient space.
pub fn append(
    a: *SheafDictArena,
    data: [*]const u8,
    len: usize,
    out_offset: *u64,
) bool {
    const base = a.base orelse return false;
    if (len > a.capacity - a.used) return false;
    const off = a.used;
    @memcpy(base[off .. off + len], data[0..len]);
    a.used = off + len;
    a.entry_count += 1;
    out_offset.* = @intCast(off);
    return true;
}

pub fn reset(a: *SheafDictArena) void {
    a.used = 0;
    a.entry_count = 0;
}

test "dict arena appends contiguously and rejects overflow" {
    var buf: [16]u8 = undefined;
    var a: SheafDictArena = undefined;
    init(&a, &buf, buf.len);

    var off1: u64 = 0;
    var off2: u64 = 0;
    try std.testing.expect(append(&a, "hello", 5, &off1));
    try std.testing.expectEqual(@as(u64, 0), off1);
    try std.testing.expect(append(&a, "world", 5, &off2));
    try std.testing.expectEqual(@as(u64, 5), off2);
    try std.testing.expectEqual(@as(u64, 2), a.entry_count);
    try std.testing.expect(!append(&a, "01234567", 8, &off1));
    reset(&a);
    try std.testing.expectEqual(@as(usize, 0), a.used);
}
