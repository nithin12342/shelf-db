# Benchmark, dataset, and TQL coverage inventory

**Timestamp:** 2026-12-06_15-05-35, local time 15:05:35 +05:30 (Asia/Kolkata).
**Remote:** `origin https://github.com/nithin12342/shelf-db.git`.
**Branch:** `combined-stack-feature-improvement`.
**Top commit at writing:** `5e7a8f3038cfb98d4b0ebfac40a29a869a1721bc`.

## 1. Purpose

This document answers three questions for every established database in the benchmark set.

1. Which benchmark does the repository use?
2. Which dataset does that benchmark load?
3. Which queries does the repository record, and does a TQL equivalent exist for each query?

This document does not run a benchmark. It does not change code. It reads the plan documents and the result documents.

## 2. Terms

1. **TQL** means Topological Query Language. A TQL query is a declarative query over a cellular complex.
2. **SQL** means Structured Query Language. It was the old compatibility path into TQL. The repository removed that path on 2026-12-05.
3. **q** means the query language of kdb+.
4. **CQL** means Cassandra Query Language.
5. **MQL** means MongoDB Query Language.
6. **Rust ShelfDB** means the pure Rust build. It reports `rust-fallback` for storage, WAL, and kernel.
7. **Combined-Stack ShelfDB** means the multi-language build. It reports `zig-native` storage, `c11-native` WAL, and `cpp23` kernel.
8. **Covered** means the repository holds the query text, analyzed the query, and wrote a TQL equivalent.

## 3. Result

Thirteen established databases have comparison plans against both ShelfDB builds. The plan tree holds 59 pair plans.

The repository fully covers one query family. That family is the 12-query TPC-H-like set A-Q01 to A-Q12. It also covers the six canonical trilateral queries. Those six queries are window, slice, point, scan, single-groupby-1-1-1, and lastpoint.

The repository partly covers five families. Those families are the kdb+ time-series set, the TSBS set, the ScyllaDB point and range set, the Neo4j two-hop set, and the MongoDB TPC-H subset.

The repository does not cover six families with query text. Those families are the 50 fraud cases, BenchBase TPC-C, ClickBench, YCSB, memtier, and LDBC SNB.

Only four external databases have a completed measured run against both ShelfDB builds. Those databases are kdb+, TimescaleDB, QuestDB, and MongoDB. SQLite and PostgreSQL have a same-environment run on a 1,300-row synthetic set. DuckDB and MariaDB have stored values only. Redis, Valkey, ScyllaDB, Neo4j, and InfluxDB have no completed run.

## 4. Dataset inventory

Table 1 answers this question: which dataset does each benchmark load, where does the dataset live, and which engines use it? Each row is one dataset. Each column gives one fact.

