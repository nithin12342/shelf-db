// Timestamp: 2026-12-23_14-46-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
//
// direct_index.zig - Direct-address metadata slot table (Tier 2, Zig).
//
// Architectural fallback removal rule (2026-12-23):
// No HashMap fallback exists here. Keys at or above `capacity` fail loudly.
// Dense keys resolve in one slot read and update in one slot write.

const std = @import("std");

pub const SheafDirectSlot = extern struct {
    occupied: u32,
    tier: u32,
    offset: u64,
    length: u64,
    priority: u32,
    reserved: u32,
};

comptime {
    if (@sizeOf(SheafDirectSlot) != 32) {
        @compileError("SheafDirectSlot must stay exactly 32 bytes");
    }
}

pub const SheafDirectIndex = extern struct {
    slots: ?[*]SheafDirectSlot,
    capacity: u64,
};

/// Initialize a caller-owned slot array by marking every slot unoccupied.
pub fn init(idx: *SheafDirectIndex, buf: [*]SheafDirectSlot, capacity: u64) void {
    idx.slots = buf;
    idx.capacity = capacity;
    var i: u64 = 0;
    while (i < capacity) : (i += 1) {
        buf[i] = .{
            .occupied = 0,
            .tier = 0,
            .offset = 0,
            .length = 0,
            .priority = 0,
            .reserved = 0,
        };
    }
}

/// Write one dense key slot in place. Returns false for out-of-range keys.
pub fn set(
    idx: *SheafDirectIndex,
    key: u64,
    tier: u32,
    offset: u64,
    length: u64,
    priority: u32,
) bool {
    const slots = idx.slots orelse return false;
    if (key >= idx.capacity) return false;
    slots[key] = .{
        .occupied = 1,
        .tier = tier,
        .offset = offset,
        .length = length,
        .priority = priority,
        .reserved = 0,
    };
    return true;
}

/// Resolve one dense key in exactly one slot read. Returns false if absent
/// or at/above `capacity`.
pub fn get(
    idx: *const SheafDirectIndex,
    key: u64,
    out: *SheafDirectSlot,
) bool {
    const slots = idx.slots orelse return false;
    if (key >= idx.capacity) return false;
    const slot = slots[key];
    if (slot.occupied == 0) return false;
    out.* = slot;
    return true;
}

test "direct index resolves and updates in one slot and rejects out of range" {
    var backing: [8]SheafDirectSlot = undefined;
    var idx: SheafDirectIndex = undefined;
    init(&idx, &backing, 8);

    try std.testing.expect(set(&idx, 3, 4, 128, 64, 1));
    var out: SheafDirectSlot = undefined;
    try std.testing.expect(get(&idx, 3, &out));
    try std.testing.expectEqual(@as(u64, 128), out.offset);
    try std.testing.expectEqual(@as(u64, 64), out.length);
    try std.testing.expect(!get(&idx, 2, &out));
    // Out-of-range key fails explicitly with no fallback.
    try std.testing.expect(!set(&idx, 8, 4, 0, 0, 0));
    try std.testing.expect(!get(&idx, 8, &out));
    // In-place overwrite updates one slot.
    try std.testing.expect(set(&idx, 3, 4, 256, 32, 2));
    try std.testing.expect(get(&idx, 3, &out));
    try std.testing.expectEqual(@as(u64, 256), out.offset);
    try std.testing.expectEqual(@as(u32, 2), out.priority);
}
