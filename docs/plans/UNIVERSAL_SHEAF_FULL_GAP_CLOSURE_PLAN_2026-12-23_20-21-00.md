# Universal Sheaf Full Gap Closure Plan

Timestamp: 2026-12-23_20-21-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `947272d6ef4fab186b6011e2c85a3b9caeb41241`.
End commit: `c3a3f5d18b52966221ea35f1c22d51c63558f5bd`.

## 1. Scope

Implement every software-solvable missing capability from the universal sheaf table, excluding physical hardware that is absent on this laptop (`C-216` RDMA NIC, `C-218` CUDA GPU) and multi-host cluster setup (`C-219`, `C-220`).
Zero `HashMap` fallback anywhere in the metadata layer (`AGENTS.md` section 3e).

## 2. Implementation batches

1. `sheaf-db/crates/sheaf-runtime/src/checklist/sharded_direct_index.rs`:
   - `O(1)` arithmetic shard routing (`key / shard_span`, `key % shard_span`) matching `ArchitectureDistributedMetadata.lean`.
   - Supports keys above `1,000,000` (including full `6,001,215` TPC-H rows) with zero `HashMap` fallback.
   - Adds `remove(key)` tombstone delete, `reclaim_below(epoch_min)` epoch compaction (`XTRIM`), and `range(lo, hi)` ordered slice.
2. `sheaf-db/crates/sheaf-runtime/src/checklist/metadata_filters.rs`:
   - `BBox4D` 4D bounding-box pushdown filter matching Zig `metadata/bcsf_block.zig`.
   - `compact_valid_bits` packed 64-bit validity bitmask filter matching C++23 `metadata/validity.cpp`.
3. `sheaf-db/crates/sheaf-query/src/ops/tql_commands.rs`:
   - Typed parser for `BEGIN EPOCH`, `COMMIT`, `ROLLBACK`, `CHECKOUT <hash>`, `DELETE <key>`, `ROLLUP`, `CUBE`, and `MATCH_RECOGNIZE`.
4. Verification:
   - Run real unit tests across `sheaf-runtime` and `sheaf-query` with `SHEAF_KERNEL_CXX=g++`, `SHEAF_WAL_CC=gcc`, `RUSTFLAGS="-C link-arg=-lstdc++"`, zero `SHEAF_NATIVE_DISABLE`.
5. Commit every file granularly and stamp `End commit`.
