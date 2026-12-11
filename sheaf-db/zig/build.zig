// Timestamp: 2026-12-11_17-00-40, local time 17:00:40 +05:30 (Asia/Kolkata).
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// build.zig - build the two SheafDB Zig kernels into one static archive.
//
// Command: zig build -Doptimize=ReleaseFast
// Output:  zig-out/lib/libsheaf_zig.a

const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});

    const module = b.createModule(.{
        .root_source_file = b.path("src/lib.zig"),
        .target = target,
        .optimize = optimize,
    });
    const library = b.addLibrary(.{
        .name = "sheaf_zig",
        .linkage = .static,
        .root_module = module,
    });
    // Pin the required archive basename on every host. Zig 0.17 names a
    // Windows static library `sheaf_zig.lib`; the linker contract for this
    // repository is `libsheaf_zig.a` in zig-out/lib.
    b.getInstallStep().dependOn(&b.addInstallArtifact(library, .{
        .dest_sub_path = "libsheaf_zig.a",
    }).step);

    const test_module = b.createModule(.{
        .root_source_file = b.path("src/verif_specs.zig"),
        .target = target,
        .optimize = optimize,
    });
    const test_exe = b.addTest(.{ .root_module = test_module });
    const run_test = b.addRunArtifact(test_exe);
    const test_step = b.step("test", "Run runtime safety specification tests");
    test_step.dependOn(&run_test.step);
}
