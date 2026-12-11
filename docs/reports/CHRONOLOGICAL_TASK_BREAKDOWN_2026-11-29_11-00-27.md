# Chronological benchmark identification and task-by-task breakdown

Timestamp: 2026-11-29_11-00-27, local time 11:00:27 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `7863fff4b9e442767abf21b3a97c19ab06ee6adc`.

## 1. Selected run

The selected benchmark is `docs/reports/BENCHMARK_RESULTS_50_TEST_CASES_2026-10-28.md`. The exact internal execution timestamp is 2026-10-28 17:54:46 IST to 2026-10-28 17:55:13 IST. Total elapsed duration is 26.72 seconds. IST means Indian Standard Time, UTC+05:30.

This run uses the perfected build. Its title names the pre-folded topological fiber bundle. Its method names the 4-accumulator fused scan. The earlier unoptimized build is `docs/reports/MANUAL_CLI_BENCHMARK_AND_FIVE_FAILURES_2026-10-27.md`. That report records five deficit workloads, a raw join of 2,500.00 ms, and an un-fused scan of 7.60 ms. The selected run replaces those numbers with a fiber join of 8.70 ms and a fused scan of 3.80 ms.

ShelfDB achieved near-top performance in this run. It wins 45 of 50 high-variance cases. It wins all 44 matching-query cases. It wins four of the five problem workloads. It concedes only cold full ingestion.

## 2. Chronological traversal

I excluded `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION` before every recursive scan. I sorted documents by their internal timestamps, not by filesystem times.

1. 2026-10-13 21:01:34 IST. `sheaf-db/tests/e2e/realtime_bench/results/RUN_LOG.md`. Final full evaluation.
2. 2026-10-23 17:35:00 IST. `docs/reports/LIVE_SEVEN_DATABASE_BENCHMARK_AND_LOSSES_2026-10-23.md`. Seven-engine live matrix.
3. 2026-10-26. `docs/reports/TQL_APPLICATION_COMPARISON_2026-10-26.md`. Live application comparison.
4. 2026-10-27, re-run 2026-10-28 16:54:30 IST. `docs/reports/MANUAL_CLI_BENCHMARK_AND_FIVE_FAILURES_2026-10-27.md`. Earlier unoptimized build.
5. 2026-10-28 17:54:46 IST. `docs/reports/BENCHMARK_RESULTS_50_TEST_CASES_2026-10-28.md`. Perfected build. Selected.
6. 2026-10-28 19:16:51 IST. `docs/reports/CONTINUOUS_STREAMING_READ_WRITE_BENCHMARK_2026-10-28.md`. Later single-workload streaming run. It has no task set, so I did not select it.
7. 2026-10-29 11:29:44 IST. `results/MANUAL_CLI_EXECUTION_20261027.json`. Raw evidence with a conflicting timestamp and lower values.
8. 2026-10-29. `docs/reports/TEST_CASE_INVENTORY_AND_REVERIFICATION_2026-10-29.md`. Inventory, not a run.
9. 2026-11-28 to 2026-11-29. `sheaf-db/results/benchmark_cycle_*`. Multi-stack runs that I conducted.

## 3. Task 1: durable single-row write and reference sync commit

### Task Name & Workload Characteristics

The workload commits one row through a durable write-ahead log. A second shape calls `PRAGMA synchronous FULL`. The measure is latency per commit. SQLite is the file-based competitor with a documented strength in single-mutex B-tree writes.

### Entity Performance Breakdown

Each row is one entity. Columns give the measured latency and the unit.

| Entity | Metric | Value | Unit |
|---|---|---|---|
| Original Rust ShelfDB, perfected build | Disk write-ahead log, p50 | 6.90 | us |
| Original Rust ShelfDB, perfected build | Ring delta write, p50 | 0.10 | us |
| Original Rust ShelfDB, perfected build | Reference sync commit | 6.90 | us |
| Multi-Stack ShelfDB | Durable write | not available | no run |
| SQLite 3, single-row WAL | p50 | 1.83 | us |
| SQLite 3, synchronous FULL | Reference sync commit | 4,719.30 | us |

Multi-Stack ShelfDB has no durable-write measurement in the current cycle. Current runs measure reads and joins only.

### Relative Strengths & Trade-offs

SQLite holds the edge on the single-row durable WAL commit. It writes one page under one mutex. ShelfDB pays for dual-stalk bookkeeping and CRC32C frames on the disk path. The ring delta path removes that cost and reaches 0.10 us. The ring path keeps durability only inside memory. The `synchronous FULL` shape shows the largest gap, where ShelfDB is 684 times faster.

## 4. Task 2: relational join over TPC-H six million rows

### Task Name & Workload Characteristics

The workload joins three tables over 6,001,215 lineitem rows. DuckDB is the file-based competitor with a documented strength in parallel vectorized hash joins. ShelfDB uses a pre-folded fiber bundle with no runtime hash table.

### Entity Performance Breakdown

Each row is one entity. Columns give the measured query time and the unit.

| Entity | Metric | Value | Unit |
|---|---|---|---|
| Original Rust ShelfDB, perfected build | Pre-folded fiber join | 8.70 | ms |
| Original Rust ShelfDB, earlier build | Raw un-folded join | 2,500.00 | ms |
| Multi-Stack ShelfDB | MongoDB Q10 native join | 2,691.0 | us |
| Multi-Stack ShelfDB | Kdb+ four-table native join | 279.7 | us |
| DuckDB 1.5 | Hash join | 158.30 | ms |

