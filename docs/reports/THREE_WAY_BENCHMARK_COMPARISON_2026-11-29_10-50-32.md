# Three-way benchmark comparison report

Timestamp: 2026-11-29_10-50-32, local time 10:50:32 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `7dc8688d9b05f26e8e1603b39e9f6890b425ac71`.

## 1. Result

This report gives three tables. Table 1 holds pure Rust ShelfDB performance. Table 2 holds current multi-stack ShelfDB performance. Table 3 holds native database performance in both eras.

I selected the last benchmark run that existed in the folder before I started work. The chronology index `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json` lists benchmark runs newest first. The newest pre-existing benchmark run is `docs/reports/CONTINUOUS_STREAMING_READ_WRITE_BENCHMARK_2026-10-28.md`. Its run window is 2026-10-28 19:16:51 to 19:19:52 IST. The next older benchmark run is `docs/reports/BENCHMARK_RESULTS_50_TEST_CASES_2026-10-28.md` at 17:54:46 to 17:55:13 IST. My latest run started on 2026-11-29 at 09:27 IST.

The two eras do not share one workload. The pre-existing run measures sustained streaming reads and writes. My latest run measures SQL point lookups, counts, joins, and time-series queries. A direct speed comparison across eras is not valid. Each table states its workload.

## 2. Table 1: pure Rust ShelfDB performance

Table 1 answers this question: what did pure Rust ShelfDB measure in the last pre-existing run? Each row is one metric. Columns name the metric, the value, the unit, and the run.

| Metric | Value | Unit | Run |
|---|---|---|---|
| Write throughput | 20,316 | writes/s | 2026-10-28 streaming |
| Write median latency | 45.30 | us | 2026-10-28 streaming |
| Read throughput | 3,374,169 | reads/s | 2026-10-28 streaming |
| Read median latency | 0.50 | us | 2026-10-28 streaming |
| Incremental build time | 0.69 | ms | 2026-10-28 streaming |
| Build events | 120 | count | 2026-10-28 streaming |

Source: `docs/reports/CONTINUOUS_STREAMING_READ_WRITE_BENCHMARK_2026-10-28.md`, section 2.

## 3. Table 2: now, multi-stack ShelfDB performance

Table 2 answers this question: what does ShelfDB measure now with native backends? Each row is one workload. Columns give the workload, the measured time, the unit, the backend source, and the evidence file.

Every row reports `storage=zig-native`, `wal=c11-native`, and `kernel=cpp23`. No row reports a fallback.