| Dataset | Path in the bundle or local path | Size and shape | Benchmark | Engines |
|---|---|---|---|---|
| TPC-H SF1 tables | `tpch/sf1_tbl/` | 1.101 GB, 6,001,215 lineitem rows | TPC-H | SQLite, DuckDB, PostgreSQL, MariaDB |
| IMDb title files | `imdb/title.ratings.tsv.gz`, `imdb/title.basics.tsv.gz` | 1.9 GB recorded, about 3.6 GB planned | IMDb JOB, IMDb Q1 to Q3 | SQLite, DuckDB, PostgreSQL, MariaDB, ScyllaDB, Neo4j |
| IEEE-CIS fraud | `ieee_fraud/train_transaction.csv` | 124 MB zip, 1.355 GB extracted, 590,540 rows, 20,663 frauds, first 100,000 rows for the run | IEEE fraud, 50 fraud cases | SQLite, DuckDB, PostgreSQL, MariaDB, ScyllaDB, kdb+ |
| SNAP Facebook | `graph/facebook_combined.txt.gz` | 4,039 nodes, 88,234 edges | SNAP graph smoke test | Neo4j |
| SNAP LiveJournal | `graph_production/soc-LiveJournal1.txt.gz` | Production graph, deferred until approval | SNAP graph production test | Neo4j |
| YCSB | `nosql_ycsb/ycsb-0.17.0.tar.gz` | 100,000 operations, workloads A to F | YCSB | Redis, Valkey, ScyllaDB, PostgreSQL |
| TSBS | `timeseries_tsbs/tsbs-master.zip` | 100,000 rows, 100 hosts, 10-second interval, `cpu-only` | TSBS devops and IoT | TimescaleDB, InfluxDB, QuestDB, MongoDB |
| ClickBench | `tree_json_olap/ClickBench-main.zip` | 100,000-row slice | ClickBench | SQLite, DuckDB, PostgreSQL, MariaDB |
| kdb+ tick table | `data/quotes.csv` | 100,000 rows, 1,388,890 bytes, SHA-256 `163d136ae8468988dd060bca9bea02122a47176a662562dff3183e75bed68959` | kdb+ time series and the six canonical queries | kdb+, TimescaleDB, QuestDB, MongoDB, Rust ShelfDB, Combined-Stack ShelfDB |
| Synthetic TPC-H-like SF 0.01 | `data/synthetic_sf001` | 86,805 rows | SQL-to-TQL execution plan | ShelfDB |
| Synthetic trilateral set | `data/shelf_synthetic` | 100 customer, 400 order, 800 lineitem rows, 1,300 rows in total | TPC-H-like subset | SQLite, PostgreSQL, MongoDB, Rust ShelfDB, Combined-Stack ShelfDB |
| Controlled fraud join | Local 5-row table | 5 rows | kdb+ four-table fraud join | kdb+ |

## 5. Benchmark and query inventory

Table 2 answers this question: which benchmark and link does each database use, which query language does the benchmark speak, which dataset does it load, which queries does the repository record, and does a TQL equivalent exist? Each row is one established database. Each column gives one fact.

