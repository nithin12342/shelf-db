---
name: gortex-crates-new
description: "Work in the crates · new area — 80 symbols across 5 files (87% cohesion)"
---

# crates · new

80 symbols | 5 files | 87% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/model.rs`
- `sheaf-db/crates/sheaf-app/src/pg_codec.rs`
- `sheaf-db/crates/sheaf-app/src/pg_sql.rs`
- `sheaf-db/crates/sheaf-app/src/pgwire.rs`
- `sheaf-db/crates/sheaf-runtime/build.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/model.rs` | text |
| `sheaf-db/crates/sheaf-app/src/pg_codec.rs` | stream, text, body, new, bytes, ... |
| `sheaf-db/crates/sheaf-app/src/pg_sql.rs` | analyze, text, optimize, explain, output, ... |
| `sheaf-db/crates/sheaf-app/src/pgwire.rs` | session, take_string, serve, startup_parameters, bytes, ... |
| `sheaf-db/crates/sheaf-runtime/build.rs` | main |

## Connected Communities

- **crates · len · aggregate** (20 cross-edges)
- **crates · Result** (2 cross-edges)
- **crates · collect** (1 cross-edges)
- **sheaf-codec/src +24 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-18")
explore(operation:"context", task:"understand crates · new", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
