# Full benchmark status and balance

Timestamp: 2026-12-20_15-40-00, local time 15:40:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `883df9a6d80fb105b5c82117aa816d3a8c10c76a`.

## 1. Result

One full-data pair is finished. Six of the seven best-in-class opponents still
need full-data numbers. Four earlier pairs used synthetic fixtures and are
calibration only. ShelfDB is the reference system in every pair. It is not a
seventh opponent. Adding it again would double the same measurements.

## 2. What is finished

Table 1 answers this question: which pairs produced numbers. Rows are pairs.
Columns are the opponent, the strength, the data set, the status, and the
measured numbers.

| Opponent | Strength | Data set | Status | Measured numbers |
|---|---|---|---|---|
| SQLite | Embedded single-file scan | TPC-H SF1 full `lineitem.tbl`, 6,001,215 rows, 719 MB | Full data, measured | SQLite 2300.1, 2001.4, 1995.0 ms. ShelfDB 72.6, 74.5, 77.0 ms. ShelfDB load 14.6 to 15.6 s, not timed. |
| SQLite | Embedded lookup and scan | Synthetic Tick, 5,000 rows | Calibration only | SQLite 551 to 2152 us. ShelfDB 170309 to 204710 us. Do not use. |
| DuckDB | Columnar analytical scan | Synthetic Tick, 5,000 rows | Calibration only | DuckDB 2000 to 8000 us. ShelfDB 170309 to 204710 us. Do not use. |
| PostgreSQL | Relational join shape | Synthetic Tick, 5,000 rows | Calibration only | PostgreSQL 2535 to 5045 us. ShelfDB 180502 to 206143 us. Do not use. |
| Redis | Key set and get | Generated 100 keys, complete set | Structure proved, not full YCSB | Redis 37.5 us set and 43.7 us get. ShelfDB 4928.0 us set and 3793.7 us get. |

## 3. What is balanced

Table 2 answers this question: which full-data pairs are not done. Rows are
opponents. Columns are the opponent, its strength, its full data set, and the
named cause.

| Opponent | Strength | Full data set | Cause |
|---|---|---|---|
| DuckDB | Columnar analytical scan and join | TPC-H SF1 1.101 GB, ClickBench 91 MB, IMDb 1.900 GB | Full-data driver not built. Only the synthetic Tick driver exists. |
| PostgreSQL | Relational join with ACID and optimizer | TPC-H SF1 1.101 GB, IMDb 1.900 GB, LDBC SNB, IEEE fraud 590,540 rows | `postgres_driver` loads a synthetic 5,000-row Tick table. Full loader not built. |
| Redis | In-memory key lookup and set and get | YCSB 0.17.0, 708 MB archive, workloads A to F | Java and Maven are absent. YCSB cannot build. |
| ScyllaDB | Wide-column point lookup and range slice | IMDb denormalized 1.900 GB, IEEE fraud, YCSB | No full-data driver. |
| Neo4j | Graph traversal and two-hop path | SNAP Facebook 88,234 edges, SNAP LiveJournal 260 MB, LDBC SNB | No full-data driver. |
| Kdb+ | Vector window aggregation and exact timestamp lookup | Full synthetic tick series, IEEE fraud 590,540 rows | License token is present. Full-data driver not built. |

SQLite also still needs full IMDb and full IEEE fraud pairs. The current
SQLite result covers only the TPC-H scan.

## 4. Completion count

Table 3 answers this question: how much of the best-in-class matrix has a
full-data result. Rows are measures. Columns are the measure, the count, and
the share.

| Measure | Count | Share |
|---|---:|---:|
| Best-in-class opponents | 7 | 100 percent |
| Opponents with a full-data number | 1 | 14.3 percent |
| Opponents without a full-data number | 6 | 85.7 percent |
| Full-data pairs run | 1 | 1 of 1 planned for that case |
| Synthetic calibration pairs | 4 | excluded from the final result |

## 5. Single runner script

`scripts/benchmark/run_full_matrix_2026-12-20_15-40-00.ps1` runs one database
at a time. It uses two CPUs and 4 GB for containers. It waits 180 seconds
between pairs. It calls the compiled full-data driver for SQLite. For the other
six databases it writes `unsupported` with the named cause. It never invents a
number. It writes `CONSOLIDATED_FULL_MATRIX.csv` and
`CONSOLIDATED_FULL_MATRIX.md` under a timestamped result folder.

## 6. ShelfDB decision

ShelfDB is the reference system. It is measured once per pair with the same
input as the opponent. Do not add a separate self-comparison row. A separate
row would repeat the same number and would inflate the matrix.

## 7. Warnings and cautions

- **CAUTION:** The 27.5 times SQLite ratio compares a slab loop with a SQL
  scan. Do not report it as a like-for-like engine result.
- **CAUTION:** ShelfDB sums differ from SQLite by about 3.14 because ShelfDB
  stores 32-bit floats. Do not claim an exact checksum match.
- **NOTE:** The runner script is idempotent for report files. It creates a new
  timestamped folder on each run. It does not overwrite earlier evidence.
