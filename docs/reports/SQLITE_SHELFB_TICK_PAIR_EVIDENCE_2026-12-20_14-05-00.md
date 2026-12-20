# SQLite versus ShelfDB Tick pair evidence

Timestamp: 2026-12-20_14-05-00, local time 14:05:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `2185203e5807044df9294747c4272dcb11bd32ae`.
Observed start: 2026-12-20T14:03:37+05:30.
Observed end: 2026-12-20T14:03:39+05:30.

## 1. Result

ShelfDB ran the native C++23 kernel for all six cases. No fallback occurred.
Row counts matched SQLite on all six cases. SQLite was faster in every case.
The measured ShelfDB time is 96 to 310 times the measured SQLite time.

## 2. Hardware and resource basis

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 gigabytes of
random access memory. One process ran at a time. No container ran for this pair.
The driver used one thread. Each SQLite query ran three measured passes after a
preloaded table. ShelfDB ran one measured pass per case through the production
Tick runner.

## 3. Data set

The driver generated a deterministic `i,price,size` comma-separated value file
with 5,000 rows. The file is at
`sheaf-db/results/matrix_sqlite_2026-12-20_14-05-00/data/tick.csv`. No external data was used. The first
attempt with 2,000 rows gave a zero-row point case because tick 2535 was absent.
That fixture was replaced. The second run used 5,000 rows.

## 4. Query text

Table 1 answers this question: which SQL text and which TQL source each case
used. Rows are cases. Columns are the case name, the exact SQLite text, and the
TQL source. The TQL text is in `tick_bench.rs` in `queries()`. The bucket is
`i / 60`. The time is `i`.

| Case | Exact SQLite text | TQL source |
|---|---|---|
| window | `SELECT i/60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i/60 ORDER BY bucket;` | `queries()` window |
| slice | `SELECT AVG(price), SUM(size) FROM Tick WHERE i >= 900 AND i < 4500;` | `queries()` slice |
| point | `SELECT price, size FROM Tick WHERE i = 2535;` | `queries()` point |
| scan | `SELECT AVG(price) FROM Tick;` | `queries()` scan |
| single-groupby-1-1-1 | `SELECT i/60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i/60 ORDER BY bucket;` | `queries()` single-groupby-1-1-1 |
| lastpoint | `SELECT i, price, size FROM Tick ORDER BY i DESC LIMIT 1;` | `queries()` lastpoint |

## 5. Measured times

Table 2 answers this question: what each engine measured. Rows are cases.
Columns are the case, the ShelfDB time in microseconds, the SQLite median time
in microseconds, the ShelfDB output row count, the SQLite output line count, and
the backend source. The ratio column is ShelfDB time divided by SQLite median
time. It is a measured ratio, not an optimizer estimate.

| Case | ShelfDB time (microseconds) | SQLite median time (microseconds) | ShelfDB rows (count) | SQLite lines (count) | Ratio (times) | Backend source |
|---|---:|---:|---:|---:|---:|---|
| window | 214293 | 2222 | 84 | 84 | 96.4 | cpp23 native |
| slice | 217680 | 838 | 1 | 1 | 259.8 | cpp23 native |
| point | 168101 | 679 | 1 | 1 | 247.6 | cpp23 native |
| scan | 176969 | 731 | 1 | 1 | 242.1 | cpp23 native |
| single-groupby-1-1-1 | 201133 | 1604 | 60 | 60 | 125.4 | cpp23 native |
| lastpoint | 197238 | 1889 | 1 | 1 | 104.4 | cpp23 native |

## 6. Timing scope

ShelfDB time comes from `execute_bulk` in `tick_bench`. It includes parsing the
whole TQL program, loading 5,000 hypercells, and solving the harmonic section.
SQLite time comes from the `.timer on` command. It measures the query only.
The table compares whole-program cost with query cost. Do not read it as a
like-for-like engine benchmark. A fairer pair must use the same scope on both
sides. Record that limitation with the result.

## 7. Gates

1. One database process ran at a time. PASS.
2. Row counts matched on all six cases. PASS.
3. The backend source was `cpp23` on all six cases. PASS.
4. No fallback occurred. PASS.
5. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
6. No secret entered Git. PASS.

## 8. Evidence files

- `sheaf-db/results/matrix_sqlite_2026-12-20_14-05-00/SQLITE_SHELFB_PAIR_2026-12-20_14-03-40.json`
- `sheaf-db/results/matrix_sqlite_2026-12-20_14-05-00/data/tick.csv`
- `sheaf-db/results/matrix_sqlite_2026-12-20_14-05-00/tick_*.json`

## 9. Warnings and cautions

- **CAUTION:** The timing scope differs between the two engines. Do not report
  the ratio as a like-for-like speed comparison.
- **NOTE:** `SECTION_ENERGY` is a topological certificate. SQLite has no
  equivalent. This pair compares row shape and count only.
- **NOTE:** The driver source is `matrix_driver.rs` in the `sheaf-trilateral`
  crate. It is a new file. It does not change the existing trilateral runner.
