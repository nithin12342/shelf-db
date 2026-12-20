# Full TPC-H SF1 scan pair evidence: DuckDB

Timestamp: 2026-12-20_15-49-14, local time 15:49:14 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `320ab12bb66a7b3bed42cd7c45e7b769cc2e53d4`.
Observed start: 2026-12-20T15:48:10+05:30.
Observed end: 2026-12-20T15:49:14+05:30.

## 1. Result

This pair used the complete TPC-H scale factor 1 `lineitem.tbl` with 6,001,215
rows. DuckDB and ShelfDB returned the same row count. ShelfDB was faster on the
timed scan. The sums differ in the last digits because ShelfDB stores 32-bit
floats and DuckDB casts the fields to 64-bit doubles.

## 2. Why the earlier matrix said Ready

The earlier matrix used `Ready` to mean that the engine can be started and its
gate is satisfied. DuckDB was installed and its command line tool was cached.
The consolidated report used `Unsupported` to mean that no full-data driver
exists in this repository. These are different claims. The earlier label did
not promise a measurement. The consolidated label reports the absence of a
runnable pair at that time. This driver removes the second claim for DuckDB.

## 3. Data set and resources

The generator built the full SF1 tables from the local kit with `dbgen -s 1 -f`.
The scan used the full 719 MB `lineitem.tbl`. The host is an AMD Ryzen 3 7320U
with 8 logical cores and 5.7 GB of memory. The approved limit is 2 CPUs and 4 GB
per container. No container ran for this pair. One engine path ran at a time.
DuckDB command line tool version 2.0.1 was used.

## 4. Query text

Table 1 answers this question: which query each engine ran. Rows are engines.
Columns are the engine, the exact text or code path, and the timed scope.

| Engine | Query or code path | Timed scope |
|---|---|---|
| DuckDB | `SELECT SUM(CAST(f6 AS DOUBLE) * (1.0 - CAST(f7 AS DOUBLE))), COUNT(*) FROM lineitem;` | Query only, three passes |
| ShelfDB | `tpch_scan_bench` full-slab sum of `price * (1 - discount)` | One scan per process, three processes |

## 5. Measured times

Table 2 answers this question: what each engine measured. Rows are engines.
Columns are the engine, the times, the row count, the returned sum, and the
status.

| Engine | Time (milliseconds) | Rows (count) | Returned sum | Status |
|---|---:|---:|---:|---|
| DuckDB | 139.0, 170.0, 128.0 | 6,001,215 | 218102223884.99896 | Measured |
| ShelfDB | 73.5, 74.6, 73.9 | 6,001,215 | 218102223881.86 | Measured, native path |

ShelfDB load times were reported by the binary before the timed region. The
best DuckDB query was 128.0 milliseconds. The best ShelfDB scan was 73.5
milliseconds. ShelfDB was 1.74 times faster on this scan shape.

## 6. Gates

1. The full data set was used. PASS.
2. One engine path ran at a time. PASS.
3. Row counts matched at 6,001,215. PASS.
4. The sum matched within 64-bit and 32-bit float rounding. PASS with note.
5. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
6. No secret entered Git. PASS.

## 7. Evidence files

- `sheaf-db/results/full_tpch_duckdb_2026-12-20_15-47-00/FULL_TPCH_DUCKDB_PAIR_2026-12-20_15-49-14.json`

## 8. Warnings and cautions

- **CAUTION:** ShelfDB time measures a slab loop over loaded stalks. DuckDB time
  measures a SQL scan. Do not report the 1.74 times ratio as a like-for-like
  engine result.
- **CAUTION:** The sums differ by about 3.14. Do not claim an exact checksum
  match.
- **NOTE:** The earlier synthetic DuckDB pair remains calibration only.
