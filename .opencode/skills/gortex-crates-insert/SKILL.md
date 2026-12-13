---
name: gortex-crates-insert
description: "Work in the crates · insert area — 92 symbols across 4 files (85% cohesion)"
---

# crates · insert

92 symbols | 4 files | 85% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-native/tests/hypercell_parity.rs`
- `sheaf-db/crates/sheaf-runtime/src/nerve_lockfree.rs`
- `sheaf-db/crates/sheaf-runtime/src/nerve_partition_map.rs`
- `sheaf-db/crates/sheaf-runtime/src/nerve_queue.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-native/tests/hypercell_parity.rs` | fixture, rows, cols, iteration_exhaustion_is_explicit, invalid_sparse_descriptors_and_numbers_return_errors |
| `sheaf-db/crates/sheaf-runtime/src/nerve_lockfree.rs` | eight_producers_and_eight_consumers_through_the_router |
| `sheaf-db/crates/sheaf-runtime/src/nerve_partition_map.rs` | start, node_count, default, from_ranges, order, ... |
| `sheaf-db/crates/sheaf-runtime/src/nerve_queue.rs` | T, enqueue, limit, pop_batch_stops_at_empty, capacity, ... |

## Connected Communities

- **sheaf-codec/src +24 dirs** (10 cross-edges)
- **crates · main · adversarial** (5 cross-edges)
- **crates · collect** (4 cross-edges)
- **crates · Tok** (4 cross-edges)
- **sheaf-runtime/src · LockFreeNerveRouter** (1 cross-edges)
- **sheaf-runtime/src · new** (1 cross-edges)
- **crates · WalError** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-147")
explore(operation:"context", task:"understand crates · insert", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
