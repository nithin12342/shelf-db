# Full TPC-H SF1 scan pair evidence

Timestamp: 2026-12-20_15-38-00, local time 15:38:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `8428ca01725df47f6dab1bd69cea7bd0c6c61292`.
Observed start: 2026-12-20T15:37:20+05:30.
Observed end: 2026-12-20T15:38:48+05:30.

## 1. Result

This pair used the complete TPC-H scale factor 1 `lineitem.tbl` with 6,001,215
rows. It is not a subset. Both engines returned the same row count. ShelfDB was
faster on the timed scan. The loaded values differ in the last digits because
ShelfDB stores price and discount as 32-bit floats. SQLite casts the text fields
to 64-bit floats. This is a storage-precision difference, not a row mismatch.

## 2. Data set

The TPC-H population generator 2.17.3 built the tables from
`tpch-kit-master.zip` with `dbgen -s 1 -f`. The full files are in
`bench_deps/tpch_sf1_full/`. Table 1 answers this question: which full tables
were generated. Rows are tables. Columns are the table, the size, and the status.

| Table | Size (megabytes) | Status |
|---|---:|---|
| `customer.tbl` | 24 | Generated |
| `lineitem.tbl` | 719 | Generated, full scan input |
| `nation.tbl` | 0.002 | Generated |
| `orders.tbl` | 163 | Generated |
| `part.tbl` | 23 | Generated |
| `partsupp.tbl` | 113 | Generated |
| `region.tbl` | 0.0004 | Generated |
| `supplier.tbl` | 1.4 | Generated |

## 3. Hardware and resources

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 gigabytes of
random access memory. The approved limit is 2 CPUs and 4 GB per container. No
container ran for this pair. One engine path ran at a time. SQLite used version
3.55.0. The ShelfDB binary was the production `tpch_scan_bench`.

## 4. Query text

Table 2 answers this question: which query each engine ran. Rows are engines.
Columns are the engine, the exact query or code path, and the scope.

| Engine | Query or code path | Timed scope |
|---|---|---|
| SQLite | `SELECT SUM(CAST(f6 AS REAL) * (1.0 - CAST(f7 AS REAL))) FROM lineitem;` | Query only, three passes |
| ShelfDB | `tpch_scan_bench` full-slab sum of `price * (1 - discount)` | One scan per process, three processes |

The ShelfDB binary reads and loads 6,001,215 rows before the timed region. The
load is reported separately and is not timed. The SQLite load also happened
before the timed queries.

## 5. Measured times

Table 3 answers this question: what each engine measured. Rows are engines.
Columns are the engine, the times, the row count, the returned sum, and the
status.

| Engine | Times (milliseconds) | Rows (count) | Returned sum | Status |
|---|---:|---:|---:|---|
| SQLite | 2300.1, 2001.4, 1995.0 | 6,001,215 | 218102223885.00009 | Measured |
| ShelfDB | 72.6, 74.5, 77.0 | 6,001,215 | 218102223881.86 | Measured, native path |

ShelfDB load times were 15.6, 14.8, and 14.6 seconds. These are not part of the
timed scan. The best ShelfDB scan was 72.6 milliseconds. The best SQLite query
was 1995.0 milliseconds. The ratio is 27.5 times. It is a measured ratio with
different code scopes. Do not report it as a like-for-like engine ratio.

## 6. Gates

1. The full data set was used. PASS.
2. One engine path ran at a time. PASS.
3. Row counts matched at 6,001,215. PASS.
4. The sum matched within 32-bit float precision. PASS with note.
5. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
6. No container ran. The 2 CPU and 4 GB limit was not exceeded. PASS.
7. No secret entered Git. PASS.

## 7. Evidence files

- `sheaf-db/results/full_tpch_scan_2026-12-20_15-38-00/FULL_TPCH_SCAN_PAIR_2026-12-20_15-38-49.json`
- `sheaf-db/results/full_tpch_scan_2026-12-20_15-38-00/tpch_sf1.sqlite`
- `bench_deps/tpch_sf1_full/lineitem.tbl`

## 8. Warnings and cautions

- **CAUTION:** The sums differ by about 3.14. This comes from 32-bit float
  storage in ShelfDB. Do not claim an exact checksum match.
- **CAUTION:** ShelfDB time measures a slab loop. SQLite time measures a SQL
  scan. Do not claim that the 27.5x ratio is a like-for-like engine result.
- **NOTE:** The earlier synthetic 5,000-row pairs remain calibration only. They
  are not part of this full-data result.
