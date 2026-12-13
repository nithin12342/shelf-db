---
name: gortex-sheaf-vcs-src-add-edge
description: "Work in the sheaf-vcs/src · add_edge area — 93 symbols across 8 files (83% cohesion)"
---

# sheaf-vcs/src · add_edge

93 symbols | 8 files | 83% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-vcs/src/chart.rs`
- `sheaf-db/crates/sheaf-vcs/src/complex.rs`
- `sheaf-db/crates/sheaf-vcs/src/diff.rs`
- `sheaf-db/crates/sheaf-vcs/src/lca.rs`
- `sheaf-db/crates/sheaf-vcs/src/merkle.rs`
- `sheaf-db/crates/sheaf-vcs/src/repo.rs`
- `sheaf-db/crates/sheaf-vcs/src/section.rs`
- `sheaf-db/crates/sheaf-vcs/src/wave_executor.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-vcs/src/chart.rs` | c, ChartRegistry, values, new, append, ... |
| `sheaf-db/crates/sheaf-vcs/src/complex.rs` | x, rv, data, ru, vertex_count, ... |
| `sheaf-db/crates/sheaf-vcs/src/diff.rs` | before, changed_cells, c, after |
| `sheaf-db/crates/sheaf-vcs/src/lca.rs` | same_cell_conflicts_with_itself, adjacent_stars_route_chronological, shared_cells, route, complex, ... |
| `sheaf-db/crates/sheaf-vcs/src/merkle.rs` | line |
| `sheaf-db/crates/sheaf-vcs/src/repo.rs` | plan_writes_separates_orthogonal_cells, cells, plan_writes |
| `sheaf-db/crates/sheaf-vcs/src/section.rs` | coboundary, c, c, energy |
| `sheaf-db/crates/sheaf-vcs/src/wave_executor.rs` | triangle_cells_run_in_three_ordered_waves |

## Connected Communities

- **sheaf-vcs/src · append** (6 cross-edges)
- **crates · execute** (4 cross-edges)
- **crates · collect** (4 cross-edges)
- **sheaf-vcs/src · Section** (3 cross-edges)
- **src/bin +6 dirs** (3 cross-edges)
- **sheaf-vcs/src · commit** (1 cross-edges)
- **sheaf-codec/src +24 dirs** (1 cross-edges)
- **sheaf-vcs/src · report_accumulates_waves_and_ce…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-186")
explore(operation:"context", task:"understand sheaf-vcs/src · add_edge", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
