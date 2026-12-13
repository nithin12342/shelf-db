---
name: gortex-crates-sheaf-native-kernelerror
description: "Work in the crates/sheaf-native · KernelError area — 282 symbols across 6 files (95% cohesion)"
---

# crates/sheaf-native · KernelError

282 symbols | 6 files | 95% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-native/src/abi.rs`
- `sheaf-db/crates/sheaf-native/src/kernel/fallback.rs`
- `sheaf-db/crates/sheaf-native/src/kernel/mod.rs`
- `sheaf-db/crates/sheaf-native/src/kernel/native.rs`
- `sheaf-db/crates/sheaf-native/src/math.rs`
- `sheaf-db/crates/sheaf-native/tests/abi_fuzz.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-native/src/abi.rs` | stalk_dim, sheaf_kernel_cpu_features, edge_dst, edge_vec, scratch_edges, ... |
| `sheaf-db/crates/sheaf-native/src/kernel/fallback.rs` | edge_vec, base, out, max_iters, coboundary, ... |
| `sheaf-db/crates/sheaf-native/src/kernel/mod.rs` | edge_vec, cx, delta_out, cx, values, ... |
| `sheaf-db/crates/sheaf-native/src/kernel/native.rs` | scratch_edges, desc, scratch, cx, coboundary_adjoint, ... |
| `sheaf-db/crates/sheaf-native/src/math.rs` | complex, h1_solve, values, tolerance, max_iterations, ... |
| `sheaf-db/crates/sheaf-native/tests/abi_fuzz.rs` | malformed_complex_specs_return_named_errors, zero_length_buffers_do_not_panic, kernels |

## Connected Communities

- **src/bin +6 dirs** (5 cross-edges)
- **crates · collect** (2 cross-edges)
- **crates/sheaf-native · solve_fallback** (1 cross-edges)
- **crates · run_sql** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-95")
explore(operation:"context", task:"understand crates/sheaf-native · KernelError", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
