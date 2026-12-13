---
name: gortex-crates-expr
description: "Work in the crates · Expr area — 98 symbols across 9 files (72% cohesion)"
---

# crates · Expr

98 symbols | 9 files | 72% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/aggregate.rs`
- `sheaf-db/crates/sheaf-app/src/eval.rs`
- `sheaf-db/crates/sheaf-app/src/execution_validate.rs`
- `sheaf-db/crates/sheaf-app/src/model.rs`
- `sheaf-db/crates/sheaf-app/src/page_stats.rs`
- `sheaf-db/crates/sheaf-app/src/relational_plan.rs`
- `sheaf-db/crates/sheaf-app/src/sql_expr.rs`
- `sheaf-db/crates/sheaf-app/src/topological.rs`
- `sheaf-db/crates/sheaf-engine/src/bin/shared/corpus.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/aggregate.rs` | specs, expr, collect |
| `sheaf-db/crates/sheaf-app/src/eval.rs` | expr, relation, depth, resolve, columns, ... |
| `sheaf-db/crates/sheaf-app/src/execution_validate.rs` | expr, expr, groups, relations, safe_predicate, ... |
| `sheaf-db/crates/sheaf-app/src/model.rs` | expr, And, name, Literal, Gt, ... |
| `sheaf-db/crates/sheaf-app/src/page_stats.rs` | op, columns, might_match, classify, op, ... |
| `sheaf-db/crates/sheaf-app/src/relational_plan.rs` | expr, depth, expand_aliases, projection |
| `sheaf-db/crates/sheaf-app/src/sql_expr.rs` | f, ident, expr, group, aggregates, ... |
| `sheaf-db/crates/sheaf-app/src/topological.rs` | expression, e |
| `sheaf-db/crates/sheaf-engine/src/bin/shared/corpus.rs` | eval_expr, e, env |

## Connected Communities

- **crates · Value** (8 cross-edges)
- **crates · len · aggregate** (6 cross-edges)
- **crates · Lit** (2 cross-edges)
- **sheaf-app/src · render** (2 cross-edges)
- **crates · run_sql** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-12")
explore(operation:"context", task:"understand crates · Expr", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
