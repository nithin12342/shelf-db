# SQL Removal Record

Timestamp: 2026-12-05 12:23:57 +05:30
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit at writing: 549990f587d5dbec8ca17edd1bf6118495257320

This record answers one question: which query-language code was removed, and which code remains?

The answer: the Structured Query Language (SQL) parser, the SQL write path, the relational executor, the page-pruned relational scan, and the PostgreSQL wire server are removed. The Topological Query Language (TQL) hypercell executor is the only query language.

## 1. What was removed

Table 1 answers this question: which file was removed, and what did it do? Each row is one file.

| File | What it did | Category |
|---|---|---|
| `crates/sheaf-app/src/sql.rs` | Parsed SQL statements and held shared helpers | SQL grammar |
| `crates/sheaf-app/src/sql_expr.rs` | Converted SQL expressions to the query model | SQL grammar |
| `crates/sheaf-app/src/sql_guard.rs` | Tokenized SQL and checked parser depth | SQL grammar |
| `crates/sheaf-app/src/sql_write.rs` | Ran `INSERT`, `UPDATE`, and `DELETE` | SQL write |
| `crates/sheaf-app/src/ddl_morphism.rs` | Parsed SQL-style morphism declarations | SQL DDL |
| `crates/sheaf-app/src/executor.rs` | Ran relational plans | Relational engine |
| `crates/sheaf-app/src/relational_plan.rs` | Built relational plans | Relational engine |
| `crates/sheaf-app/src/aggregate.rs` | Folded relational aggregates | Relational engine |
| `crates/sheaf-app/src/eval.rs` | Evaluated the shared expression tree | Relational engine |
| `crates/sheaf-app/src/execution_limits.rs` | Bounded relational execution | Relational engine |
| `crates/sheaf-app/src/execution_output.rs` | Built relational output | Relational engine |
| `crates/sheaf-app/src/execution_rows.rs` | Scanned relational rows | Relational engine |
| `crates/sheaf-app/src/execution_validate.rs` | Validated relational plans | Relational engine |
| `crates/sheaf-app/src/execution_value.rs` | Compared and hashed values | Relational engine |
| `crates/sheaf-app/src/page_scan.rs` | Scanned pages with predicate pruning | Relational storage |
| `crates/sheaf-app/src/page_stats.rs` | Counted page skips | Relational storage |
| `crates/sheaf-app/src/page_decode.rs` | Decoded a relational page | Relational storage |
| `crates/sheaf-app/src/page_encode.rs` | Encoded a relational page | Relational storage |
| `crates/sheaf-app/src/page_format.rs` | Defined the relational page format | Relational storage |
| `crates/sheaf-app/src/storage.rs` | Held the relational catalog and tables | Relational storage |
| `crates/sheaf-app/src/persistence.rs` | Replayed the relational journal | Relational storage |
| `crates/sheaf-app/src/database.rs` | Owned the relational database | Relational storage |
| `crates/sheaf-app/src/tql.rs` | Parsed row-form TQL over stored tables | Row-form TQL |
| `crates/sheaf-app/src/pgwire.rs` | Served the PostgreSQL wire protocol | PostgreSQL wire |
| `crates/sheaf-app/src/pg_sql.rs` | Bridged wire messages to SQL | PostgreSQL wire |
| `crates/sheaf-app/src/pg_codec.rs` | Encoded PostgreSQL messages | PostgreSQL wire |
| `crates/sheaf-app/src/bin/gen_synthetic.rs` | Wrote SQL load files | SQL tooling |
| `scripts/run_sql_tql_execution.ps1` | Ran the SQL and TQL command pair | SQL tooling |
| `crates/sheaf-trilateral/src/checksum.rs` | Hashed the SQL corpus rows | SQL tooling |
| `crates/sheaf-trilateral/src/external.rs` | Read the SQL corpus results | SQL tooling |
| `crates/sheaf-app/tests/application.rs` | Tested the SQL application | SQL test |
| `crates/sheaf-app/tests/execution.rs` | Tested relational execution | SQL test |
| `crates/sheaf-app/tests/frontend.rs` | Tested the SQL frontend | SQL test |
| `crates/sheaf-app/tests/morphism_ddl.rs` | Tested SQL-style DDL | SQL test |
| `crates/sheaf-app/tests/page_pushdown.rs` | Tested page predicate pushdown | SQL test |
| `crates/sheaf-app/tests/page.rs` | Tested relational pages | SQL test |

