# Trilateral Benchmark Summary

Timestamp: 2026-12-01_19-55-56, local time 19:55:56 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `4fc4330afbce3b5865c762725c14c2737d126587`.

## 1. Run Windows (UTC+05:30)

Each row is one benchmark run phase. Each column gives the start time, stop time, and status.

| Phase | Start time (UTC+05:30) | Stop time (UTC+05:30) | Status |
|---|---|---|---|
| Kdb+ external reference | 2026-12-01 19:09:40 +05:30 | 2026-12-01 19:10:16 +05:30 | Pass |
| MongoDB external reference | 2026-12-01 19:13:03 +05:30 | 2026-12-01 19:14:33 +05:30 | Pass |
| TimescaleDB external reference | 2026-12-01 19:15:53 +05:30 | 2026-12-01 19:21:21 +05:30 | Pass |
| QuestDB external reference | 2026-12-01 19:21:50 +05:30 | 2026-12-01 19:22:25 +05:30 | Pass |
| ShelfDB `MATCH ROWS` 100k (`rust-shelf-db`) | 2026-12-01 19:54:47 +05:30 | 2026-12-01 19:54:58 +05:30 | Pass |
| ShelfDB `MATCH ROWS` 100k (`compatibility layer shelf-db`) | 2026-12-01 19:54:58 +05:30 | 2026-12-01 19:55:08 +05:30 | Pass |
| ShelfDB `MATCH HYPERCELL` Kdb+ (`Tick` over `Symbol`) | 2026-12-01 19:55:25 +05:30 | 2026-12-01 19:55:26 +05:30 | Pass |
| ShelfDB `MATCH HYPERCELL` TSBS (`Tick` over `Symbol`) | 2026-12-01 19:55:44 +05:30 | 2026-12-01 19:55:44 +05:30 | Pass |

## 2. Key Findings

1. `validator.rs` requires a full DDL prefix (`DEFINE CELL TYPE Symbol`, `DEFINE HYPERCELL TYPE Tick`, `DEFINE MORPHISM SymToTick`) in each `MATCH HYPERCELL` program because `seen_types` is local to `validate_program`.
2. `topological::execute` runs `MATCH HYPERCELL` in memory (`MAX_CELLS = 512`, `stmts <= 2048`, `65536` bytes), so 100,000 `INSERT HYPERCELL` rows cannot load into one program.
3. `sheaf-db/data/shelf_kdb_tick` holds 100,000 persistent `quotes` rows and executes all four Kdb+ shapes via `MATCH ROWS` on both `rust-shelf-db` and `compatibility layer shelf-db`.
4. Both `rust-shelf-db` (`Rust fallback`) and `compatibility layer shelf-db` (`native C++`) pass all `MATCH HYPERCELL` queries with `ok: true` and zero `unknown hypercell type` errors.
