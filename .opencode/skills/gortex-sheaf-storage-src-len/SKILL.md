---
name: gortex-sheaf-storage-src-len
description: "Work in the sheaf-storage/src · len area — 87 symbols across 13 files (73% cohesion)"
---

# sheaf-storage/src · len

87 symbols | 13 files | 73% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-storage/src/bcsf/reader.rs`
- `sheaf-db/crates/sheaf-storage/src/bin/wal_insert_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/colimit.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/compactor.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/delta_wal.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/epoch_wal.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/fiber_epoch.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/graded_log.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/preagg.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/snapshot.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-storage/src/bcsf/reader.rs` | chain_depth |
| `sheaf-db/crates/sheaf-storage/src/bin/wal_insert_bench.rs` | id, p, encode_cell_stack, pct, id, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/colimit.rs` | f, discrete, boundary, decode_cell, id, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/compactor.rs` | merged_cells, MergeStats, pinned, ms, merge_once, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/delta_wal.rs` | round_trip, create, DeltaWal, torn_tail, replay_delta, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/epoch_wal.rs` | replay_epochs, path |
| `sheaf-db/crates/sheaf-storage/src/lsp/fiber_epoch.rs` | reader, base_fingerprint |
| `sheaf-db/crates/sheaf-storage/src/lsp/graded_log.rs` | dir_for, dim |
| `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs` | stalk, boundary, drain_batches, tx_id, encode_op, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/preagg.rs` | groups |
| `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs` | capacity, ring_wal_round_trip |
| `sheaf-db/crates/sheaf-storage/src/lsp/snapshot.rs` | drop |
| `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs` | replay_zero_copy, path, len, payload, end, ... |

## Entry Points

- `sheaf-db/crates/sheaf-storage/src/bin/wal_insert_bench.rs::main`

## Connected Communities

- **crates · push** (12 cross-edges)
- **crates · main · adversarial** (6 cross-edges)
- **crates · len · bottleneck_probe** (4 cross-edges)
- **crates · collect** (3 cross-edges)
- **crates · main · storage · adversarial** (2 cross-edges)
- **crates · main · ring_wal_bench** (2 cross-edges)
- **crates · main · graded_wal_bench** (1 cross-edges)
- **crates · WalError** (1 cross-edges)
- **sheaf-codec/src +24 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-175")
explore(operation:"context", task:"understand sheaf-storage/src · len", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-storage/src/bin/wal_insert_bench.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
