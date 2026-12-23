# Repository Reorganization: Metadata Layer and Hardware Harnessing

Timestamp: 2026-12-23_14-56-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `b81cff3d7d183175c9cdc619d6dc0769c3c8f70c`.
End commit: `e007585c955f2d582360cd844106e1c90fa6cf2c`.

## 1. Result

All three native tiers (Zig 0.17.0, C++23, and C11 — 26 source files total) are reorganized into `metadata/`, `math/`, and `hardware/` folders using pure `git mv` commits with 100% rename detection and continuous `git log --follow` history.
The Rust workspace (`sheaf-db/crates/`, 19 crates, 559 `.rs` files) is fully classified below with the exact `Cargo.toml` and relative-path changes required before any physical crate move.

## 2. Completed native reorganization (26 files, 100% Git history preserved)

```text
sheaf-db/native/
  storage-zig/src/             (commit 58ebb06, 6 files, 100% rename)
    exports.zig                C ABI router
    tests.zig                  test aggregator
    metadata/
      direct_index.zig         direct-address slot table (no HashMap fallback)
      bcsf_block.zig           64B 4D bounding-box pushdown header
      spine_soa.zig            512B 16-cell align(64) SoA spine
    hardware/
      bump_arena.zig           caller-owned bump allocator
      dict_arena.zig           contiguous dictionary byte arena
      page_scan.zig            physical page range scan

  kernel-cpp/src/              (commit 1dba636, 10 files, 100% rename)
    internal.hpp               shared internal header
    metadata/
      morton.cpp               64-bit Z-order spatial keys
      validity.cpp             64-bit validity bitmask compaction
      rle.cpp                  u64 run-length codec
      xor_delta.cpp            sparse XOR delta codec
    math/
      cayley.cpp               rational Cayley SO(2) kernel
      chebyshev.cpp            Chebyshev semi-iteration solver
      hypercell_solve.cpp      Hodge / H1 solver
      laplacian.cpp            factored sheaf Laplacian
      spectral_bounds.cpp      spectral interval helper
    hardware/
      cpu_features.cpp         runtime AVX-512 / AVX2 / NEON probe

  wal-c/src/                   (commit 1dba636, 10 files, 100% rename)
    wal_internal.h             shared internal header
    metadata/
      epoch_header.c           A/B epoch slot codec
      frame.c                  CRC32C frame codec
      frame_blake3.c           BLAKE3-256 frame codec
    hardware/
      huge_pages.c             OS huge-page allocation helper
      platform_posix.c         POSIX pwrite + fsync backend
      platform_uring.c         Linux io_uring SQPOLL backend
      platform_windows.c       Win32 WriteFile + FlushFileBuffers backend
      registered_buffers.c     registered DMA buffer pool
      wal_slab.c               WAL slab allocator and recovery
      wal_uring_probe.c        io_uring runtime probe
```

## 3. Build plumbing updated for continuous builds

1. `sheaf-db/crates/sheaf-native/build/toolchain.rs`: changed `sources_with_ext` to recurse into `metadata/`, `math/`, and `hardware/` subdirectories so Cargo discovers every `.cpp` and `.c` file automatically.
2. `sheaf-db/native/kernel-cpp/Makefile`: updated `SRC` wildcard and added `-Isrc` so manual builds find `internal.hpp`.
3. `sheaf-db/native/storage-zig/src/exports.zig`, `tests.zig`, and `hardware/page_scan.zig`: updated relative `@import(...)` paths.

## 4. Complete Rust workspace classification (19 crates, 559 `.rs` files)

Table 1 answers this question: how does every Rust crate map to the `metadata/`, `math/`, `hardware/`, `orchestration/`, or `verification/` tier?
Rows are crates. Columns are the crate, `.rs` file count, target logical layer, and move readiness.

| Crate | `.rs` files (count) | Target logical layer | Move status |
|---|---:|---|---|
| `sheaf-core` | 17 | `metadata/` (cell descriptors, poset types) | Mapped (pending `Cargo.toml` update) |
| `sheaf-codec` | 15 | `metadata/` (codecs, RLE, schema) | Mapped (pending `Cargo.toml` update) |
| `sheaf-vcs` | 22 | `metadata/` (manifests, covers, gluing) | Mapped (pending `Cargo.toml` update) |
| `sheaf-query` | 29 | `metadata/` (TQL planner, rule rewrites) | Mapped (pending `Cargo.toml` update) |
| `sheaf-kernel` | 21 | `math/` (Rust ABI wrappers for C++23 kernels) | Mapped (pending `Cargo.toml` update) |
| `sheaf-kernel-macros` | 6 | `math/` (compile-time macro helpers) | Mapped (pending `Cargo.toml` update) |
| `sheaf-native` | 44 | `hardware/` (FFI boundary to C++23, Zig, C11) | Mapped (pending `Cargo.toml` update) |
| `sheaf-sys` | 2 | `hardware/` (low-level C ABI bindings) | Mapped (pending `Cargo.toml` update) |
| `sheaf-storage` | 87 | `hardware/` (physical storage, WAL, arenas) | Mapped (pending `Cargo.toml` update) |
| `sheaf-runtime` | 51 | `orchestration/` (runtime, replication, host probes) | Mapped (pending `Cargo.toml` update) |
| `sheaf-engine` | 106 | `orchestration/` (execution, sharding, routing) | Mapped (pending `Cargo.toml` update) |
| `sheaf-app` | 125 | `orchestration/` (CLI binaries, integration tests) | Mapped (pending `Cargo.toml` update) |
| `sheaf-ingress` | 3 | `orchestration/` (network ingress) | Mapped (pending `Cargo.toml` update) |
| `sheaf-kdb` | 3 | `orchestration/` (kdb+ adapter) | Mapped (pending `Cargo.toml` update) |
| `sheaf-trilateral` | 14 | `verification/` (benchmark drivers) | Mapped (pending `Cargo.toml` update) |
| `sheaf-proofs` | 8 | `verification/` (Lean rule oracle) | Mapped (pending `Cargo.toml` update) |
| `sheaf-verif-extract` | 2 | `verification/` (Aeneas/Charon extraction source) | Mapped (keep separate for Aeneas) |
| `sheaf-verify` | 1 | `verification/` (verification CLI) | Mapped (pending `Cargo.toml` update) |
| `sheaf-parquet-check` | 2 | `verification/` (Parquet checks) | Mapped (pending `Cargo.toml` update) |

Note on moving Rust crates physically:
Moving crates one level deeper (`crates/<layer>/<crate>`) changes relative paths in 19 `Cargo.toml` files, `sheaf-db/Cargo.toml`, `sheaf-native/build/*.rs`, and `env!("CARGO_MANIFEST_DIR")/../../results/` references in integration tests.
Keeping those crates at `crates/<crate>` until a dedicated path-rewrite pass prevents broken builds across the 559 `.rs` files.

## 5. Note on protected archive

`ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` stayed excluded from every scan, move, and edit.
