---
name: gortex-crates-main-adversarial
description: "Work in the crates · main · adversarial area — 167 symbols across 11 files (80% cohesion)"
---

# crates · main · adversarial

167 symbols | 11 files | 80% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-engine/src/bin/adversarial.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase2_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shadow_paging_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/phys_mem.rs`
- `sheaf-db/crates/sheaf-engine/src/transaction/lock.rs`
- `sheaf-db/crates/sheaf-engine/src/transaction/manager.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/compactor.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/snapshot.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-engine/src/bin/adversarial.rs` | shards, dump_state, state, assert_eq_sets, mem, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/phase2_bench.rs` | p99, iters, v, reader_phase, main, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/shadow_paging_bench.rs` | aggregate, main, r |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/phys_mem.rs` | buf, read_bandwidth_gbs, threads |
| `sheaf-db/crates/sheaf-engine/src/transaction/lock.rs` | locks, new, FaceLocks, n, faces, ... |
| `sheaf-db/crates/sheaf-engine/src/transaction/manager.rs` | insert, commit_seq, stalk, mem, TxnManager, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/compactor.rs` | Job, Merge, tx, merge, respond, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/mem_complex.rs` | registry, wal, snapshot, recover, MemComplex, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs` | ring, wal, flush, RingWal, append, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/snapshot.rs` | base, view, cell, base_alive, map, ... |
| `sheaf-db/crates/sheaf-storage/src/lsp/wal.rs` | WalWriter, path, written, create, buf |

## Entry Points

- `sheaf-db/crates/sheaf-engine/src/bin/phase2_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/adversarial.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/shadow_paging_bench.rs::main`

## Connected Communities

- **crates · collect** (42 cross-edges)
- **crates · push** (26 cross-edges)
- **sheaf-storage/src · len** (14 cross-edges)
- **sheaf-codec/src +24 dirs** (6 cross-edges)
- **src/bin +6 dirs** (3 cross-edges)
- **crates · main · ring_wal_bench** (3 cross-edges)
- **crates · WalError** (2 cross-edges)
- **crates/sheaf-native · RegBufError** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-41")
explore(operation:"context", task:"understand crates · main · adversarial", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-engine/src/bin/phase2_bench.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
