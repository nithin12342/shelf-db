# Gate 1 Selection: Five Features With Lexer and Parser Coverage

Timestamp: 2026-12-26_21-19-02, local time 21:19:02 +05:30 (Asia/Kolkata).
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Start commit: 936d197d0f75dc5116a62c66fadd6ab0f24cd8a0.
End commit: no commit occurred.
Phase state: Gate 1 complete, stopped for review.

## 1. Result

Exactly five canonical feature IDs are selected. Four need Topological Query Language (TQL) lexer and parser updates. One is a storage and execution pushdown feature. No code changed in Gate 1.

Table 1 answers this question: what are the five selected features and their exact tokens, productions, and code paths? Rows are selected features. Columns are the canonical ID, verbatim term, lexer token, parser production, AST or IR node, and production execution path.

| Canonical ID | Verbatim term | Lexer token | Parser production | AST or IR node | Production execution path |
|---|---|---|---|---|---|
| FEAT-00306 | approx_count_distinct | `Tok::Kw("APPROX_COUNT_DISTINCT")` added to `KEYWORDS` in `syntax/lexer.rs` | `Parser.parse_aggregate_parts` in `syntax/emit_parser.rs` | `AggFn::ApproxCountDistinct` added in `syntax/ast.rs`, lowered in `ir/fiber_plan.rs` | `sheaf-app/src/exec/fold.rs` using `HyperLogLog` in `sheaf-app/src/exec/sketch.rs` |
| FEAT-04770 | median | `Tok::Kw("MEDIAN")` added to `KEYWORDS` in `syntax/lexer.rs` | `Parser.parse_aggregate_parts` extended to accept keyword tokens | `AggFn::Median` in `syntax/ast.rs`, lowered in `ir/fiber_plan.rs` | `sheaf-app/src/exec/fold.rs` and `exec/agg_bucket.rs` with linear interpolation |
| FEAT-06242 | quantile | `Tok::Kw("QUANTILE")` added to `KEYWORDS` in `syntax/lexer.rs` | `Parser.parse_aggregate_parts` with `(path, q)` and q in `[0, 1]` | `AggFn::Quantile(f64)` in `syntax/ast.rs`, lowered in `ir/fiber_plan.rs` | `sheaf-app/src/exec/fold.rs` and `exec/agg_bucket.rs` |
| FEAT-07984 | stddev | `Tok::Kw("STDDEV")` added to `KEYWORDS` in `syntax/lexer.rs` | `Parser.parse_aggregate_parts` extended to accept keyword tokens | `AggFn::StdDev` in `syntax/ast.rs`, lowered in `ir/fiber_plan.rs` | `sheaf-app/src/exec/fold.rs` and `exec/acc.rs` with sample variance |
| FEAT-01822 | derived_condition_pushdown | No new token. TQL `WHERE` uses existing `Tok::Kw("WHERE")` | `Parser.parse_where` and `Expr` predicate tree in `syntax/expr_parser.rs` | `Query.where_clause` in `syntax/ast.rs`, predicate lowering in `ir/validator.rs` | `sheaf-storage/src/bcsf/segment/zone.rs`, `bcsf/coord.rs`, `bcsf/offsets.rs`, `native/storage-zig/src/bcsf_block.zig` (`blockMatches`), called from `sheaf-app/src/exec/topological.rs` and `exec/sieve.rs` |

## 2. Traceability

Table 2 answers this question: which registry rows and test slots bind the five selections? Rows are selected features. Columns are the canonical ID, batch, test module path, and slot range.

| Canonical ID | Batch | Test module path | Slot range |
|---|---|---|---|
| FEAT-00306 | BATCH-112 | `sheaf-db/tests/verification_suite_2026-12-26_16-03-33/cpp_kernels/BATCH-112/FEAT-00306` | T01_FUNCTIONAL to T08_FAILURE_RECOVERY |
| FEAT-04770 | BATCH-110 | `sheaf-db/tests/verification_suite_2026-12-26_16-03-33/cpp_kernels/BATCH-110/FEAT-04770` | T01_FUNCTIONAL to T08_FAILURE_RECOVERY |
| FEAT-06242 | BATCH-110 | `sheaf-db/tests/verification_suite_2026-12-26_16-03-33/cpp_kernels/BATCH-110/FEAT-06242` | T01_FUNCTIONAL to T08_FAILURE_RECOVERY |
| FEAT-07984 | BATCH-110 | `sheaf-db/tests/verification_suite_2026-12-26_16-03-33/cpp_kernels/BATCH-110/FEAT-07984` | T01_FUNCTIONAL to T08_FAILURE_RECOVERY |
| FEAT-01822 | BATCH-060 | `sheaf-db/tests/verification_suite_2026-12-26_16-03-33/rust_general_operations/BATCH-060/FEAT-01822` | T01_FUNCTIONAL to T08_FAILURE_RECOVERY |

## 3. Source database inspiration

Table 3 answers this question: which source database inspired each selected term? Rows are selected features. Columns are the canonical ID, verbatim term, source database, source identifier, and status.

| Canonical ID | Verbatim term | Source database type | Source ID | Status |
|---|---|---|---|---|
| FEAT-00306 | approx_count_distinct | DuckDB, analytical column store | SRC-001, `01_CORE_SEVEN/DuckDB` | Verified from alias index |
| FEAT-04770 | median | DuckDB and ClickHouse, analytical column stores | SRC-001, SRC-014 | Verified from alias index |
| FEAT-06242 | quantile | DuckDB and ClickHouse, analytical column stores | SRC-001, SRC-014 | Verified from alias index |
| FEAT-07984 | stddev | DuckDB, MySQL, PostgreSQL | SRC-001, SRC-009, SRC-012 | Verified from alias index |
| FEAT-01822 | derived_condition_pushdown | MySQL, relational row store | SRC-009, `096_MySQL` | Verified from alias index |

Source evidence: `production_feature_architecture_map_2026-12-24_21-58-25/MASTER_OCCURRENCE_ALIAS_INDEX_2026-12-24_21-58-25.csv`.

## 4. Gate 2 to Gate 5 plan

```text
[lexer.rs KEYWORDS + parse_aggregate_parts + AggFn + fold] --> [cargo build production binary]
[BCSF zone map derived pushdown]                          --> [cargo build production binary]
                                                          --> [load 6001215 rows]
                                                          --> [40 test slots with evidence]
                                                          --> [delete binary and confirm]
                                                          --> [timestamped report]
```

1. Four grammar and tokenizer items plus one storage pushdown item give 5 features and 40 test slots.
2. Full dataset anchor: `bench_deps/tpch_sf1_full/lineitem.tbl`, 6,001,215 rows, 753,862,072 bytes, SHA-256 `4feb529dfa255799bbf0243d2f2c5028375dfb684e592eb94775345602aa2728`.
3. The protected archive `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` stays excluded from every scan and read.

NOTE: Gate 2 starts after review of these five selections.
