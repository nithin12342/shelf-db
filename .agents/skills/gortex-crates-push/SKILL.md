---
name: gortex-crates-push
description: "Work in the crates · push area — 233 symbols across 44 files (78% cohesion)"
---

# crates · push

233 symbols | 44 files | 78% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/flight/producer.rs`
- `sheaf-db/crates/sheaf-core/src/morphism/compound.rs`
- `sheaf-db/crates/sheaf-core/src/morphism/matrix.rs`
- `sheaf-db/crates/sheaf-core/src/poset/id.rs`
- `sheaf-db/crates/sheaf-core/src/stalk/discrete.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/colimit_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/fiber_lifecycle_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/fused_scan_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/graph_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/join_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/mt_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase3_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase5_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase6_adv.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase6_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase7_adv.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase7_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/range_slice_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/real_load_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shadow_paging_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/streaming_rw_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/timeseries_dense_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/timeseries_shelf_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/tpch_scan_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/arena.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/builder.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/fiber_domain.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/indices.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/name_lookup.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/offsets.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/partition.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/reader.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/bytes.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/directory.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/segment/write.rs`
- `sheaf-db/crates/sheaf-storage/src/bin/index_sidecar_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/bin/partition_sidecar_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/bin/phase1_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/bin/segment_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/dense_ts.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/snapshot.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs`
- `sheaf-db/crates/sheaf-storage/tests/segment_golden.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/flight/producer.rs` | rows, extend |
| `sheaf-db/crates/sheaf-core/src/morphism/compound.rs` | identity_like |
| `sheaf-db/crates/sheaf-core/src/morphism/matrix.rs` | project_4_to_2 |
| `sheaf-db/crates/sheaf-core/src/poset/id.rs` | as_u64, dim, new, dim, CellId, ... |
| `sheaf-db/crates/sheaf-core/src/stalk/discrete.rs` | DiscreteStalk, other, from_u64, v, eq_bytes, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/colimit_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/fiber_lifecycle_bench.rs` | base_reader |
| `sheaf-db/crates/sheaf-engine/src/bin/fused_scan_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/graph_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/join_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/mt_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/phase3_bench.rs` | noisy_fixture, state, xorshift |
| `sheaf-db/crates/sheaf-engine/src/bin/phase5_bench.rs` | main, full_program5, query |
| `sheaf-db/crates/sheaf-engine/src/bin/phase6_adv.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/phase6_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/phase7_adv.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/phase7_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/range_slice_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/real_load_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/shadow_paging_bench.rs` | base_reader |
| `sheaf-db/crates/sheaf-engine/src/bin/streaming_rw_bench.rs` | main, chrono_like_now |
| `sheaf-db/crates/sheaf-engine/src/bin/timeseries_dense_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/timeseries_shelf_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/tpch_scan_bench.rs` | main |
| `sheaf-db/crates/sheaf-storage/src/bcsf/arena.rs` | cell, morph |
| `sheaf-db/crates/sheaf-storage/src/bcsf/builder.rs` | reader, end, cell_map, remap, finish_live, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/fiber_domain.rs` | flush |
| `sheaf-db/crates/sheaf-storage/src/bcsf/indices.rs` | indices, IncidenceIndices |
| `sheaf-db/crates/sheaf-storage/src/bcsf/name_lookup.rs` | reader, fields, offset, cell, extract_bool, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/offsets.rs` | offsets, cell, CellOffsets, range |
| `sheaf-db/crates/sheaf-storage/src/bcsf/partition.rs` | reader, reader, cell, ghosts_cover_boundaries, partition, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/reader.rs` | delta, offsets, fragment_max_id, cell, resolve, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/bytes.rs` | f32_bytes, v, u64_bytes, v, v, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/directory.rs` | e, h, put_part_dir |
| `sheaf-db/crates/sheaf-storage/src/bcsf/segment/write.rs` | generation, write_segment_v2, src_fingerprint, write_segment, src_fingerprint, ... |
| `sheaf-db/crates/sheaf-storage/src/bin/index_sidecar_bench.rs` | cell, build_reader, value_of, reader |
| `sheaf-db/crates/sheaf-storage/src/bin/partition_sidecar_bench.rs` | build_reader |
| `sheaf-db/crates/sheaf-storage/src/bin/phase1_bench.rs` | state, xorshift, main, assert_send_sync, T |
| `sheaf-db/crates/sheaf-storage/src/bin/segment_bench.rs` | same, a, build, main, b |
| `sheaf-db/crates/sheaf-storage/src/lsp/dense_ts.rs` | timestamps, hi, ts_byte_offset, exactness, to_dense_ts, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs` | src_fingerprint, generation, install_base, new_base, generation, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/snapshot.rs` | min_pinned, map |
| `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs` | is_empty |
| `sheaf-db/crates/sheaf-storage/tests/segment_golden.rs` | name, fixture, write_fixture |

## Entry Points

- `sheaf-db/crates/sheaf-engine/src/bin/streaming_rw_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/graph_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/phase5_bench.rs::main`
- `sheaf-db/crates/sheaf-storage/src/bin/phase1_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/real_load_bench.rs::main`

## Connected Communities

- **crates · collect** (35 cross-edges)
- **sheaf-codec/src +24 dirs** (23 cross-edges)
- **crates · read** (19 cross-edges)
- **crates · len · bottleneck_probe** (10 cross-edges)
- **crates · main · hodge_bench** (7 cross-edges)
- **src/bin +6 dirs** (3 cross-edges)
- **crates · main · graded_wal_bench** (3 cross-edges)
- **sheaf-storage/src · len** (3 cross-edges)
- **crates · main · adversarial** (2 cross-edges)
- **crates · Tok** (2 cross-edges)
- **bcsf/segment · open_segment_v2** (1 cross-edges)
- **crates · main · ring_wal_bench** (1 cross-edges)
- **crates · AlignedBuf64** (1 cross-edges)
- **src/bin · main · bench_args** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-156")
explore(operation:"context", task:"understand crates · push", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-engine/src/bin/streaming_rw_bench.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
