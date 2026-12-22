# WSL ShelfDB TQL benchmark run 2026-12-22_15-25-56

Timestamp: 2026-12-22 15:25:56 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit: 4ed826346db22959411629674054f397bd877426.
Binary: `sheaf-db/target/release/shelfdb_all` built in Ubuntu 22.04 on Windows Subsystem for Linux.
Native status: C++23 kernel true, Zig storage true, C WAL true, source cpp23, fallback false.

Result: Only ShelfDB ran. No opponent database was started. Five benchmark TQL cases passed in the Windows Subsystem for Linux environment. Three Table 1 cases did not run because their exact full input or standalone TQL execution path is not present on disk.

Table 1 answers this question: what did the ShelfDB TQL file runner return? Rows are cases. Columns are the case, the TQL input, the ShelfDB time, the output rows, and the status.

| Case | TQL input | ShelfDB time (ms) | Output rows (rows) | Status |
|---|---|---:|---:|---|
| Redis key set sample | `kv_set_0.tql` | 15.731 | 100 | PASS |
| Redis key get sample | `kv_get_0.tql` | 10.887 | 1 | PASS |
| Scylla wide point | `wide_point_173335833663300.tql` | 11.691 | 200 | PASS |
| Scylla clustering range | `wide_range_173335987533200.tql` | 13.929 | 100 | PASS |
| Kdb plus tick window | `tick_window_awk.tql`, 100000 CSV rows | 1857.726 | 1667 | PASS |

Table 2 answers this question: which Table 1 cases did not run as standalone TQL in this pass? Rows are cases. Columns are the case, the exact missing item, and the status.

| Case | Exact missing item | Status |
|---|---|---|
| TPC-H SF1 embedded, columnar, and ACID scans | `bench_deps/tpch_sf1_full/lineitem.tbl` is 0 bytes. No standalone TQL file exists. The recorded ShelfDB run used `tpch_scan_bench.rs`. | Not run |
| SNAP Facebook two-hop traversal | Plain `facebook_combined.txt` is absent. The recorded ShelfDB run used the in-process incidence CSR in `full_neo4j_driver.rs`, not TQL execution. | Not run |

1. Redis files came from `sheaf-db/results/full_redis_final_2026-12-20_16-57-12/`.
2. Scylla files came from `sheaf-db/results/scylla_widecolumn_full_2026-12-20_17-32-56/`.
3. The Kdb TQL file was generated from `results/full_kdb_pair_2026-12-20_16-43-39/tick.csv` with the exact `tick_bench.rs` schema and window query.
4. The Kdb output count of 1667 matches the expected output count from the previous Kdb evidence file.
5. The Scylla output counts of 200 point rows and 100 range rows match the recorded ShelfDB expectations.
6. No opponent database started. No new margin against SQLite, DuckDB, PostgreSQL, Neo4j, Redis, ScyllaDB, or Kdb plus is computed from this run.

Table 3 answers this question: what commands produced the ShelfDB outputs? Rows are commands. Columns are the command and the log.

| Command | Log |
|---|---|
| `shelfdb_all tql-file <redis kv_set_0 path>` | `WSL_BENCHMARK_LOG_2026-12-22_15-09-53.txt` |
| `shelfdb_all tql-file <redis kv_get_0 path>` | `WSL_BENCHMARK_LOG_2026-12-22_15-09-53.txt` |
| `shelfdb_all tql-file <scylla wide_point path>` | `WSL_BENCHMARK_LOG_2026-12-22_15-09-53.txt` |
| `shelfdb_all tql-file <scylla wide_range path>` | `WSL_BENCHMARK_LOG_2026-12-22_15-09-53.txt` |
| `shelfdb_all tql-file <generated tick_window_awk path>` | `WSL_BENCHMARK_LOG_2026-12-22_15-09-53.txt` |

WARNING: The Redis and Scylla measured times include full TQL program parse, insert load, solve, and emit from a file. They are not the same timing basis as the 5000000 operation driver or the ScyllaDB per operation timing.

NOTE: The Windows Subsystem for Linux build log is `WSL_BUILD_LOG_2026-12-22_15-09-53.txt`. The generated Kdb TQL file and runner scripts are in this conversation folder and under `sheaf-db/results/wsl_benchmark_tql_2026-12-22_15-09-53/`.
