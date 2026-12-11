# Trilateral Benchmark Execution Plan

Timestamp: 2026-12-01_19-44-19, local time 19:44:19 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `4fc4330afbce3b5865c762725c14c2737d126587`.

## 1. Objective and Blocker

This plan prepares the trilateral benchmark execution after the user gives permission to run. The Topological Query Language (TQL) validator rejects `Tick` because no program defines that hypercell type. According to the handoff context, `validator.rs` line 162 builds `seen_types` from `DEFINE` statements in one program. A Data Definition Language (DDL) program must define `Symbol` and `Tick` before each `MATCH` query.

## 2. Execution Nodes

### Node A: Define the time-series schema

1. Write one TQL file with `DEFINE CELL TYPE Symbol (dim: 0, discrete: {...}, continuous: Float32[4]);`.
2. Write one TQL file with `DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, price: f64, size: u64 }, continuous: Float32[4]);`.
3. Write one `DEFINE MORPHISM` from `Symbol` to `Tick` with a 4 by 4 identity matrix.
4. Make sure that each query file carries the full DDL prefix because `seen_types` is local to `validate_program`.
5. Add a test in `crates/sheaf-query` that validates a program with DDL and `MATCH HYPERCELL t: Tick OVER (s: Symbol)`.
6. Gate: `tql-file` returns `ok: true` and no validation error.

### Node B: Load tick data

1. Make sure that `INSERT HYPERCELL` stores rows persistently via `Stmt::InsertHyper`.
2. Make sure that the TQL engine reads Structured Query Language (SQL) rows as in `data/shelf_synthetic`.
3. If Data Manipulation Language (DML) persists, generate 100,000 `INSERT HYPERCELL Tick OVER Symbol` statements from `tools_work/tsbs/generated/` or the Kdb+ generator.
4. If DML does not persist, build one program per query with DDL, all inserts, and the query. Record the build time.
5. Reuse `data/shelf_kdb_tick` if it holds the 100,000 tick rows from the earlier run.
6. Gate: `SELECT COUNT(*)` or equivalent reports 100,000 tick cells.

### Node C: Run the four Kdb+ queries on both ShelfDB builds

1. Use `TQL_AND_NATIVE_2026-11-22_15-04-04.txt` lines 32 to 68 for the exact query text.
2. Run the `window`, `slice`, `point`, and `scan` query shapes.
3. Run each query on `shelfb_pure_rust.exe` and `shelfb_multistack.exe` in `results/trilateral_2026-11-29_17-12-16/bin/`.
4. Record elapsed microseconds, row count, checksum, and backend source.
5. Gate: row checksums match the external Kdb+ result from `results/trilateral_four_db_2026-12-01_19-07-46/KDB/output.txt`.

### Node D: Run the Time Series Benchmark Suite (TSBS) queries on both ShelfDB builds

1. Run `single-groupby-1-1-1` and `lastpoint` from `tools_work/tsbs/generated/`.
2. Use the `Tick` type from Node A. Do not substitute the harmonic shape.
3. Run on TimescaleDB and QuestDB data shapes.
4. Gate: row checksums match the external result from `results/trilateral_four_db_2026-12-01_19-07-46/`.

### Node E: Assemble the output tables

1. Produce the database-per-row comparison table for each query.
2. Include `rust-shelf-db` and `compatibility layer shelf-db` with multi-language stack alongside the reference databases (`Kdb+`, `TimescaleDB`, `QuestDB`, `MongoDB`).
3. Produce the query-per-row matrix with columns `Query`, `Kdb+`, `TimescaleDB`, `QuestDB`, `MongoDB`, `Rust ShelfDB`, and `Compatibility ShelfDB`.
4. Record `unsupported` with a named cause where no result exists.
5. Record `fallback observed` with a named cause if any fallback occurs, and stop that pair per `AGENTS.md` Section 3b-i.

### Node F: Write benchmark documentation

