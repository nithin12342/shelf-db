---
name: gortex-crates-value
description: "Work in the crates · Value area — 116 symbols across 17 files (70% cohesion)"
---

# crates · Value

116 symbols | 17 files | 70% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/aggregate.rs`
- `sheaf-db/crates/sheaf-app/src/bin/tick_bench.rs`
- `sheaf-db/crates/sheaf-app/src/eval.rs`
- `sheaf-db/crates/sheaf-app/src/execution_output.rs`
- `sheaf-db/crates/sheaf-app/src/execution_value.rs`
- `sheaf-db/crates/sheaf-app/src/model.rs`
- `sheaf-db/crates/sheaf-app/src/page_decode.rs`
- `sheaf-db/crates/sheaf-app/src/page_encode.rs`
- `sheaf-db/crates/sheaf-app/src/page_format.rs`
- `sheaf-db/crates/sheaf-app/src/sql_expr.rs`
- `sheaf-db/crates/sheaf-app/src/topological.rs`
- `sheaf-db/crates/sheaf-app/tests/network.rs`
- `sheaf-db/crates/sheaf-app/tests/tick_aggregate.rs`
- `sheaf-db/crates/sheaf-trilateral/src/checksum.rs`
- `sheaf-db/crates/sheaf-trilateral/src/external.rs`
- `sheaf-db/crates/sheaf-trilateral/src/main.rs`
- `sheaf-db/crates/sheaf-trilateral/src/queries.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/aggregate.rs` | finish, spec |
| `sheaf-db/crates/sheaf-app/src/bin/tick_bench.rs` | load_rows, database, limit |
| `sheaf-db/crates/sheaf-app/src/eval.rs` | row, value, expr, boolean, op, ... |
| `sheaf-db/crates/sheaf-app/src/execution_output.rs` | finish |
| `sheaf-db/crates/sheaf-app/src/execution_value.rs` | op, arithmetic, right, same, integer, ... |
| `sheaf-db/crates/sheaf-app/src/model.rs` | 0, Null, Text, 0, 0, ... |
| `sheaf-db/crates/sheaf-app/src/page_decode.rs` | bitmap, dict, expand_column, rows, decoded, ... |
| `sheaf-db/crates/sheaf-app/src/page_encode.rs` | rows, body, index, encode_column, column, ... |
| `sheaf-db/crates/sheaf-app/src/page_format.rs` | value_bytes, value, from_tag, Float, an_unknown_type_tag_is_rejected, ... |
| `sheaf-db/crates/sheaf-app/src/sql_expr.rs` | number, expr, text, literal |
| `sheaf-db/crates/sheaf-app/src/topological.rs` | value, finish, add, value, what, ... |
| `sheaf-db/crates/sheaf-app/tests/network.rs` | command_entrypoint_reports_errors_and_memory_only_init |
| `sheaf-db/crates/sheaf-app/tests/tick_aggregate.rs` | value, last_and_max_use_scan_order, number |
| `sheaf-db/crates/sheaf-trilateral/src/checksum.rs` | cell_text, value, of_rows, scalar_text, rows, ... |
| `sheaf-db/crates/sheaf-trilateral/src/external.rs` | row, to_json |
| `sheaf-db/crates/sheaf-trilateral/src/main.rs` | error, run, rows, text, rendered_tql, ... |
| `sheaf-db/crates/sheaf-trilateral/src/queries.rs` | Query, all, sql, id |

## Connected Communities

- **crates · len · aggregate** (10 cross-edges)
- **sheaf-codec/src +24 dirs** (8 cross-edges)
- **crates · collect** (6 cross-edges)
- **sheaf-app/src · a_null_bitmap_marks_the_stated_…** (4 cross-edges)
- **crates · Expr** (2 cross-edges)
- **sheaf-trilateral/src** (2 cross-edges)
- **crates · run_sql** (2 cross-edges)
- **crates/sheaf-app · Limits** (1 cross-edges)
- **crates · push** (1 cross-edges)
- **src/bin · parse** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-13")
explore(operation:"context", task:"understand crates · Value", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
