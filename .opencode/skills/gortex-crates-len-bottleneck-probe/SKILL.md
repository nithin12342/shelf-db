---
name: gortex-crates-len-bottleneck-probe
description: "Work in the crates · len · bottleneck_probe area — 99 symbols across 11 files (76% cohesion)"
---

# crates · len · bottleneck_probe

99 symbols | 11 files | 76% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-engine/src/bin/bottleneck_probe.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/arrow_layout.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/catalog.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/coord.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/cover.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/encoding.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/fiber_domain.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/name_lookup.rs`
- `sheaf-db/crates/sheaf-storage/src/bcsf/partition.rs`
- `sheaf-db/crates/sheaf-storage/src/bin/partition_sidecar_bench.rs`
- `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-engine/src/bin/bottleneck_probe.rs` | main |
| `sheaf-db/crates/sheaf-storage/src/bcsf/arrow_layout.rs` | len, is_empty |
| `sheaf-db/crates/sheaf-storage/src/bcsf/catalog.rs` | to_sidecar, path, write_sidecar, bytes, from_sidecar |
| `sheaf-db/crates/sheaf-storage/src/bcsf/coord.rs` | p, q, fused_revenue |
| `sheaf-db/crates/sheaf-storage/src/bcsf/cover.rs` | hyperedge_to_domain, _reader, cover_meets_gate, split_count, interior_count, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/encoding.rs` | pos, delta_empty, varint_round_trip, values, out, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/fiber_domain.rs` | sorted, key, domain_bytes, key_lo, lookup, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/name_lookup.rs` | src_fingerprint, generation, bytes, from_sidecar, to_sidecar, ... |
| `sheaf-db/crates/sheaf-storage/src/bcsf/partition.rs` | domains_fit_l3, from_sidecar, path, cell_range, path, ... |
| `sheaf-db/crates/sheaf-storage/src/bin/partition_sidecar_bench.rs` | dir, main, write_phase, verify_phase |
| `sheaf-db/crates/sheaf-storage/src/lsp/ring_wal.rs` | crc_state_finish, crc_hw, crc_state_init, data, state |

## Entry Points

- `sheaf-db/crates/sheaf-engine/src/bin/bottleneck_probe.rs::main`

## Connected Communities

- **crates · push** (23 cross-edges)
- **src/bin +6 dirs** (2 cross-edges)
- **crates · read** (2 cross-edges)
- **crates · collect** (1 cross-edges)
- **src/lsp · crc_state_update** (1 cross-edges)
- **crates · main · adversarial** (1 cross-edges)
- **crates · run_sql** (1 cross-edges)
- **crates · Tok** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-159")
explore(operation:"context", task:"understand crates · len · bottleneck_probe", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-engine/src/bin/bottleneck_probe.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
