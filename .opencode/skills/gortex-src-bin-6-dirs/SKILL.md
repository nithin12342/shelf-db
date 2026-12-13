---
name: gortex-src-bin-6-dirs
description: "Work in the src/bin +6 dirs area — 80 symbols across 7 files (72% cohesion)"
---

# src/bin +6 dirs

80 symbols | 7 files | 72% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-engine/src/bin/q1_kernel_bench.rs`
- `sheaf-db/crates/sheaf-kernel-macros/tests/proc_macro_test.rs`
- `sheaf-db/crates/sheaf-kernel/src/simd/mt_scan.rs`
- `sheaf-db/crates/sheaf-native/tests/kernel_parity.rs`
- `sheaf-db/crates/sheaf-query/src/ir/validator.rs`
- `sheaf-db/crates/sheaf-runtime/src/pin.rs`
- `sheaf-db/tests/e2e/von_neumann/tools/crc_pass.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-engine/src/bin/q1_kernel_bench.rs` | ratings, nr, ratings, shard_of, variant_sharded, ... |
| `sheaf-db/crates/sheaf-kernel-macros/tests/proc_macro_test.rs` | data, unroll_macro_keeps_runtime_result, sum_lanes |
| `sheaf-db/crates/sheaf-kernel/src/simd/mt_scan.rs` | partitioned_sum, p, q, n_threads |
| `sheaf-db/crates/sheaf-native/tests/kernel_parity.rs` | morton_keys_roundtrip, identity, coboundary_matches_dense_oracle, Lcg, x, ... |
| `sheaf-db/crates/sheaf-query/src/ir/validator.rs` | _hyper_dim, check_eulerian_delta2, check_coboundary_ortho, boundary_dims, parity_signs, ... |
| `sheaf-db/crates/sheaf-runtime/src/pin.rs` | sum |
| `sheaf-db/tests/e2e/von_neumann/tools/crc_pass.rs` | data, crc32c_sw, main |

## Connected Communities

- **crates · collect** (15 cross-edges)
- **crates/sheaf-native · KernelError** (3 cross-edges)
- **crates · main · adversarial** (2 cross-edges)
- **sheaf-codec/src +24 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-117")
explore(operation:"context", task:"understand src/bin +6 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