## 2. What remains

Table 2 answers this question: which code serves the query path now? Each row is one module.

| File | Function |
|---|---|
| `crates/sheaf-app/src/topological.rs` | Executes complete TQL hypercell programs |
| `crates/sheaf-app/src/tql_eval.rs` | Resolves columns and evaluates TQL scalar expressions |
| `crates/sheaf-app/src/model.rs` | Holds `Value`, `Expr`, `BinaryOp`, and `QueryOutput` |
| `crates/sheaf-app/src/service.rs` | Accepts the `tql` language and rejects every other language |
| `crates/sheaf-app/src/server.rs` | Serves framed JavaScript Object Notation (JSON) requests |
| `crates/sheaf-app/src/main.rs` | Exposes the `tql`, `tql-file`, and `serve` commands |
| `crates/sheaf-app/src/flight/mod.rs` | Serves TQL result rows through Arrow Flight |
| `crates/sheaf-app/src/bin/tick_bench.rs` | Runs the six hypercell queries over a Comma Separated Values (CSV) file |
| `crates/sheaf-trilateral/src/main.rs` | Runs the TQL hypercell query set and records evidence |
| `crates/sheaf-trilateral/src/queries.rs` | Holds the six query names |

The shared tokenizer, the keyword helper, the parser-stack guard, and the value comparison now live in `tql_eval.rs` and in the `sheaf-query` crate. They no longer live in a SQL file.

## 3. Test evidence

The test commands and their observed results follow.

1. `cargo test --workspace` gave exit code 0. Every test target passed.
2. `cargo test -p sheaf-app` gave 22 tests passed and 0 failed, after the aggregate tests and the transport tests.
3. `cargo test -p sheaf-app --features flight --test flight` gave 1 passed and 0 failed.
4. `cargo test -p sheaf-trilateral` gave 4 passed and 0 failed.
5. `cargo clippy -p sheaf-app -p sheaf-trilateral -p sheaf-engine --all-targets -- -D warnings` gave exit code 0.
6. `cargo check --workspace --all-targets` gave exit code 0.

The test files that remain call the production path with real input.

1. `tests/topological.rs` checks the solve against `solve_fallback` over generated morphisms.
2. `tests/tick_aggregate.rs` derives each expected aggregate from the input rows.
3. `tests/service.rs` derives each expected row from the input rows and rejects the `sql` language.
4. `tests/network.rs` sends framed TQL requests over a loopback socket and rejects a wrong language.
5. `tests/flight.rs` derives the Flight rows from a TQL result and round-trips a `do_put` batch.

## 4. Production evidence

The local binary ran a TQL program through `tql-file`. The program declared one cell type, one hypercell type, one morphism, one cell, and one hypercell. The query emitted `h.time` and `p.sym_id`.

Observed output:

```json
{"ok":true,"results":[{"columns":["h.time","p.sym_id"],"rows":[[{"Int":7},{"Int":7}]],"affected":0,"error":null}]}
```

The time values and the row count come from the program. No constant produced them.

The same binary rejected the SQL command. The observed output was:

```text
{"ok":false,"results":[],"error":"unknown command or argument: sql"}
```

The `tick_bench` binary ran the `scan` query over the first 10 rows of `results/trilateral_full_2026-12-01_20-14-46/data/quotes.csv`. It returned one row with `AVG(t.price)` equal to 150 and the recorded checksum `ce58885e9204b290`. The record holds the executed TQL text and the plan line:

```text
Rust aggregate fold: typed local scan, ordered boundary match, WHERE, GROUP BY (0 keys), EMIT. The harmonic solve is not executed because the aggregate projection does not use its output.
```

## 5. Compatibility note

The four trilateral benchmark documents of 2026-12-01 keep the measured compatibility-path values. Each document now carries a scope note. The note states that the compatibility path was removed after the measurement. Read those values as historical.

## 6. Tool note

The Gortex daemon was alive during this work. The Gortex MCP tools were not mounted in the session. The configuration now names the absolute path `C:\Users\thela\AppData\Local\Programs\gortex\gortex.exe` with the `--proxy` flag, so the next session can mount the MCP surface. The graph reads for this work used `gortex call` with the daemon.
