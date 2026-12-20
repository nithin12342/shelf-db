# DuckDB and SQLite versus ShelfDB Tick pair evidence

Timestamp: 2026-12-20_14-11-00, local time 14:11:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `4223162cfa18c2be2f9dc5669ce5802171a3219b`.
Observed start: 2026-12-20T14:08:47+05:30.
Observed end: 2026-12-20T14:08:51+05:30.

## 1. Result

DuckDB, SQLite, and ShelfDB returned the same row count on all six Tick cases.
ShelfDB used the native C++23 kernel on all six cases. No fallback occurred.
SQLite was fastest, DuckDB was next, and ShelfDB was slowest. The timing scopes
differ, so the ratios are descriptive only.

## 2. Hardware and tool versions

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 gigabytes of
random access memory. One process ran at a time. No container ran for this pair.
DuckDB command line tool version 2.0.1 was cached locally before the run. SQLite
command line tool version 3.55.0 was used. Three measured passes ran per SQL
query. ShelfDB ran one measured pass through the production Tick runner.

## 3. Data set and dialect correction

The driver generated 5,000 deterministic `i,price,size` rows. The first DuckDB
run used `/` for the bucket. DuckDB computes floating division for `/`, while
SQLite computes integer division for two integers. That run returned 5,000
groups instead of 84. The driver now keeps one SQL text for SQLite and one SQL
text for DuckDB. The DuckDB grouped cases use `//` integer division. No other
case changed. Two earlier result folders record that correction.

## 4. Query text

Table 1 answers this question: which SQL text each engine used. Rows are cases.
Columns are the case, the SQLite text, the DuckDB text, and the TQL source. The
TQL source is `queries()` in `tick_bench.rs`.

| Case | SQLite text | DuckDB text | TQL source |
|---|---|---|---|
| window | `SELECT i/60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i/60 ORDER BY bucket;` | `SELECT i // 60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i // 60 ORDER BY bucket;` | `queries()` window |
| slice | `SELECT AVG(price), SUM(size) FROM Tick WHERE i >= 900 AND i < 4500;` | same text | `queries()` slice |
| point | `SELECT price, size FROM Tick WHERE i = 2535;` | same text | `queries()` point |
| scan | `SELECT AVG(price) FROM Tick;` | same text | `queries()` scan |
| single-groupby-1-1-1 | `SELECT i/60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i/60 ORDER BY bucket;` | `SELECT i // 60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i // 60 ORDER BY bucket;` | `queries()` single-groupby-1-1-1 |
| lastpoint | `SELECT i, price, size FROM Tick ORDER BY i DESC LIMIT 1;` | same text | `queries()` lastpoint |

## 5. Measured times

Table 2 answers this question: what each engine measured. Rows are cases.
Columns are the case, the ShelfDB time in microseconds, the SQLite median in
microseconds, the DuckDB median in microseconds, the shared row count, and the
backend source. DuckDB timer resolution was one millisecond.

| Case | ShelfDB time (microseconds) | SQLite median (microseconds) | DuckDB median (microseconds) | Shared rows (count) | Backend source |
|---|---:|---:|---:|---:|---|
| window | 197334 | 2063 | 8000 | 84 | cpp23 native |
| slice | 197236 | 885 | 8000 | 1 | cpp23 native |
| point | 170309 | 551 | 2000 | 1 | cpp23 native |
| scan | 177275 | 651 | 7000 | 1 | cpp23 native |
| single-groupby-1-1-1 | 204710 | 1644 | 8000 | 60 | cpp23 native |
| lastpoint | 193472 | 1834 | 8000 | 1 | cpp23 native |

## 6. Gates

1. One process ran at a time. PASS.
2. Row counts matched on all six cases. PASS.
3. The backend source was `cpp23` on all six cases. PASS.
4. No fallback occurred. PASS.
5. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
6. No secret entered Git. PASS.

## 7. Evidence files

- `sheaf-db/results/matrix_duckdb_final_2026-12-20_14-11-00/SQLITE_SHELFB_PAIR_2026-12-20_14-08-51.json`
- `sheaf-db/results/matrix_duckdb_2026-12-20_14-08-00/` first DuckDB attempt
- `sheaf-db/results/matrix_duckdb_fix_2026-12-20_14-09-00/` stale-binary attempt
- `sheaf-db/results/matrix_duckdb_fix2_2026-12-20_14-10-00/` corrected SQL, header counted

## 8. Warnings and cautions

- **CAUTION:** ShelfDB time includes parsing, loading 5,000 hypercells, and
  solving. The SQL times measure the query only. Do not report a like-for-like
  speed ratio.
- **NOTE:** `SECTION_ENERGY` has no SQL equivalent. This pair compares row count
  only.
