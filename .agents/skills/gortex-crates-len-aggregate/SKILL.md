---
name: gortex-crates-len-aggregate
description: "Work in the crates · len · aggregate area — 387 symbols across 23 files (76% cohesion)"
---

# crates · len · aggregate

387 symbols | 23 files | 76% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/aggregate.rs`
- `sheaf-db/crates/sheaf-app/src/database.rs`
- `sheaf-db/crates/sheaf-app/src/eval.rs`
- `sheaf-db/crates/sheaf-app/src/execution_limits.rs`
- `sheaf-db/crates/sheaf-app/src/execution_output.rs`
- `sheaf-db/crates/sheaf-app/src/execution_rows.rs`
- `sheaf-db/crates/sheaf-app/src/execution_value.rs`
- `sheaf-db/crates/sheaf-app/src/executor.rs`
- `sheaf-db/crates/sheaf-app/src/main.rs`
- `sheaf-db/crates/sheaf-app/src/model.rs`
- `sheaf-db/crates/sheaf-app/src/page_decode.rs`
- `sheaf-db/crates/sheaf-app/src/page_encode.rs`
- `sheaf-db/crates/sheaf-app/src/page_format.rs`
- `sheaf-db/crates/sheaf-app/src/page_scan.rs`
- `sheaf-db/crates/sheaf-app/src/persistence.rs`
- `sheaf-db/crates/sheaf-app/src/service.rs`
- `sheaf-db/crates/sheaf-app/src/sql.rs`
- `sheaf-db/crates/sheaf-app/src/sql_expr.rs`
- `sheaf-db/crates/sheaf-app/src/sql_write.rs`
- `sheaf-db/crates/sheaf-app/src/storage.rs`
- `sheaf-db/crates/sheaf-app/src/topological.rs`
- `sheaf-db/crates/sheaf-app/tests/frontend.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/ast.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/aggregate.rs` | budget, plan, value, update, sink, ... |
| `sheaf-db/crates/sheaf-app/src/database.rs` | statement, prepare, optimize, declaration, statement, ... |
| `sheaf-db/crates/sheaf-app/src/eval.rs` | validate, truth, expr, eval, columns, ... |
| `sheaf-db/crates/sheaf-app/src/execution_limits.rs` | row_bytes, row, release, Budget, bytes, ... |
| `sheaf-db/crates/sheaf-app/src/execution_output.rs` | plan, Record, row, records, order, ... |
| `sheaf-db/crates/sheaf-app/src/execution_rows.rs` | plan, prefix, walk, budget, budget, ... |
| `sheaf-db/crates/sheaf-app/src/execution_value.rs` | hash, values |
| `sheaf-db/crates/sheaf-app/src/executor.rs` | execute, optimize, query, source |
| `sheaf-db/crates/sheaf-app/src/main.rs` | read_file, path |
| `sheaf-db/crates/sheaf-app/src/model.rs` | Min, pages_skipped, table, table, Count, ... |
| `sheaf-db/crates/sheaf-app/src/page_decode.rs` | header, header_len, decode_v2, dict, bytes |
| `sheaf-db/crates/sheaf-app/src/page_encode.rs` | rows, dict, columns, encode_page, dictionary_id, ... |
| `sheaf-db/crates/sheaf-app/src/page_format.rs` | columns, bytes, crc32c, equal_rows_share_a_fingerprint_and_a_changed_row_does_not, to_bytes, ... |
| `sheaf-db/crates/sheaf-app/src/page_scan.rs` | decode, bytes, backend, spine, plan, ... |
| `sheaf-db/crates/sheaf-app/src/persistence.rs` | apply, log_path, directory, wal, replay, ... |
| `sheaf-db/crates/sheaf-app/src/service.rs` | request, execute, bytes, handle |
| `sheaf-db/crates/sheaf-app/src/sql.rs` | q, relation, query, query_modifiers, statement, ... |
| `sheaf-db/crates/sheaf-app/src/sql_expr.rs` | relation, expr, wildcard, projection, o, ... |
| `sheaf-db/crates/sheaf-app/src/sql_write.rs` | write_table, delete, table, c, i, ... |
| `sheaf-db/crates/sheaf-app/src/storage.rs` | columns, rows, row, columns, pages, ... |
| `sheaf-db/crates/sheaf-app/src/topological.rs` | source, aggregate, compact, from, local, ... |
| `sheaf-db/crates/sheaf-app/tests/frontend.rs` | roundtrip, text, request_and_nesting_limits_ignore_quoted_text, roundtrip_all_query_clauses, update_and_delete_filters, ... |
| `sheaf-db/crates/sheaf-query/src/syntax/ast.rs` | MorphDef, proj_fields, SectionEnergy, 0, CohomologyState, ... |

## Connected Communities

- **crates · collect** (18 cross-edges)
- **crates · Value** (16 cross-edges)
- **crates · Expr** (8 cross-edges)
- **sheaf-codec/src +24 dirs** (5 cross-edges)
- **crates · run_sql** (4 cross-edges)
- **crates · pin** (4 cross-edges)
- **sheaf-app/src · a_range_predicate_prunes_a_page…** (3 cross-edges)
- **crates · Token** (3 cross-edges)
- **crates · AggFn** (2 cross-edges)
- **sheaf-app/src · label** (2 cross-edges)
- **crates · Lit** (2 cross-edges)
- **crates · new** (1 cross-edges)
- **src/storage · page_ranges** (1 cross-edges)
- **sheaf-app/src · a_null_bitmap_marks_the_stated_…** (1 cross-edges)
- **crates · Tok** (1 cross-edges)
- **crates · WalError** (1 cross-edges)
- **crates/sheaf-app · Limits** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-15")
explore(operation:"context", task:"understand crates · len · aggregate", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
