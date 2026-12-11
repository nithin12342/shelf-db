# Trilateral Query Matrix (TQL on Rust ShelfDB, SQL on Compatibility ShelfDB)

Timestamp: 2026-12-01_20-08-50, local time 20:08:50 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `58795fa794261490b0077ab796adb96131c8d60a`.

## 1. Database-per-row Comparison Tables (ASD-STE100)

### Table 1: Kdb+ `window` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 7.438 | 60 | Native q 5f | Pass | 100,000 rows, external process |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 3.814 | 100 | Rust fallback (TQL) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 47.165 | 1 | Native (SQL) | Pass | 100,000 rows in `shelf_kdb_tick` |

### Table 2: Kdb+ `slice` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 0.052 | 1 | Native q 5f | Pass | 100,000 rows |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 3.982 | 101 | Rust fallback (TQL) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 76.751 | 1 | Native (SQL) | Pass | 100,000 rows in `shelf_kdb_tick` |

### Table 3: Kdb+ `point` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 0.035 | 1 | Native q 5f | Pass | 100,000 rows |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 3.015 | 1 | Rust fallback (TQL) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 0.519 | 1 | Native (SQL) | Pass | 100,000 rows in `shelf_kdb_tick` |

### Table 4: Kdb+ `scan` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| Kdb+ (reference) | Reference system | 0.042 | 1 | Native q 5f | Pass | 100,000 rows |
| TimescaleDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| QuestDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TSBS workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 4.034 | 256 | Rust fallback (TQL) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 408.501 | 1 | Native (SQL) | Pass | 100,000 rows in `shelf_kdb_tick` |

### Table 5: TSBS `single-groupby-1-1-1` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| TimescaleDB (reference) | Reference system | 966 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| QuestDB (reference) | Reference system | 79 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| Kdb+ (reference) | Reference system | unsupported | 0 | N/A | Unsupported | Kdb+ tick workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 3.864 | 7 | Rust fallback (TQL) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 33.981 | 1 | Native (SQL) | Pass | 100,000 rows in `shelf_kdb_tick` |

### Table 6: TSBS `lastpoint` query comparison

Each row is one database engine. Each column gives the query time, returned rows, backend source, status, and remarks.

| Database engine | Role | Query time (ms) | Rows returned (count) | Backend source | Status | Remarks |
|---|---|---|---|---|---|---|
| TimescaleDB (reference) | Reference system | 63345 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| QuestDB (reference) | Reference system | 74 | 50-query batch | Native | Pass | 100,000 readings, pass 1 |
| Kdb+ (reference) | Reference system | unsupported | 0 | N/A | Unsupported | Kdb+ tick workload only |
| MongoDB (reference) | Reference system | unsupported | 0 | N/A | Unsupported | TPC-H workload only |
| rust-shelf-db | Pure Rust build | 3.023 | 16 | Rust fallback (TQL) | Pass | fallback observed: pure-Rust build, 256 Tick cells |
| compatibility layer shelf-db | Multi-language stack | 0.544 | 1 | Native (SQL) | Pass | 100,000 rows in `shelf_kdb_tick` |
