# Full TPC-H SF1 scan pair evidence: PostgreSQL

Timestamp: 2026-12-20_16-08-14, local time 16:08:14 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `e7faca5e74637d6f0ff35feed1504c133d27b9d1`.
Observed start: 2026-12-20T16:03:56+05:30.
Observed end: 2026-12-20T16:07:53+05:30.

## 1. Result

This pair used the complete TPC-H scale factor 1 `lineitem.tbl` with 6,001,215
rows. PostgreSQL 16 and ShelfDB returned the same row count. ShelfDB was faster
on the timed scan. The first PostgreSQL pass was cold and took 8784.905 ms. The
next two passes took 4685.421 ms and 4626.062 ms.

## 2. Resources

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 GB of memory. One
PostgreSQL container ran at a time. It held 2 CPUs and 4 GB of memory. The
runtime was youki 0.8.0 through Podman inside a systemd scope. Youki is written
in Rust. The ShelfDB path used the production `tpch_scan_bench` binary.

## 3. Query text

Table 1 answers this question: which query each engine ran. Rows are engines.
Columns are the engine, the exact text or code path, and the timed scope.

| Engine | Query or code path | Timed scope |
|---|---|---|
| PostgreSQL | `SELECT SUM(CAST(f6 AS DOUBLE PRECISION) * (1 - CAST(f7 AS DOUBLE PRECISION))), COUNT(*) FROM lineitem;` | Query only, `\timing`, three passes |
| ShelfDB | `tpch_scan_bench` full-slab sum of `price * (1 - discount)` | One scan per process, three processes |

## 4. Measured times

Table 2 answers this question: what each engine measured. Rows are engines.
Columns are the engine, the times, the row count, the returned sum, and the
status.

| Engine | Time (milliseconds) | Rows (count) | Returned sum | Status |
|---|---:|---:|---:|---|
| PostgreSQL | 8784.905, 4685.421, 4626.062 | 6,001,215 | 218102223884.9997 | Measured |
| ShelfDB | 144.7, 109.9, 107.3 | 6,001,215 | 218102223881.86 | Measured, native path |

The best PostgreSQL query was 4626.062 milliseconds. The best ShelfDB scan was
107.3 milliseconds. The ratio is 43.1 times. The scopes differ, so do not
report it as a like-for-like engine result.

## 5. Gates

1. The full data set was used. PASS.
2. One container ran at a time. PASS.
3. Container limits were 2 CPUs and 4 GB. PASS.
4. Row counts matched at 6,001,215. PASS.
5. The runtime was the Rust youki runtime. PASS.
6. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
7. The container was removed after the pair. PASS.
8. The sum matched within 64-bit and 32-bit float rounding. PASS with note.

## 6. Evidence files

- `sheaf-db/results/full_tpch_postgres_2026-12-20_15-59-00/FULL_TPCH_POSTGRES_PAIR_2026-12-20_16-07-54.json`
- `sheaf-db/results/consolidated_2026-12-20_16-08-13/CONSOLIDATED_FULL_MATRIX.md`

## 7. Warnings and cautions

- **CAUTION:** PostgreSQL `\timing` measures the query. ShelfDB time measures a
  slab loop over loaded stalks. Do not report the 43.1 times ratio as a
  like-for-like engine result.
- **CAUTION:** The sums differ by about 3.14. ShelfDB stores 32-bit floats.
- **NOTE:** PostgreSQL still needs the IMDb and LDBC join pairs. The
  consolidated runner records those as a separate unsupported gap.
