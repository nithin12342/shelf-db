---
name: gortex-crates-tok
description: "Work in the crates · Tok area — 117 symbols across 10 files (89% cohesion)"
---

# crates · Tok

117 symbols | 10 files | 89% cohesion

## When to Use

Use this skill when working on files in:
- `sheaf-db/crates/sheaf-app/src/topological.rs`
- `sheaf-db/crates/sheaf-codec/src/select.rs`
- `sheaf-db/crates/sheaf-codec/tests/roundtrip.rs`
- `sheaf-db/crates/sheaf-kernel/src/solvers/bounds.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/ast.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/define_parser.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/expr_parser.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/lexer.rs`
- `sheaf-db/crates/sheaf-query/src/syntax/parser.rs`
- `sheaf-db/crates/sheaf-vcs/tests/sharding.rs`

## Key Files

| File | Symbols |
|------|---------|
| `sheaf-db/crates/sheaf-app/src/topological.rs` | source, limits, frontend |
| `sheaf-db/crates/sheaf-codec/src/select.rs` | an_unknown_id_is_rejected |
| `sheaf-db/crates/sheaf-codec/tests/roundtrip.rs` | every_unknown_codec_id_is_reported |
| `sheaf-db/crates/sheaf-kernel/src/solvers/bounds.rs` | lambda_max, of, mu, center_and_radius_reconstruct_the_endpoints, invalid_inputs_are_rejected |
| `sheaf-db/crates/sheaf-query/src/syntax/ast.rs` | name, 0, lit, from_name, path, ... |
| `sheaf-db/crates/sheaf-query/src/syntax/define_parser.rs` | parse_float_list, want, eat_word_named, parse_define, want, ... |
| `sheaf-db/crates/sheaf-query/src/syntax/expr_parser.rs` | parse_unary, parse_and, parse_or |
| `sheaf-db/crates/sheaf-query/src/syntax/lexer.rs` | Spanned, LBracket, 0, Arrow, Dot, ... |
| `sheaf-db/crates/sheaf-query/src/syntax/parser.rs` | Parser, t, src, kw, toks, ... |
| `sheaf-db/crates/sheaf-vcs/tests/sharding.rs` | zero_shards_and_missing_endpoints_are_rejected |

## Connected Communities

- **crates · len · aggregate** (6 cross-edges)
- **crates · run_sql** (4 cross-edges)
- **sheaf-codec/src +24 dirs** (4 cross-edges)
- **crates · Token** (3 cross-edges)
- **crates · collect** (1 cross-edges)
- **crates/sheaf-native · KernelError** (1 cross-edges)
- **crates/sheaf-codec** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-136")
explore(operation:"context", task:"understand crates · Tok", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
