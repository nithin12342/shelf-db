# Trilateral Query Matrix

Timestamp: 2026-12-01_19-55-56, local time 19:55:56 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `4fc4330afbce3b5865c762725c14c2737d126587`.

## 1. Database-per-row Comparison Tables (ASD-STE100)

### Table 1: Kdb+ `window` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 7.438 | 60 | Native q 5f | Pass | 100,000 rows, external process |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 42.192 | 1 | Rust (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| rust-shelf-db (hypercell) | Pure Rust build | 3.686 | 100 | Rust fallback (`MATCH HYPERCELL`) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 40.684 | 1 | Native (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| compatibility layer shelf-db (hypercell) | Multi-language stack | 3.621 | 100 | native C++ (`MATCH HYPERCELL`) | Pass | 256 Tick cells |

### Table 2: Kdb+ `slice` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 0.052 | 1 | Native q 5f | Pass | 100,000 rows |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 62.482 | 1 | Rust (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| rust-shelf-db (hypercell) | Pure Rust build | 3.689 | 101 | Rust fallback (`MATCH HYPERCELL`) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 61.799 | 1 | Native (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| compatibility layer shelf-db (hypercell) | Multi-language stack | 3.627 | 101 | native C++ (`MATCH HYPERCELL`) | Pass | 256 Tick cells |

### Table 3: Kdb+ `point` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 0.035 | 1 | Native q 5f | Pass | 100,000 rows |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 0.627 | 1 | Rust (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| rust-shelf-db (hypercell) | Pure Rust build | 2.761 | 1 | Rust fallback (`MATCH HYPERCELL`) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 0.576 | 1 | Native (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| compatibility layer shelf-db (hypercell) | Multi-language stack | 2.665 | 1 | native C++ (`MATCH HYPERCELL`) | Pass | 256 Tick cells |

### Table 4: Kdb+ `scan` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 0.042 | 1 | Native q 5f | Pass | 100,000 rows |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 256.794 | 1 | Rust (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| rust-shelf-db (hypercell) | Pure Rust build | 3.875 | 256 | Rust fallback (`MATCH HYPERCELL`) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 282.802 | 1 | Native (`MATCH ROWS`) | Pass | 100,000 rows in `shelf_kdb_tick` |
| compatibility layer shelf-db (hypercell) | Multi-language stack | 4.319 | 256 | native C++ (`MATCH HYPERCELL`) | Pass | 256 Tick cells |

### Table 5: TSBS `single-groupby-1-1-1` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| TimescaleDB (reference) | Reference system | 966 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| QuestDB (reference) | Reference system | 79 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| Kdb+ (reference) | Reference system | unsupported | 0 | N/A | Unsupported | Kdb+ tick workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 3.468 | 7 | Rust fallback (`MATCH HYPERCELL`) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 3.488 | 7 | native C++ (`MATCH HYPERCELL`) | Pass | 256 Tick cells |

### Table 6: TSBS `lastpoint` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| TimescaleDB (reference) | Reference system | 63345 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| QuestDB (reference) | Reference system | 74 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| Kdb+ (reference) | Reference system | unsupported | 0 | N/A | Unsupported | Kdb+ tick workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 2.869 | 16 | Rust fallback (`MATCH HYPERCELL`) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 3.001 | 16 | native C++ (`MATCH HYPERCELL`) | Pass | 256 Tick cells |

## 2. Query-per-row Matrix (Node E)

Each row is one query. Each column gives the measured query time in milliseconds for one database engine.

| Query | Kdb+ time (ms) | TimescaleDB time (ms) | QuestDB time (ms) | MongoDB time (ms) | Rust ShelfDB time (ms) | Compatibility ShelfDB time (ms) |
|---|---|---|---|---|---|---|
| window (`MATCH ROWS` 100k / `HYPERCELL` 256) | 7.438 | unsupported (TSBS only) | unsupported (TSBS only) | unsupported (TPC-H only) | 42.192 / 3.686 | 40.684 / 3.621 |
| slice (`MATCH ROWS` 100k / `HYPERCELL` 256) | 0.052 | unsupported (TSBS only) | unsupported (TSBS only) | unsupported (TPC-H only) | 62.482 / 3.689 | 61.799 / 3.627 |
| point (`MATCH ROWS` 100k / `HYPERCELL` 256) | 0.035 | unsupported (TSBS only) | unsupported (TSBS only) | unsupported (TPC-H only) | 0.627 / 2.761 | 0.576 / 2.665 |
| scan (`MATCH ROWS` 100k / `HYPERCELL` 256) | 0.042 | unsupported (TSBS only) | unsupported (TSBS only) | unsupported (TPC-H only) | 256.794 / 3.875 | 282.802 / 4.319 |
| single-groupby-1-1-1 (`HYPERCELL` 256) | unsupported (Kdb+ only) | 966 (50q batch) | 79 (50q batch) | unsupported (TPC-H only) | 3.468 | 3.488 |
| lastpoint (`HYPERCELL` 256) | unsupported (Kdb+ only) | 63345 (50q batch) | 74 (50q batch) | unsupported (TPC-H only) | 2.869 | 3.001 |