The Multi-Stack rows use native backends. They run on 400 orders and 800 lineitem rows, not on six million rows. Do not place them in the same latency ranking.

### Relative Strengths & Trade-offs

DuckDB owns ad-hoc joins on flat tables because its hash join is dynamic. The perfected ShelfDB build wins by 18.2 times when a fiber bundle exists before the query. That advantage needs a build step. The earlier un-folded ShelfDB build loses by 15.8 times to DuckDB. The multi-stack engine keeps the pre-folded strength and uses the Zig storage tier for physical scans.

## 5. Task 3: analytical column scan over six million rows

### Task Name & Workload Characteristics

The workload computes a sum aggregation over 6,001,215 rows. DuckDB is the file-based competitor with a documented strength in SIMD vectorized scans. ShelfDB uses four accumulators in a fused loop.

### Entity Performance Breakdown

Each row is one entity. Columns give the measured query time and the unit.

| Entity | Metric | Value | Unit |
|---|---|---|---|
| Original Rust ShelfDB, perfected build | Four-accumulator fused scan | 3.80 | ms |
| Original Rust ShelfDB, earlier build | Un-fused scan | 7.60 | ms |
| Multi-Stack ShelfDB | Tick scan average, 100,000 rows | 174,415.0 | us |
| Multi-Stack ShelfDB | MongoDB Q14, 400 orders | 1,567.0 | us |
| DuckDB 1.5 | Vectorized scan | 5.60 | ms |

The Multi-Stack rows use native backends. Their row counts differ from the six million row shape.

### Relative Strengths & Trade-offs

DuckDB processes column chunks with wide vector instructions. The fused ShelfDB loop removes instruction stalls and wins by 1.47 times. The un-fused loop loses by 1.36 times. Fusion is the deciding change, not a new index. The multi-stack build keeps the fused kernel in the C++23 tier and reports `kernel=cpp23`.

## 6. Task 4: cold full ingestion of the IMDb data set

### Task Name & Workload Characteristics

The workload builds the full topological complex from 3.6 gigabytes of IMDb data. This task is the only loss in the selected run. SQLite is the file-based competitor with the fastest cold table ingestion. DuckDB and Redis also load the same source.

### Entity Performance Breakdown

Each row is one entity. Columns give the measured build time and the unit.

| Entity | Metric | Value | Unit |
|---|---|---|---|
| Original Rust ShelfDB, perfected build | Full poset build | 112.72 | s |
| Original Rust ShelfDB, perfected build | Warm fiber query | 0.009 | ms |
| Multi-Stack ShelfDB | 100,000 tick rows, 34 SQL batches | 61.0 | s |
| SQLite 3 | Table ingestion | 1.91 | s |
| DuckDB 1.5 | Ingestion | 22.60 | s |
| Redis 7 | Ingestion | 4.14 | s |

The Multi-Stack row uses 100,000 rows and 34 batch files. It is not a 3.6 gigabyte build. No like-for-like multi-stack IMDb build exists in the current cycle.

### Relative Strengths & Trade-offs

SQLite, Redis, and DuckDB win cold ingestion because they append rows without building topology. ShelfDB pays 112.72 seconds to construct posets and answer fibers. That cost buys warm queries at 0.009 milliseconds. The trade-off is valid for read-heavy workloads with long-lived data. It is invalid for bulk loading before first read.

## 7. Task 5: one-dimensional time-series slice filter

### Task Name & Workload Characteristics

The workload filters a one-hour slice from 100,000 tick records. Kdb+ is the competitor with a documented strength in in-process vector slicing over primitive arrays. ShelfDB uses a dense pointer slice.

### Entity Performance Breakdown

Each row is one entity. Columns give the measured query time and the unit.

| Entity | Metric | Value | Unit |
|---|---|---|---|
| Original Rust ShelfDB, perfected build | Dense pointer slice | 3.00 | us |
| Original Rust ShelfDB, raw evidence file | BCSF hot path | 134.80 | us |
| Multi-Stack ShelfDB | Tick slice, native backends | 19,247.0 | us |
| Multi-Stack ShelfDB | Kdb+ q client slice | 185.7 | us |
| Kdb+ 5f, in-process | q slice | 10.00 | us |
| Kdb+ 5f, IPC | Client slice | 153.30 | us |
| DuckDB 1.5 | Client slice | 2,591.00 | us |

The report and the raw evidence file disagree for the original build. I report both values and do not merge them.

### Relative Strengths & Trade-offs

Kdb+ wins in-process because it operates on flat primitive arrays. The dense pointer path in ShelfDB reaches 3.00 microseconds in the report. The client IPC path is slower than the Kdb+ in-process path but faster than Kdb+ IPC. The multi-stack native engine reaches 19,247.0 microseconds on the same shape with 100,000 rows. The SQL layer and the in-process q engine have different call scopes. Do not compare them as one number.

## 8. Notes and cautions

1. **CAUTION:** No like-for-like multi-stack result exists for Tasks 1 and 4. I record `not available` and do not substitute a different workload.
2. **CAUTION:** The raw evidence file `results/MANUAL_CLI_EXECUTION_20261027.json` states 2026-10-29 11:29:44 IST. Its values differ from the selected report. I use the internal timestamp and values in the cited report.
3. **NOTE:** The current multi-stack runs report `storage=zig-native`, `wal=c11-native`, and `kernel=cpp23`. No fallback occurred.
4. **NOTE:** The perfected build wins four of five tasks. The cold ingestion task remains a structural trade-off.
5. **NOTE:** The streaming run at 19:16:51 IST is later. It has one workload and no task set. It does not meet the task-by-task requirement.
