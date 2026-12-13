---
name: gortex-crates-clone
description: "Work in the crates · Clone area — 413 symbols across 64 files (66% cohesion)"
---

# crates · Clone

413 symbols | 64 files | 66% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/ddl_morphism.rs`
- `sheaf-db/crates/sheaf-app/src/execution_limits.rs`
- `sheaf-db/crates/sheaf-app/src/model.rs`
- `sheaf-db/crates/sheaf-app/src/page_format.rs`
- `sheaf-db/crates/sheaf-app/src/page_stats.rs`
- `sheaf-db/crates/sheaf-app/src/relational_plan.rs`
- `sheaf-db/crates/sheaf-app/src/server.rs`
- `sheaf-db/crates/sheaf-app/src/sql_expr.rs`
- `sheaf-db/crates/sheaf-codec/src/alp.rs`
- `sheaf-db/crates/sheaf-codec/src/bitpack.rs`
- `sheaf-db/crates/sheaf-codec/src/for_.rs`
- `sheaf-db/crates/sheaf-codec/src/fsst.rs`
- `sheaf-db/crates/sheaf-codec/src/raw.rs`
- `sheaf-db/crates/sheaf-codec/src/traits.rs`
- `sheaf-db/crates/sheaf-core/src/morphism/compound.rs`
- `sheaf-db/crates/sheaf-core/src/morphism/matrix.rs`
- `sheaf-db/crates/sheaf-core/src/stalk/bundle.rs`
- `sheaf-db/crates/sheaf-core/src/stalk/continuous.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_fiber.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_q4.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/sheaf_db_app.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/bounds.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/cg.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/harmonic.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/tikhonov.rs`
- `sheaf-db/crates/sheaf-native/src/abi.rs`
- `sheaf-db/crates/sheaf-native/src/codec.rs`
- `sheaf-db/crates/sheaf-native/src/committed_records.rs`
- `sheaf-db/crates/sheaf-native/src/ebpf/loader_unsupported.rs`
- `sheaf-db/crates/sheaf-native/src/math.rs`
- `sheaf-db/crates/sheaf-native/src/storage/page_scan.rs`
- `sheaf-db/crates/sheaf-native/src/wal/fallback.rs`
- `sheaf-db/crates/sheaf-native/src/wal/mod.rs`
- `sheaf-db/crates/sheaf-native/tests/ebpf_policy.rs`
- `sheaf-db/crates/sheaf-proofs/src/generated.rs`
- `sheaf-db/crates/sheaf-proofs/src/oracle.rs`
- `sheaf-db/crates/sheaf-proofs/src/rules.rs`
- `sheaf-db/crates/sheaf-query/src/ir/optimizer.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/ast.rs`
- `sheaf-db/crates/sheaf-runtime/src/consensus/gluing.rs`
- `sheaf-db/crates/sheaf-runtime/src/nerve_queue.rs`
- `sheaf-db/crates/sheaf-runtime/src/pinning/mod.rs`
- `sheaf-db/crates/sheaf-runtime/src/pinning/windows.rs`
- `sheaf-db/crates/sheaf-runtime/src/replication/rdma_unsupported.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/catalog.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/reader.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/constants.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/directory.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/sharding.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/zone.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/fiber_epoch.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs`
- `sheaf-db/crates/sheaf-storage/src/topology/mod.rs`
- `sheaf-db/crates/sheaf-vcs/src/chart.rs`
- `sheaf-db/crates/sheaf-vcs/src/complex.rs`
- `sheaf-db/crates/sheaf-vcs/src/diff.rs`
- `sheaf-db/crates/sheaf-vcs/src/lca.rs`
- `sheaf-db/crates/sheaf-vcs/src/least_squares.rs`
- `sheaf-db/crates/sheaf-vcs/src/merkle.rs`
- `sheaf-db/crates/sheaf-vcs/src/section.rs`
- `sheaf-db/crates/sheaf-vcs/src/sharding/cover.rs`
- `sheaf-db/crates/sheaf-vcs/src/sharding/glue.rs`
- `sheaf-db/crates/sheaf-vcs/src/write_target.rs`
- `sheaf-db/crates/sheaf-verify/src/main.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/ddl_morphism.rs` | Debug, Clone, PartialEq |
| `sheaf-db/crates/sheaf-app/src/execution_limits.rs` | Default |
| `sheaf-db/crates/sheaf-app/src/model.rs` | Order, nulls_first, Eq, pages_skipped, pages_total, ... |
| `sheaf-db/crates/sheaf-app/src/page_format.rs` | rows, V2, codec_id, framed, ColumnDesc, ... |
| `sheaf-db/crates/sheaf-app/src/page_stats.rs` | nulls, min, ColumnStats, values, max |
| `sheaf-db/crates/sheaf-app/src/relational_plan.rs` | on, scan, algorithm, JoinPlan |
| `sheaf-db/crates/sheaf-app/src/server.rs` | connections, timeout, ServerOptions, default, optimize |
| `sheaf-db/crates/sheaf-app/src/sql_expr.rs` | order, item |
| `sheaf-db/crates/sheaf-codec/src/alp.rs` | accepts, ty |
| `sheaf-db/crates/sheaf-codec/src/bitpack.rs` | BitPackCodec, id, ty, accepts |
| `sheaf-db/crates/sheaf-codec/src/for_.rs` | accepts, ty |
| `sheaf-db/crates/sheaf-codec/src/fsst.rs` | ty, accepts |
| `sheaf-db/crates/sheaf-codec/src/raw.rs` | _ty, RawCodec, name, id, accepts |
| `sheaf-db/crates/sheaf-codec/src/traits.rs` | U64, Bytes, F32, ColumnType, I64, ... |
| `sheaf-db/crates/sheaf-core/src/morphism/compound.rs` | mask, matrix, CompoundMorphism |
| `sheaf-db/crates/sheaf-core/src/morphism/matrix.rs` | WeightMatrix, rows, x, apply, data, ... |
| `sheaf-db/crates/sheaf-core/src/stalk/bundle.rs` | StalkBundle, continuous, discrete |
| `sheaf-db/crates/sheaf-core/src/stalk/continuous.rs` | new, values, ContinuousStalk, values, dim |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_fiber.rs` | total_bytes, sections_rewritten, bytes_rewritten, sections_total, bytes_copied, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/imdb_q4.rs` | count, name, Q4Row, avg, votes |
| `sheaf-db/crates/sheaf-engine/src/bin/sheaf_db_app.rs` | cell, discrete, face_ids, boundary_refs, FiberSection |
| `sheaf-db/crates/sheaf-kernel/src/solvers/bounds.rs` | BoundsError, sigma, lower, center, InvalidShift, ... |
| `sheaf-db/crates/sheaf-kernel/src/solvers/cg.rs` | max_iter, tol, CgLimits |
| `sheaf-db/crates/sheaf-kernel/src/solvers/harmonic.rs` | cfg, x0, lap, iters, rel_residual, ... |
| `sheaf-db/crates/sheaf-kernel/src/solvers/tikhonov.rs` | tol, check_every, n_threads, lambda, max_iter, ... |
| `sheaf-db/crates/sheaf-native/src/abi.rs` | out, out_len, sheaf_rle_decode_u64, capacity, count, ... |
| `sheaf-db/crates/sheaf-native/src/codec.rs` | rle_decode_u64, BufferTooSmall, InvalidArgument, count, CodecError, ... |
| `sheaf-db/crates/sheaf-native/src/committed_records.rs` | visit, replay, stats, path |
| `sheaf-db/crates/sheaf-native/src/ebpf/loader_unsupported.rs` | Unsupported, capability, LoaderError, Unsupported, UnsupportedLoader, ... |
| `sheaf-db/crates/sheaf-native/src/math.rs` | SpectralInterval, sigma, lower, source, upper, ... |
| `sheaf-db/crates/sheaf-native/src/storage/page_scan.rs` | source, RowRanges, lengths, offsets |
| `sheaf-db/crates/sheaf-native/src/wal/fallback.rs` | EpochSlot, seq, epoch, valid_end, last_seq, ... |
| `sheaf-db/crates/sheaf-native/src/wal/mod.rs` | last_seq, valid_end, records_recovered, recover, truncated_bytes, ... |
| `sheaf-db/crates/sheaf-native/tests/ebpf_policy.rs` | the_loader_reports_unsupported_with_a_named_cause |
| `sheaf-db/crates/sheaf-proofs/src/generated.rs` | rules, name, count, id, EmittedTable, ... |
| `sheaf-db/crates/sheaf-proofs/src/oracle.rs` | LeanNotBuilt, digest, FallbackReason, HandwrittenRules, fallback_reason, ... |
| `sheaf-db/crates/sheaf-proofs/src/rules.rs` | lean_theorem, invariant, VerifiedRule, name, id |
| `sheaf-db/crates/sheaf-query/src/ir/optimizer.rs` | io_cost_per_row, Filter, slices, Join, distinct_values, ... |
| `sheaf-db/crates/sheaf-query/src/syntax/ast.rs` | boundary, energy_threshold, stalk, CellRef, cont_dim, ... |
| `sheaf-db/crates/sheaf-runtime/src/consensus/gluing.rs` | LocalSection, cell, value |
| `sheaf-db/crates/sheaf-runtime/src/nerve_queue.rs` | Empty, f, QueueFull, fmt, RingError |
| `sheaf-db/crates/sheaf-runtime/src/pinning/mod.rs` | pin_current, pinned, PinToken, previous, core |
| `sheaf-db/crates/sheaf-runtime/src/pinning/windows.rs` | GroupAffinity, out, group, reserved, mask |
| `sheaf-db/crates/sheaf-runtime/src/replication/rdma_unsupported.rs` | RdmaUnsupported |
| `sheaf-db/crates/sheaf-storage/src/bcsf/catalog.rs` | generation, ncells, src_fingerprint, SegmentRef, path |
| `sheaf-db/crates/sheaf-storage/src/bcsf/reader.rs` | base_cells, identity, remap, base, Chain, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/constants.rs` | V1, off, Part, SegmentFormat, V2, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/directory.rs` | PartDirEntry, len, crc, type_tag, off, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/sharding.rs` | default, src_fingerprint, generation, path, SegmentRef, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/zone.rs` | entry, zone_map_overlaps_f32, lo, hi, hi, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/fiber_epoch.rs` | EpochAdvanced, EpochMismatch, f, built, SourceChanged, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs` | local, CellRef, batch, shard |
| `sheaf-db/crates/sheaf-storage/src/topology/mod.rs` | SystemCacheTopology |
| `sheaf-db/crates/sheaf-vcs/src/chart.rs` | timestamp, got, expected, last, values, ... |
| `sheaf-db/crates/sheaf-vcs/src/complex.rs` | ru, rv, Edge, u, v |
| `sheaf-db/crates/sheaf-vcs/src/diff.rs` | residual, MergeConflict, energy |
| `sheaf-db/crates/sheaf-vcs/src/lca.rs` | Parallel, Route, Chronological |
| `sheaf-db/crates/sheaf-vcs/src/least_squares.rs` | u, Edge, v |
| `sheaf-db/crates/sheaf-vcs/src/merkle.rs` | topology_root, stalk_root, CommitNode, hash, parent, ... |
| `sheaf-db/crates/sheaf-vcs/src/section.rs` | SectionError, expected, got, DimensionMismatch |
| `sheaf-db/crates/sheaf-vcs/src/sharding/cover.rs` | cells, id, Shard, ghosts |
| `sheaf-db/crates/sheaf-vcs/src/sharding/glue.rs` | owner_value, ghost_value, shard, owner, GlueConflict, ... |
| `sheaf-db/crates/sheaf-vcs/src/write_target.rs` | cell, WriteError, detail |
| `sheaf-db/crates/sheaf-verify/src/main.rs` | Int, 0, 0, Float, Cell |

## Connected Communities

- **src/sharding · Cell** (1 cross-edges)
- **crates · len · aggregate** (1 cross-edges)
- **crates · Expr** (1 cross-edges)
- **src/solvers** (1 cross-edges)
- **crates · Decision** (1 cross-edges)
- **src/ir · Expr** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-32")
explore(operation:"context", task:"understand crates · Clone", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
