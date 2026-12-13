---
name: gortex-crates-token
description: "Work in the crates · Token area — 87 symbols across 6 files (83% cohesion)"
---

# crates · Token

87 symbols | 6 files | 83% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/ddl_morphism.rs`
- `sheaf-db/crates/sheaf-app/src/model.rs`
- `sheaf-db/crates/sheaf-app/src/sql.rs`
- `sheaf-db/crates/sheaf-app/src/sql_guard.rs`
- `sheaf-db/crates/sheaf-app/src/tql.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/parser.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/ddl_morphism.rs` | LParen, Ident, source, 0, Arrow, ... |
| `sheaf-db/crates/sheaf-app/src/model.rs` | name, matrix, from, Projection, projection, ... |
| `sheaf-db/crates/sheaf-app/src/sql.rs` | parse, text, parse, parse, T, ... |
| `sheaf-db/crates/sheaf-app/src/sql_guard.rs` | text, keyword, reject_before_constructing_parser, tokens, expected, ... |
| `sheaf-db/crates/sheaf-app/src/tql.rs` | token, tokens, text, relation, aggregates, ... |
| `sheaf-db/crates/sheaf-query/src/syntax/parser.rs` | new, toks |

## Connected Communities

- **crates · len · aggregate** (20 cross-edges)
- **sheaf-codec/src +24 dirs** (7 cross-edges)
- **crates · collect** (4 cross-edges)
- **crates · Expr** (1 cross-edges)
- **crates · run_sql** (1 cross-edges)
- **crates · main · adversarial** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-23")
explore(operation:"context", task:"understand crates · Token", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
