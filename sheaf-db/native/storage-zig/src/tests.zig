// tests.zig - test aggregator for the storage tier.
//
// `zig build test` imports every module that carries inline tests. Keeping
// the aggregator separate means a new module joins the gate by adding one
// import line here, without touching the build script.

comptime {
    _ = @import("metadata/spine_soa.zig");
    _ = @import("hardware/bump_arena.zig");
    _ = @import("metadata/bcsf_block.zig");
    _ = @import("hardware/page_scan.zig");
    _ = @import("metadata/direct_index.zig");
    _ = @import("hardware/dict_arena.zig");
}