| Database | Benchmark | Benchmark link | Language | Dataset | Queries recorded in the repository | TQL equivalent status |
|---|---|---|---|---|---|---|
| SQLite | TPC-H SF1, IMDb Q1, 50 fraud, BenchBase TPC-C, ClickBench | [tpch-kit](https://github.com/gregrahn/tpch-kit), [imdbws](https://datasets.imdbws.com/), [BenchBase](https://github.com/cmu-db/benchbase), [ClickBench](https://github.com/ClickHouse/ClickBench) | SQL | TPC-H SF1, IMDb, IEEE fraud, ClickBench slice, synthetic 1,300 rows | 12-query TPC-H-like set A-Q01 to A-Q12. IMDb Q1 SQL text. 50 case names. No BenchBase text. No ClickBench text. | Written for A-Q01 to A-Q12 as `Q01.tql` to `Q12.tql`. Written for Q01, Q03, Q09, Q10 as rendered files. Absent for the 50 cases, BenchBase, and ClickBench. |
| DuckDB | TPC-H scan and join, IMDb Q1 to Q3, 50 fraud, ClickBench, kdb+ time series, BenchBase | [tpch-kit](https://github.com/gregrahn/tpch-kit), [ClickBench](https://github.com/ClickHouse/ClickBench), [BenchBase](https://github.com/cmu-db/benchbase), [imdbws](https://datasets.imdbws.com/) | SQL | TPC-H SF1, IMDb, IEEE fraud, ClickBench, kdb+ tick | A-Q01 to A-Q12. IMDb Q1 SQL. IMDb Q2 Cypher. IMDb Q3 description only. 50 case names. kdb+ three shapes. | Written for A-Q01 to A-Q12. Written for Q01, Q05, Q10, Q14 as rendered files. Absent for IMDb Q3, the 50 cases, ClickBench, and BenchBase. |
| PostgreSQL | TPC-H, IMDb Q1, 50 fraud, BenchBase, ClickBench, LDBC SNB, IEEE fraud, YCSB | [tpch-kit](https://github.com/gregrahn/tpch-kit), [BenchBase](https://github.com/cmu-db/benchbase), [LDBC SNB](https://github.com/ldbc/ldbc_snb_interactive_v1_impls), [imdbws](https://datasets.imdbws.com/), [ClickBench](https://github.com/ClickHouse/ClickBench), [YCSB](https://github.com/brianfrankcooper/YCSB) | SQL | TPC-H SF1, IMDb, IEEE fraud, ClickBench, LDBC SNB, YCSB | A-Q01 to A-Q12. IMDb Q1. 50 case names. LDBC query names only. YCSB workload names A to F. | Written for A-Q01 to A-Q12. Written for Q01, Q03, Q09, Q10 as rendered files. Absent for LDBC, YCSB, ClickBench, BenchBase, and the 50 cases. |
| MariaDB | TPC-H, IMDb Q1, 50 fraud, BenchBase, ClickBench, IEEE fraud | [tpch-kit](https://github.com/gregrahn/tpch-kit), [BenchBase](https://github.com/cmu-db/benchbase), [ClickBench](https://github.com/ClickHouse/ClickBench), [imdbws](https://datasets.imdbws.com/), [IEEE fraud](https://www.kaggle.com/c/ieee-fraud-detection) | SQL | TPC-H SF1, IMDb, IEEE fraud, ClickBench | A-Q01 to A-Q12. IMDb Q1. 50 case names. | Written for A-Q01 to A-Q12. No MariaDB-specific TQL beyond the shared set. Absent for the 50 cases, ClickBench, and BenchBase. |
| Redis | YCSB, memtier GET and SET, point lookup, TQL case 4 | [YCSB](https://github.com/brianfrankcooper/YCSB), [memtier](https://github.com/redis/memtier_benchmark) | Redis commands (RESP) | YCSB 100,000 keys | Workload names A to F. GET and SET names. No exact command text in the approved documents. | `C-GET` and `C-SET` written in the corpus. Marked out of structure. No standalone `.tql` file. |
| Valkey | memtier GET and SET, point lookup | [memtier](https://github.com/redis/memtier_benchmark) | Redis commands (RESP) | 100,000 keys | GET and SET names only. No exact command text. | `C-GET` and `C-SET` only. Marked out of structure. |
| ScyllaDB | IMDb denormalized Q1, IEEE fraud, YCSB, point lookup, range slice, TQL case 4 | [YCSB](https://github.com/brianfrankcooper/YCSB), [imdbws](https://datasets.imdbws.com/), [IEEE fraud](https://www.kaggle.com/c/ieee-fraud-detection) | CQL | IMDb denormalized, IEEE fraud, YCSB | Point lookup and range slice names. No exact CQL text. | `D-POINT` and `D-RANGE` written in the corpus. No standalone `.tql` file. |
| Neo4j | IMDb Q2 Cypher, graph traversal, SNAP Facebook two-hop, SNAP LiveJournal, LDBC SNB | [LDBC SNB](https://github.com/ldbc/ldbc_snb_interactive_v1_impls), [SNAP Facebook](https://snap.stanford.edu/data/egonets-Facebook.html), [SNAP LiveJournal](https://snap.stanford.edu/data/soc-LiveJournal1.html), [imdbws](https://datasets.imdbws.com/) | Cypher | IMDb, SNAP Facebook, SNAP LiveJournal, LDBC SNB | IMDb Q2 Cypher text. One two-hop `PRINCIPAL` shape. LDBC query names only. | One two-hop `PRINCIPAL` shape written in the corpus. IMDb Q2 mapped. Absent for LDBC, LiveJournal, and the full traversal set. |
| MongoDB | Mixed 32-thread, TSBS time series | [TSBS](https://github.com/timescale/tsbs), local `mongo_bench.py` | MQL through PyMongo | TSBS, synthetic 1,300 rows | PyMongo calls in `mongo_bench.py`. TPC-H-like Q01, Q03, Q09, Q10. Rendered Q01, Q05, Q10, Q14. | Written for Q01, Q03, Q09, Q10 and Q01, Q05, Q10, Q14 as rendered files. TSBS through Set F. Absent for the mixed 32-thread case. |
| kdb+ | Window aggregation, range slice, exact point lookup, four-table fraud join, 50 cases, one-dimensional vector slice | Local `scripts/benchmark/bench_kdb_timeseries.py` and `scripts/benchmark/bench_kdb_join.py`, no public link | q | `data/quotes.csv`, 100,000 rows, controlled 5-row fraud table | Exact q text for window, slice, point, scan, and join. 50 case names. | `E-SHAPE1`, `E-SHAPE2`, `E-SHAPE3`, `E-SCAN`, `E-JOIN` written in the corpus and in `kdb_window_hypercell.tql`, `kdb_slice_hypercell.tql`, `kdb_point_hypercell.tql`, `kdb_scan_hypercell.tql`. Absent for the 50 cases. |
| TimescaleDB | TSBS devops, TSBS IoT | [TSBS](https://github.com/timescale/tsbs) | SQL (PostgreSQL) | TSBS 100,000 rows | single-groupby-1-1-1, lastpoint, high-cpu-1 | `F-GROUPBY`, `F-LASTPOINT`, `F-HIGHCPU` written in the corpus and in `tsbs_single-groupby-1-1-1_hypercell.tql` and `tsbs_lastpoint_hypercell.tql`. Ran on 2026-12-01. |
| InfluxDB | TSBS devops, TSBS IoT | [TSBS](https://github.com/timescale/tsbs) | InfluxQL and Flux | TSBS 100,000 rows | single-groupby-1-1-1, lastpoint, high-cpu-1 | Same Set F equivalents. No live run. The v1 loader failed on v2. |
| QuestDB | TSBS devops, TSBS IoT | [TSBS](https://github.com/timescale/tsbs) | SQL over the PostgreSQL wire and HTTP | TSBS 100,000 rows | single-groupby-1-1-1, lastpoint, high-cpu-1 | Same Set F equivalents. Ran on 2026-12-01. |

## 6. Query-level coverage for the TPC-H-like set

The repository uses a 12-query TPC-H-like set. It is not the official 22-query TPC-H set. The source is `docs/reports/SQL_TQL_CORPUS_2026-11-22_11-53-08.md` and the corpus `docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md`.

Table 3 answers this question: does a TQL file exist for each query in the 12-query set? Each row is one query. Each column gives one fact.

| Query | Source SQL | TQL file | Equivalent written |
|---|---|---|---|
| A-Q01 | `SELECT c_name FROM customer WHERE c_id = 42` | `Q01.tql` | Yes |
| A-Q02 | `SELECT o_id FROM orders WHERE o_total > 300000` | `Q02.tql` | Yes |
| A-Q03 | `SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5` | `Q03.tql` | Yes |
| A-Q04 | `SELECT SUM(l_price) FROM lineitem` | `Q04.tql` | Yes |
| A-Q05 | `SELECT MIN(o_total), MAX(o_total) FROM orders` | `Q05.tql` | Yes |
| A-Q06 | `SELECT l_return, SUM(l_price) FROM lineitem GROUP BY l_return` | `Q06.tql` | Yes |
| A-Q07 | `SELECT c_segment, COUNT(*) FROM customer GROUP BY c_segment ORDER BY c_segment` | `Q07.tql` | Yes |
| A-Q08 | `SELECT DISTINCT l_return FROM lineitem` | `Q08.tql` | Yes |
| A-Q09 | `SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20` | `Q09.tql` | Yes |
| A-Q10 | `orders` joined to `customer` with `o_total > 250000` | `Q10.tql` | Yes |
| A-Q11 | `lineitem` joined to `orders` with `l_quantity > 40` | `Q11.tql` | Yes |
| A-Q12 | `customer` joined to `orders`, top ten by total | `Q12.tql` | Yes |

The files live in `sheaf-db/results/sql_tql_execution_2026-11-22_11-53-08/`. The rendered files for the live runs live in `sheaf-db/results/trilateral_same_env_2026-11-29_18-07-30/SHELFB/` and `sheaf-db/results/trilateral_four_db_2026-12-01_19-07-46/SHELFB/`.

The label `Q14` in the four-database run holds the A-Q09 SQL text. It is a run label, not a 14th query.

## 7. Query-level coverage for the six canonical trilateral queries

The six canonical queries come from `sheaf-db/results/trilateral_full_2026-12-01_20-14-46/KDDL_TQL_DEFINITION_2026-12-01_22-09-00.md`. Every engine ran them on `data/quotes.csv` with 100,000 rows.

Table 4 answers this question: does a TQL file exist for each canonical query, and did each engine run it? Each row is one query. Each column gives one fact.

| Query | kdb+ text | TQL file | Engines that ran it |
|---|---|---|---|
| window | `0! select price:avg price, size:sum size by bucket:i div 60 from quotes` | `kdb_window_hypercell.tql` | Rust ShelfDB, Combined-Stack ShelfDB, kdb+, TimescaleDB, QuestDB, MongoDB |
| slice | `select price:avg price, size:sum size from quotes where i>=900, i<4500` | `kdb_slice_hypercell.tql` | Rust ShelfDB, Combined-Stack ShelfDB, kdb+, TimescaleDB, QuestDB, MongoDB |
| point | `select price, size from quotes where i=2535` | `kdb_point_hypercell.tql` | Rust ShelfDB, Combined-Stack ShelfDB, kdb+, TimescaleDB, QuestDB, MongoDB |
| scan | `select price:avg price from quotes` | `kdb_scan_hypercell.tql` | Rust ShelfDB, Combined-Stack ShelfDB, kdb+, TimescaleDB, QuestDB, MongoDB |
| single-groupby-1-1-1 | `0! select price:avg price by bucket:i div 60 from quotes where i>=0, i<3600` | `tsbs_single-groupby-1-1-1_hypercell.tql` | Rust ShelfDB, Combined-Stack ShelfDB, kdb+, TimescaleDB, QuestDB, MongoDB |
| lastpoint | `select from quotes where i=max i` | `tsbs_lastpoint_hypercell.tql` | Rust ShelfDB, Combined-Stack ShelfDB, kdb+, TimescaleDB, QuestDB, MongoDB |

The run gave 48 checks and 0 failures. The record is `sheaf-db/results/trilateral_full_2026-12-01_20-14-46/verification.json`.

## 8. Coverage summary

Table 5 answers this question: has every query used in the benchmark been taken, analyzed, and given a TQL equivalent? Each row is one established database. Each column gives one status and one reason.

| Database | Every query covered? | Reason |
|---|---|---|
| SQLite | Partial | The 12-query TPC-H-like set is covered. The 50 fraud cases, BenchBase, and ClickBench have no query text and no TQL equivalent. |
| DuckDB | Partial | The 12-query set is covered. IMDb Q3, the 50 cases, ClickBench, and BenchBase are not covered. |
| PostgreSQL | Partial | The 12-query set is covered. LDBC, YCSB, ClickBench, BenchBase, and the 50 cases are not covered. |
| MariaDB | Partial | The 12-query set is covered. The 50 cases, ClickBench, and BenchBase are not covered. |
| Redis | No | YCSB and memtier commands are not taken. `C-GET` and `C-SET` exist but are marked out of structure. |
| Valkey | No | No exact command text. `C-GET` and `C-SET` only, and both are out of structure. |
| ScyllaDB | Partial | Point and range queries have `D-POINT` and `D-RANGE`. YCSB, IMDb, and fraud have no TQL. |
| Neo4j | Partial | One two-hop `PRINCIPAL` shape exists. LDBC, LiveJournal, and the full traversal set have no TQL. |
| MongoDB | Partial | The TPC-H subset and TSBS query types are covered. The mixed 32-thread case is not covered. |
| kdb+ | Partial | Window, slice, point, scan, and join are covered. The 50 cases have names only. |
| TimescaleDB | Partial | Three TSBS query types are covered. The other TSBS query types are not covered. |
| InfluxDB | Partial | Three TSBS query types are covered. The other TSBS query types are not covered. No live run. |
| QuestDB | Partial | Three TSBS query types are covered. The other TSBS query types are not covered. |

## 9. Run records

Table 6 answers this question: which run actually executed both ShelfDB builds against which external databases? Each row is one run record.

| Run record | External databases | Queries | Dataset | Result |
|---|---|---|---|---|
| `trilateral_same_env_2026-11-29_18-07-30` | SQLite, PostgreSQL, MongoDB | Q01, Q03, Q09, Q10 | 100 customer, 400 order, 800 lineitem rows | Pass. All checksums matched. |
| `trilateral_four_db_2026-12-01_19-07-46` | kdb+, MongoDB, TimescaleDB, QuestDB | kdb+ window, slice, point, scan. MongoDB Q01, Q05, Q10, Q14. TSBS single-groupby-1-1-1 and lastpoint | 100,000 tick rows, 100 tags and 100,000 readings, 1,300 documents | Partial. MongoDB passed. kdb+, TimescaleDB, and QuestDB reported `unsupported` because the `Tick` type was absent at that time. |
| `trilateral_full_2026-12-01_20-14-46` | kdb+, TimescaleDB, QuestDB, MongoDB | window, slice, point, scan, single-groupby-1-1-1, lastpoint | 100,000 rows in `data/quotes.csv` | Pass. 48 checks and 0 failures. |
| `trilateral_tick_2026-12-01_19-49-09` | kdb+, TSBS | The same six queries | 100,000 rows | Pass. Rust TQL rerun and compatibility SQL rerun. |
| `trilateral_2026-11-29_17-12-16` | SQLite, DuckDB, PostgreSQL, MariaDB, MongoDB | A-Q01, A-Q03, A-Q09, A-Q10 | Stored cycle values, not a live load | Pass on checksums. External times include process start. |

## 10. Gaps

1. **No TQL text:** the 50 fraud cases, BenchBase TPC-C, ClickBench, YCSB, memtier, and LDBC SNB.
2. **No standalone `.tql` file:** Redis, Valkey, ScyllaDB, and Neo4j. The corpus holds shapes only.
3. **No live run with both builds:** Redis, Valkey, ScyllaDB, Neo4j, InfluxDB, DuckDB, and MariaDB.
4. **Stored values only:** DuckDB and MariaDB.
5. **Official benchmark sets not taken:** the official 22-query TPC-H set, the 43-query ClickBench set, the 21-query LDBC SNB Interactive set, and the 113-query JOB set.
6. **Query text absent:** the approved documents give workload names for YCSB, memtier, and TSBS. They do not give the generated query text for every case.

## Warnings and notes

- **NOTE:** The SQL compatibility path is removed. Read every SQL column as historical.
- **NOTE:** The current ShelfDB path is TQL only. The command line interface accepts `tql` and `tql-file`.
- **CAUTION:** Do not compare the in-process ShelfDB time with the external client time as one ranking. The setups differ.
- **CAUTION:** The 100,000-row TQL program carries all rows in the program text. The parse and load cost is about 0.8 seconds per query. This is a measured limit, not a query cost.
- **NOTE:** The protected archive `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` stayed excluded from every read and every search.