| Workload | Measured time | Unit | Backend source | Evidence |
|---|---|---|---|---|
| SQLite pair, Q01 point lookup | 98.5 | us | native three-tier stack | `benchmark_cycle_2026-11-28_15-50-30/result_2026-11-28_15-50-30.json` |
| DuckDB pair, Q01 point lookup | 122.5 | us | native three-tier stack | `benchmark_cycle_2026-11-28_16-07-01/result_2026-11-28_16-07-01.json` |
| PostgreSQL pair, Q01 point lookup | 562.0 | us | native three-tier stack | `benchmark_cycle_2026-11-28_19-41-00/result_2026-11-28_19-41-00.json` |
| MariaDB pair, Q01 point lookup | 93.0 | us | native three-tier stack | `benchmark_cycle_2026-11-28_19-52-05/result_2026-11-28_19-52-05.json` |
| MongoDB pair, Q01 point lookup | 758.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-33-38/result_2026-11-29_09-33-38.json` |
| MongoDB pair, Q05 count | 2,242.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-33-38/result_2026-11-29_09-33-38.json` |
| MongoDB pair, Q14 top twenty | 1,567.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-33-38/result_2026-11-29_09-33-38.json` |
| MongoDB pair, Q10 join | 2,691.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-33-38/result_2026-11-29_09-33-38.json` |
| Kdb+ tick point lookup | 526.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-59-00/result_2026-11-29_09-59-00.json` |
| Kdb+ tick slice filter | 19,247.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-59-00/result_2026-11-29_09-59-00.json` |
| Kdb+ tick scan average | 174,415.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-59-00/result_2026-11-29_09-59-00.json` |
| Kdb+ tick window aggregation | 388,587.0 | us | native three-tier stack | `benchmark_cycle_2026-11-29_09-59-00/result_2026-11-29_09-59-00.json` |
| Kdb+ four-table join | 279.7 | us | native three-tier stack | `benchmark_cycle_2026-11-29_10-10-00/result_2026-11-29_10-10-00.json` |

No current run repeats the streaming read and write workload. That benchmark is not available for the now column.

## 4. Table 3: native database performance in both eras

Table 3 answers this question: how did each named database perform in the pure Rust era and in the multi-language stack? Each row is one database. Column "Pure Rust era" gives the 2026-10-28 streaming result. Column "Now" gives the current multi-language stack result. Units are written in each cell because the workloads differ. Column "Comparison" states whether a direct comparison is valid.

| Database | Pure Rust era, 2026-10-28 | Now, 2026-11-28 or 2026-11-29 | Comparison |
|---|---|---|---|
| SQLite 3 | 15,187 writes/s, 23,130 reads/s, 28.40 us write latency | 20,000 to 25,000 us per query, CLI startup included | Not valid, workloads differ |
| DuckDB 1.5 | 2,800 writes/s, 89 reads/s, 638.10 us read latency | 50,000 to 65,000 us per query, CLI startup included | Not valid, workloads differ |
| PostgreSQL 16 | 18,250 writes/s, 22,400 reads/s, 54.80 us write latency | 50,000 us per query, CLI startup included | Not valid, workloads differ |
| MariaDB 11 | 16,400 writes/s, 20,100 reads/s, 61.00 us write latency | 50,000 us per query, CLI startup included | Not valid, workloads differ |
| Redis 7 | 88,400 writes/s, 115,000 reads/s, 11.20 us write latency | 6,849.31 SET requests/s | Not valid, different operation set |
| ScyllaDB | 64,500 writes/s, 52,100 reads/s, 15.50 us write latency | unsupported, 2 GB memory limit | Not available now |
| Neo4j | 3,200 writes/s, 4,100 reads/s, 312.00 us write latency | partial, 104,000 to 223,000 ms per batch of 20 launches | Not valid, workloads differ |
| MongoDB | not present in the 2026-10-28 streaming report | 900 to 1,000 ms per query, mongosh startup included | Era result not available |
| Kdb+ | 10.00 us slice in the older 50-case report, not in the streaming report | 43.0 to 5,430.2 us q client time | Not valid, workloads differ |
| TimescaleDB | not present in the 2026-10-28 streaming report | 2.97 to 11.25 ms median query time | Era result not available |
| QuestDB | not present in the 2026-10-28 streaming report | 3.66 to 3.92 ms median query time | Era result not available |
| InfluxDB | not present in the 2026-10-28 streaming report | unsupported, v1 loader on v2 | Era result not available |

## 5. Warnings, errors, and unavailable results

1. **WARNING:** ScyllaDB did not run. The container failed at startup. The error is `insufficient physical memory: needed 1021313024 available 500000000`. The 2 GB limit caused it. No query ran.
2. **WARNING:** InfluxDB did not load. The TSBS loader uses the InfluxDB 1.x `SHOW DATABASES` call. InfluxDB 2 returns an empty result. The loader panics with `index out of range [0] with length 0` in `listDatabases`. No query ran.
3. **WARNING:** The InfluxDB container setup returned HTTP 503 on the first start. A second start succeeded. The load gate still failed for the reason in item 2.
4. **WARNING:** TimescaleDB first failed to load. The host already had a PostgreSQL process on port 5432. A native driver did not accept SCRAM authentication. I remapped the container to port 55432 and set trust authentication. The load then succeeded.
5. **WARNING:** `high-cpu-1` queries did not generate. The TSBS generator requires a 12-hour window. The low-power interval is 02:46:41. This happened for TimescaleDB, InfluxDB, and QuestDB.
6. **WARNING:** The ShelfDB side of TimescaleDB and QuestDB did not run. The approved TQL shape fails with `unknown hypercell type 'Tick'`. The plan states no semantic equality with a TSBS query. No checksum parity exists.
7. **WARNING:** Redis and Valkey have no ShelfDB key-value path. ShelfDB is recorded as unsupported for those pairs.
8. **WARNING:** Neo4j Q10 is partial. A container stop at 2026-11-28 22:10:58 IST ended the run with exit code 137. Q10 holds six of ten batches and no final row set.
9. **NOTE:** SQLite, DuckDB, PostgreSQL, MariaDB, MongoDB, and Neo4j timings include client process startup. ShelfDB timings are in-process `elapsed_us`. The setups are not identical.
10. **NOTE:** TSBS timings include the client round trip. ShelfDB timings in Table 2 are in-process. Do not place them in one latency ranking.
11. **NOTE:** The Kdb+ internal timer reports 0.0 us for the slice and point queries. The timer resolution caused that value.
12. **NOTE:** No current streaming read and write benchmark exists. Table 1 cannot be compared with Table 2 on equal workload terms.
13. **NOTE:** No fallback occurred in any ShelfDB path that ran. Every current ShelfDB row reports the native three-tier stack.
