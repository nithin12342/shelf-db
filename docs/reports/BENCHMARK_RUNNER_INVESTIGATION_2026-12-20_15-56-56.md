# Benchmark runner investigation and consolidation

Timestamp: 2026-12-20_15-56-56, local time 15:56:56 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at investigation: `9189324d0caf8cd645fa23606dfa24f8fc9a2b98`.

## 1. Result

I found two real defects and one false alarm. The PowerShell runner had a
hardcoded row-count label. It also emitted one DuckDB row twice with different
dataset descriptions. The repeated ShelfDB numbers are not a defect. ShelfDB is
the reference and is measured again for each opponent on the same full table.

I removed the hardcoded label. I split the duplicate DuckDB row into the
measured TPC-H scan and an explicit unsupported IMDb gap. I consolidated all
run scripts into one Rust binary, `matrix_runner.rs`, which reads every number
from an evidence JSON.

## 2. Findings

Table 1 answers this question: what the investigation found. Rows are findings.
Columns are the finding, the evidence, the verdict, and the action.

| Finding | Evidence | Verdict | Action |
|---|---|---|---|
| Row count `6001215` appeared in every runner line | `run_full_matrix_2026-12-20_15-40-00.ps1`, lines 50 and 77 | Real defect. The label was hardcoded. The real number came from the JSON. | Read `shelfb_runs[0].rows` from the evidence JSON. |
| DuckDB appeared twice in the consolidated report | `CONSOLIDATED_FULL_MATRIX.md` at 15:49:57 had one measured and one unsupported DuckDB row | Real defect. The measured path and the pending list both named DuckDB. | Remove DuckDB from the pending list. Keep an IMDb-only unsupported row. |
| ShelfDB numbers repeat across opponents | SQLite pair 72.6 ms. DuckDB pair 73.5 ms. Consolidated runs 76.5 ms and 112.7 ms. | Not a defect. Same reference binary, same input, process variance. | Keep separate evidence per pair. Do not deduplicate. |
| Row count `6001215` repeats in every JSON | Production `tpch_scan_bench.rs` has `EXPECTED_ROWS: usize = 6_001_215`. | Not a defect. It is the full TPC-H SF1 dataset size. | Keep. It is a dataset invariant, not a result. |
| Sum `218102223881.86` repeats for ShelfDB | Same scan, same loaded floats, three processes. | Not a defect. Deterministic input gives the same sum. | Keep. |

## 3. Hardcoded code audit

I searched the runner scripts and the new drivers for result literals. The
only numeric literals were these.

1. `EXPECTED_ROWS = 6_001_215` in `tpch_scan_bench.rs`. It is the published
   TPC-H SF1 lineitem row count. It is a dataset invariant that the binary
   checks. It is not a measured time or sum.
2. `SLICE_START = 900`, `SLICE_STOP = 4500`, `POINT_TIME = 2535`, and
   `GROUP_STOP = 3600` in `tick_bench.rs`. They are benchmark input
   parameters. They are not results.
3. The row-count label in the old PowerShell runner. I removed it.

No runner hardcodes a measured time, a measured sum, or a speed ratio.

## 4. Consolidation

One Rust binary now owns the matrix report:
`sheaf-db/crates/sheaf-trilateral/src/bin/matrix_runner.rs`.

1. It holds one spec list for all seven opponents and both DuckDB datasets.
2. It finds existing evidence JSON files and reads numbers from them.
3. It writes `CONSOLIDATED_FULL_MATRIX.md` and `CONSOLIDATED_FULL_MATRIX.json`
   under a new timestamped folder.
4. It reports `unsupported` with a named cause when no evidence exists.
5. It does not invent a number and does not hardcode a result.

The older PowerShell runner remains as a per-pair driver launcher. It no
longer hardcodes the row count. The Rust runners `matrix_driver`,
`postgres_driver`, `redis_driver`, `full_tpch_driver`, and `full_duckdb_driver`
remain as engine adapters. The single consolidated runner selects and reports
their evidence.

## 5. Current consolidated numbers

Table 2 answers this question: which full-data numbers the consolidated
report holds. Rows are measured pairs. Columns are the opponent, the strength,
the opponent time, the ShelfDB time, and the row count.

| Opponent | Strength | Opponent best time (milliseconds) | ShelfDB best time (milliseconds) | Rows (count) |
|---|---|---:|---:|---:|
| SQLite | Embedded single-file scan | 1994.957 | 72.6 | 6,001,215 |
| DuckDB | Columnar analytical scan | 128 | 73.5 | 6,001,215 |

Five opponents have no full-data number. They are PostgreSQL, Redis, ScyllaDB,
Neo4j, and Kdb+. DuckDB still needs its IMDb join pair.

## 6. Warnings and cautions

- **CAUTION:** ShelfDB is measured once per pair. Reuse of those numbers is
  expected. Do not treat a repeated reference number as copied data. Compare
  the timestamps and the evidence file names.
- **CAUTION:** ShelfDB time is a slab loop. SQL time is a query scan. Do not
  report the ratio as a like-for-like engine result.
- **NOTE:** The consolidated runner reads evidence. It does not rerun a pair
  unless a separate driver is called. This makes the report idempotent.
