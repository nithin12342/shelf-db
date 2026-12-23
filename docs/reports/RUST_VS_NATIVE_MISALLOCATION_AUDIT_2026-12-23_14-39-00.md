# Rust Versus Native Tier Misallocation and Metadata Proof Completeness Audit

Timestamp: 2026-12-23_14-39-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `42cc6c7318298096f49810f365f1c1b8f76c544a`.
End commit: `eb9eb5e0697cee67dbb9a82a71d356acee2f4c85`.

## 1. Result

Fourteen Rust modules duplicate or absorb work assigned to C++23, Zig, or C11 under the target tier rule (`AGENTS.md` section 3b).
The pure metadata proof layer (`ArchitectureMetadataOptimality.lean` and `ArchitectureDistributedMetadata.lean`) is mathematically complete inside its declared abstract model, but it is not complete with respect to the full native codebase (`bcsf_block.zig`, `validity.cpp`, `epoch_header.c`, and `ConsistentHash`).

## 2. Target tier rule (`AGENTS.md` section 3b)

1. C++23: math kernels, SIMD compute, linear algebra, encoding (`sheaf-db/native/kernel-cpp/`).
2. Zig: physical storage, cache-line blocks, bump arenas, page scans (`sheaf-db/native/storage-zig/`).
3. C11: write-ahead log (WAL), CRC32C, `io_uring`, RDMA, eBPF (`sheaf-db/native/wal-c/`, `rdma-c/`, `ebpf/`).
4. Rust: orchestration, query ingress, type-safe ABI boundary (`sheaf-db/crates/`).
5. Lean 4: formal proofs and rule emission (`Lean Architecture Prover/`, `sheaf-db/proofs/`).

## 3. Detailed misallocation cases (Rust used instead of C++23, Zig, or C11)

Table 1 answers this question: which Rust files perform work assigned to C++23, Zig, or C11?
Rows are Rust files. Columns are the file, file size in bytes, work done in Rust, correct target language, existing native counterpart, and status.

| Rust file | Size (bytes) | Work done in Rust | Target language | Existing native counterpart | Status |
|---|---:|---|---|---|---|
| `sheaf-db/crates/sheaf-kernel/src/operators/laplacian.rs` | 12739 | Laplacian matrix operator | C++23 | `native/kernel-cpp/src/laplacian.cpp` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-kernel/src/solvers/chebyshev.rs` | 3468 | Chebyshev polynomial solver | C++23 | `native/kernel-cpp/src/chebyshev.cpp` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-kernel/src/simd/matvec.rs` | 2066 | SIMD matrix-vector product | C++23 | `native/kernel-cpp/src/morton.cpp` (`sheaf_matvec_tiled`) | Misallocated duplicate |
| `sheaf-db/crates/sheaf-kernel/src/solvers/hodge.rs` | 1680 | Hodge solver | C++23 | `native/kernel-cpp/src/hypercell_solve.cpp` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-codec/src/rle.rs` | 14075 | Run-length encoding kernel | C++23 | `native/kernel-cpp/src/rle.cpp` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-kernel-macros/src/cayley.rs` | 5041 | Cayley math macro codegen | C++23 | `native/kernel-cpp/` math tier | Rule-3b review needed |
| `sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs` | 8759 | Byte arena, sorting, slot table | Zig | `native/storage-zig/src/bump_arena.zig` and `spine_soa.zig` | Misallocated |
| `sheaf-db/crates/sheaf-storage/src/bcsf/arena.rs` | 2167 | BCSF byte arena | Zig | `native/storage-zig/src/bump_arena.zig` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-storage/src/lsp/bump_arena.rs` | 1207 | Bump allocator | Zig | `native/storage-zig/src/bump_arena.zig` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-storage/src/dict/arena.rs` | 6467 | Dictionary byte arena | Zig | `native/storage-zig/src/bump_arena.zig` | Misallocated |
| `sheaf-db/crates/sheaf-native/src/storage/page_scan.rs` | 2470 | Physical page range scan | Zig | `native/storage-zig/src/page_scan.zig` | Safe Rust wrapper/dup |
| `sheaf-db/crates/sheaf-storage/src/lsp/huge_pages_linux.rs` | 961 | OS huge-page allocation | C11 | `native/wal-c/src/platform_posix.c` | Misallocated |
| `sheaf-db/crates/sheaf-storage/src/lsp/huge_pages_windows.rs` | 2058 | OS huge-page allocation | C11 | `native/wal-c/src/platform_windows.c` | Misallocated |
| `sheaf-db/crates/sheaf-native/src/wal/crc32c.rs` | 1012 | CRC32C checksum path | C11 | `native/wal-c/src/frame.c` / `epoch_header.c` | Safe Rust wrapper/dup |
| `sheaf-db/crates/sheaf-storage/src/lsp/epoch_wal.rs` | 3269 | Epoch WAL header encode/decode | C11 | `native/wal-c/src/epoch_header.c` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs` | 9176 | Ring WAL and `crc_hw` | C11 | `native/wal-c/src/wal_slab.c` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-storage/src/lsp/io_uring_ring.rs` | 1598 | `io_uring` submission ring | C11 | `native/wal-c/src/platform_uring.c` | Misallocated duplicate |
| `sheaf-db/crates/sheaf-storage/src/lsp/registered_wal_buffers.rs` | 2598 | Registered DMA buffer pool | C11 | `native/wal-c/src/registered_buffers.c` | Misallocated duplicate |