1. Write `KDDL_TQL_DEFINITION_<timestamp>.md` with the exact DDL and DML text.
2. Write `TRILATERAL_QUERY_MATRIX_<timestamp>.md` with the query set and the comparison tables.
3. Write `TRILATERAL_RESULT_<timestamp>.json` with every metric.
4. Write `TRILATERAL_SUMMARY_<timestamp>.md` with start and stop times with Coordinated Universal Time (UTC) offsets for each run.
5. Update `SKELETON.md` if Node A changes the query validator responsibility.

### Node G: Pass verification gates

1. Run `cargo test --workspace` and make sure that all tests pass.
2. Run `cargo clippy --workspace --all-targets -- -D warnings` and make sure that zero warnings appear.
3. Run `zig build test` in `native/storage-zig` and make sure that all tests pass.
4. Make sure that each row in the output tables holds a measured result or a named cause.
5. Make sure that no fallback is reported as a win.
6. Keep `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` excluded from all scans.

## 3. Time Constraint and Container Limits

The deterministic floor is 1.334 hours from `docs/reports/DETERMINISTIC_TIMING_ANALYSIS_2026-11-29_19-51-30.md`. Under a one-hour limit, the agent will complete Node A and Node B first, then run Node C and Node D. The agent will not start Transaction Processing Council Benchmark H Scale Factor 1 (TPC-H SF1) or Yahoo! Cloud Serving Benchmark (YCSB) inside the one-hour window. Each database container will run one pair at a time with 1 central processing unit (CPU) and 2 gigabytes of memory.

## 4. Required Output Table Format (ASD-STE100)

### Table 1: Database-per-row comparison format (per query)

Each row is one database engine. Each column gives the query performance, status, and backend path. Reference systems appear first.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | <measured> | <count> | Native | Pass | Baseline |
| TimescaleDB (reference) | Reference system | <measured> | <count> | Native | Pass | Baseline |
| QuestDB (reference) | Reference system | <measured> | <count> | Native | Pass | Baseline |
| MongoDB (reference) | Reference system | <measured> | <count> | Native | Pass | Baseline |
| rust-shelf-db | Pure Rust build | <measured> | <count> | Rust | <Pass or Fail> | <cause or note> |
| compatibility layer shelf-db | Multi-language stack | <measured> | <count> | <C++23, Zig, C11, Rust> | <Pass or Fail> | <cause or note> |

### Table 2: Query-per-row trilateral matrix (Node E)

Each row is one query. Each column gives the measured query time in milliseconds for one database engine.

| Query | Kdb+ time (ms) | TimescaleDB time (ms) | QuestDB time (ms) | MongoDB time (ms) | Rust ShelfDB time (ms) | Compatibility ShelfDB time (ms) | Status |
|---|---|---|---|---|---|---|---|
| window | <measured> | <measured or unsupported> | <measured or unsupported> | <measured or unsupported> | <measured> | <measured> | <Pass or Fail> |
| slice | <measured> | <measured or unsupported> | <measured or unsupported> | <measured or unsupported> | <measured> | <measured> | <Pass or Fail> |
| point | <measured> | <measured or unsupported> | <measured or unsupported> | <measured or unsupported> | <measured> | <measured> | <Pass or Fail> |
| scan | <measured> | <measured or unsupported> | <measured or unsupported> | <measured or unsupported> | <measured> | <measured> | <Pass or Fail> |
| single-groupby-1-1-1 | <measured or unsupported> | <measured> | <measured> | <measured or unsupported> | <measured> | <measured> | <Pass or Fail> |
| lastpoint | <measured or unsupported> | <measured> | <measured> | <measured or unsupported> | <measured> | <measured> | <Pass or Fail> |

## 5. Cautions and Notes

- CAUTION: Do not use Python for orchestration. Use Rust or the native binaries only.
- CAUTION: Do not mark a case complete when it returns `unknown hypercell type`.
- NOTE: `MATCH ROWS` is the degenerate path. The target is the hypercell path with a defined `Tick` type.
- NOTE: Do not push until all granular commits pass their gates.
