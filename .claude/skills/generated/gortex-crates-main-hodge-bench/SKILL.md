---
name: gortex-crates-main-hodge-bench
description: "Work in the crates · main · hodge_bench area — 99 symbols across 9 files (84% cohesion)"
---

# crates · main · hodge_bench

99 symbols | 9 files | 84% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-engine/src/bin/hodge_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/p0_gates_bench.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase3_adv.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/phase3_bench.rs`
- `sheaf-db/crates/sheaf-kernel/src/operators/coboundary.rs`
- `sheaf-db/crates/sheaf-kernel/src/operators/energy.rs`
- `sheaf-db/crates/sheaf-kernel/src/operators/laplacian.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/chebyshev.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/hodge.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-engine/src/bin/hodge_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/p0_gates_bench.rs` | main |
| `sheaf-db/crates/sheaf-engine/src/bin/phase3_adv.rs` | rint, b, main, a, b, ... |
| `sheaf-db/crates/sheaf-engine/src/bin/phase3_bench.rs` | payload, hand_fixture, class, main, class_of, ... |
| `sheaf-db/crates/sheaf-kernel/src/operators/coboundary.rs` | stalks, cell_energy, signs, faces, residual_into, ... |
| `sheaf-db/crates/sheaf-kernel/src/operators/energy.rs` | stalks, dirichlet_energy, ops |
| `sheaf-db/crates/sheaf-kernel/src/operators/laplacian.rs` | x, x, SheafLaplacian, block_jacobi_cached, is_diag, ... |
| `sheaf-db/crates/sheaf-kernel/src/solvers/chebyshev.rs` | b, lmax, lambda_max_power, mu, iters, ... |
| `sheaf-db/crates/sheaf-kernel/src/solvers/hodge.rs` | omega, hodge_start, x0, lap, lambda, ... |

## Entry Points

- `sheaf-db/crates/sheaf-engine/src/bin/phase3_adv.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/phase3_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/p0_gates_bench.rs::main`
- `sheaf-db/crates/sheaf-engine/src/bin/hodge_bench.rs::main`

## Connected Communities

- **crates · collect** (18 cross-edges)
- **crates · push** (9 cross-edges)
- **src/bin +6 dirs** (3 cross-edges)
- **crates · main · adversarial** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-47")
explore(operation:"context", task:"understand crates · main · hodge_bench", format:"gcx")
relations(operation:"usages", target:{symbol:"sheaf-db/crates/sheaf-engine/src/bin/phase3_adv.rs::main"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