## 4. Note on why many Rust duplicates exist

1. `AGENTS.md` section 3b rule 7 instructs keeping the Rust workspace buildable through fallback backends when native toolchains are absent.
2. On this Windows host, the default MSVC toolchain lacks `link.exe`, so builds run with `SHEAF_NATIVE_DISABLE=1` and execute the safe Rust copies.
3. The Rust files that wrap C ABI symbols (`sheaf-native/src/storage/page_scan.rs`, `sheaf-native/src/wal/crc32c.rs`) are legitimate ABI boundaries only when they delegate directly to the native `.a`/`.lib` archive.

## 5. Is the metadata proof layer complete with mathematical rigorousness?

Table 2 answers this question: which parts of the metadata proof layer are mathematically complete and which parts remain open?
Rows are metadata proof aspects. Columns are the aspect, Lean coverage, mathematical rigor, and gap status.

| Metadata proof aspect | Lean coverage | Mathematical rigor | Status |
|---|---|---|---|
| Dense slot lookup (1 read lower + tight bound) | `ArchitectureMetadataOptimality.lean` | Complete (distinguishability + trace, standard axioms only) | Complete |
| Dense slot update (1 write lower + tight bound) | `ArchitectureMetadataOptimality.lean` | Complete (matches new Rust `DenseMetadataIndex::update`) | Complete |
| Slot count (`bound + 1`) and explicit sparse bound | `ArchitectureMetadataOptimality.lean` | Complete (no silent missing outcome) | Complete |
| Parameterized placement-bit space | `ArchitectureMetadataOptimality.lean` | Complete (`(bound + 1) * placementBits`) | Complete |
| Cross-module collision freedom | All 24 `Prover` modules import together | Complete (51 jobs, exit code 0, zero warnings) | Complete |
| Pure distributed routing (`k / S`, `k % S`) | `ArchitectureDistributedMetadata.lean` | Complete in model; Rust uses `ConsistentHash` (`BTreeMap`) | Code-proof mismatch |
| Sheaf gluing consistency on shard overlaps | `ArchitectureDistributedMetadata.lean` | Complete (`GlobalSection`, uniqueness, zero conflicts) | Complete |
| Opponent model separations (B-tree, gossip, full replica, leader) | `ArchitectureDistributedMetadata.lean` | Complete for named abstract models (not real product source) | Complete in model |
| Zig 4D bounding-box pruning (`SheafBcsfBlockHeader`) | Not formalized in metadata optimality module | Absent | Open gap |
| C++23 packed 64-bit validity bitmask pruning (`validity.cpp`) | Not formalized in metadata optimality module | Absent | Open gap |
| C11 A/B 4096-byte WAL epoch header + CRC32C (`epoch_header.c`) | Not formalized in metadata optimality module | Absent | Open gap |
| Code-extracted proof of `DenseMetadataIndex` from Rust/native | Only pure `crates/sheaf-verif-extract` is extracted | Absent for `sequential_layout.rs`, Zig, C11, C++23 | Open gap |

## 6. Final verdict

1. Inside its declared abstract dense-slot and partitioned-direct model, the metadata proof layer is **mathematically rigorous and complete** (zero `sorry`, zero `admit`, zero custom axioms, 51/51 jobs pass, simultaneous import passes).
2. With respect to the **full multi-language production metadata code** (Zig zone-map pruning, C++23 validity bitmasks, C11 A/B CRC32C epoch sectors, Rust `ConsistentHash` routing, and Rust/native code extraction), the metadata proof layer is **not yet complete** because those four items have no Lean proof yet.
