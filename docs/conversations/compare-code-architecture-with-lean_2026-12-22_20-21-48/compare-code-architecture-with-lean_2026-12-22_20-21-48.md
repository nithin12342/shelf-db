# Compare code architecture with Lean 2026-12-22_20-21-48

Timestamp: 2026-12-22 20:21:48 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit before work: e3b1877bebf8cfe653f8381df25186113c40a5d7.
Top commit after work: recorded in the commit of this file.
Agentic IDE: OpenCode.
No remote push occurred in this session.

## Objective

Understand the core architecture of the ShelfDB code in `sheaf-db/` and
quantify how it differs from the Lean model in `Lean Architecture Prover/`.

## Evidence read

1. `CONSOLIDATED_ARCHITECTURE_2026-12-21_12-16-43.md`.
2. `SKELETON.md`.
3. `sheaf-db/crates/sheaf-storage/src/bcsf/` modules.
4. `sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs`.
5. `sheaf-db/crates/sheaf-runtime/src/consensus/gluing.rs`, `quorum.rs`, `named.rs`.
6. `sheaf-db/crates/sheaf-runtime/src/replication/mod.rs`.
7. `sheaf-db/crates/sheaf-app/src/exec/cardinality.rs`.
8. `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs`, `preagg.rs`, `dense_ts.rs`.
9. `sheaf-db/crates/sheaf-engine/src/pipeline/mod.rs`, `transaction/manager.rs`.
10. `Lean Architecture Prover/Architecture*.lean`.

## Table 1: Compared layers and differences

Rows are architecture layers. Columns are the layer, the implemented state,
the Lean model, and the difference status.

| Layer | Implemented state | Lean model | Status |
|---|---|---|---|
| Storage format | BCSF immutable segments, 16 byte discrete slab, f32 stalks, sparse morphisms, validity bitmap, delta varint | Not modeled | Missing in Lean |
| Metadata index | Ordered metadata binary search, direct slot index with 1000000 cap and HashMap fallback | Direct slot list lower bound | Partial |
| Metadata write | Sequential insert sorts all metadata | One word write | Differs |
| Exact cardinality | Bit plane Vec u64 and cached count | word bound key/64 + 1 | Match |
| Pre-aggregation | O(1) ingest, O(groups) readout | Sensitive read needs all rows | Partial |
| Sort | Radix and unstable key sort | Comparison tree log2 N! | Partial |
| Consensus | Jacobi gluing, local only, unanimity | Majority quorum and k hop rounds | Differs |
| Replication | Idempotent XOR delta merge, loopback | f + 1 replicas survive f faults | Partial |
| Read-only memory | No ROM tier | ROM fetch and split | Missing in code |
| Tiers and WAL | Tier probe, named fallback, CRC WAL, group commit | Not modeled | Missing in Lean |
| Pipeline and transactions | Five stage rings, snapshot isolation face clocks | Not modeled | Missing in Lean |

## Result

The Lean prover models abstract cost counters for 27 operation families. It
does not model the cellular sheaf storage, the metadata sidecars, the tiers,
the write ahead log, the pipeline, or the transaction manager. Five families
match, 16 are partial, 3 differ, and 3 exist only in Lean.

NOTE: The protected archive stayed excluded from all reads.
