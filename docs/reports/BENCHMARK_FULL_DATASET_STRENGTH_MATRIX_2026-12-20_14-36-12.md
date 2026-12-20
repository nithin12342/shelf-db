# Full data set and database strength comparison matrix

Timestamp: 2026-12-20_14-36-12, local time 14:36:12 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `9f9c288c38aaa638c85f67c0114c80adb591ba36`.

## 1. Result

The user requires the full data set for every database pair. Subsets and
synthetic fixtures do not satisfy this requirement. The three pairs measured
earlier used a synthetic 5,000-row Tick fixture. Those pairs are calibration
records only. They are not part of the final comparison.

Table 1 names each database, its full data set, the strength under test, and
the matching ShelfDB capability. Rows are databases. Columns are the database,
the full data set, the strength under test, the ShelfDB counterpart, and the
TQL case set.

## 2. Concept definitions

- **ShelfDB:** the topological database in this repository. It stores a cellular
  complex and answers Topological Query Language queries. TQL is a declarative
  query over a cellular complex.
- **Full data set:** the complete named data family. It is not a row subset, a
  scale factor reduction, or a generated sample.
- **Strength:** the workload that the named database is built to run well.
- **Counterpart:** the ShelfDB query shape that exercises the same work.

## 3. The matrix

| Database | Full data set | Strength under test | ShelfDB counterpart | TQL set |
|---|---|---|---|---|
| SQLite | TPC-H SF1, 1.101 GB, 6,001,215 lineitem rows. IMDb, 1.900 GB, seven tables. IEEE-CIS fraud, 590,540 rows. | Embedded single-file relational lookup and scan. | Hypercell point lookup, full scan, and section energy certificate. | A, E |
| DuckDB | TPC-H SF1, 1.101 GB. ClickBench hits, 91 MB archive. IMDb, 1.900 GB. | In-process columnar analytical scan and multi-table join. | Hypercell scan and multi-boundary join with harmonic solve. | A |
| PostgreSQL | TPC-H SF1, 1.101 GB. IMDb, 1.900 GB. LDBC SNB, 5 MB tool plus generated data. IEEE fraud, 590,540 rows. | General relational join under ACID transactions with a cost optimizer. | Boundary incidence join and harmonic section solve. | A, B, D |
| MariaDB | TPC-H SF1, 1.101 GB. IMDb, 1.900 GB. IEEE fraud, 590,540 rows. | Row-store online transaction processing under concurrency. | Relational join shape on the same full tables. | A |
| Redis | YCSB, 708 MB archive, workloads A to F. memtier key-value. | In-memory key-value point lookup and set and get throughput. | Out of structure. Record `unsupported` with the named cause. | C |
| Valkey | memtier key-value, full operation stream. | In-memory key-value throughput after the Redis fork. | Out of structure. Record `unsupported` with the named cause. | C |
| ScyllaDB | IMDb denormalized, 1.900 GB. IEEE fraud, 590,540 rows. YCSB, 708 MB. | Wide-column partition point lookup and clustering range slice. | Wide-row hypercell point and clustering range. | D |
| Neo4j | SNAP Facebook, 4,039 nodes and 88,234 edges. SNAP LiveJournal, 260 MB archive. LDBC SNB interactive. | Graph traversal and two-hop path queries. | Boundary incidence chain over the same graph. | B |
| MongoDB | TSBS time series, full generated readings. Mixed 32-thread document workload. | Document store with mixed workloads and time-series collections. | Document mapping and time-series shape match. | B, F |
| Kdb+ | Full synthetic tick series. IEEE fraud, 590,540 rows. Five-row controlled join. | Vector time-series window aggregation and exact timestamp lookup. | Tick hypercell window, slice, point, scan, and four-table join. | E |
| TimescaleDB | TSBS cpu-only devops and Internet of Things, full generated readings. | Hypertable time partition and continuous aggregate. | Tick hypercell group by, last point, and high central processing unit. | F |
| InfluxDB | TSBS cpu-only devops and Internet of Things, full generated readings. | Tag-indexed time-series write and rollup query. | Tick hypercell group by, last point, and high central processing unit. | F |
| QuestDB | TSBS cpu-only devops and Internet of Things, full generated readings. | Structured query language time series with high ingest rate. | Tick hypercell group by, last point, and high central processing unit. | F |
| ShelfDB | All data sets above, stored as a cellular complex. | TQL topological query, harmonic section energy, native C++23, Zig, and C11 kernels, and sheaf gluing consensus. | This is the reference system. It is last in every comparison table. | A to F |

## 4. Local full data inventory

Table 2 answers this question: which full data files exist before execution.
Rows are data families. Columns are the family, the local path, the size, and
the status. The paths are relative to the repository root unless stated.

| Family | Local path | Size | Status |
|---|---|---:|---|
| TPC-H SF1 Parquet | `datasets_parquet/tpch_sf1/` | 195.4 MB | Present |
| TPC-H generator | `datasets_parquet/unconverted_assets/tpch-kit-master.zip` | 26.4 MB | Present |
| TPC-H SF0.01 Parquet | `datasets_parquet/benchbase_tpch_sf0_01/` | 2.3 MB | Present, not the full set |
| IMDb Parquet | `datasets_parquet/imdb/` | 1,403.9 MB | Present |
| IEEE-CIS fraud Parquet | `datasets_parquet/ieee_fraud/` | 104.6 MB | Present |
| SNAP Facebook | `datasets_parquet/unconverted_assets/facebook_combined.txt.gz` | 0.2 MB | Present |
| SNAP LiveJournal | `datasets_parquet/unconverted_assets/soc-LiveJournal1.txt.gz` | 259.6 MB | Present |
| YCSB | `datasets_parquet/unconverted_assets/ycsb-0.17.0.tar.gz` | 708.2 MB | Present |
| ClickBench | `datasets_parquet/unconverted_assets/ClickBench-main.zip` | 91.0 MB | Present |
| TSBS generator | `datasets_parquet/unconverted_assets/tsbs-master.zip` | 0.6 MB | Present |
| LDBC SNB tool | `datasets_parquet/unconverted_assets/ldbc_snb_interactive_v1_impls-main.zip` | 5.0 MB | Present |
| LDBC Parquet | `datasets_parquet/ldbc/` | 3.7 MB | Present |

TSBS readings and LDBC interactive data need generation from the local tools.
No network download is needed. The full data rule applies to the generated
output. Do not limit those runs to 100,000 rows.

## 5. Rule change

The plan of record at
`docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/00_INDEX/DATASET_USAGE_AND_EXECUTION_SEQUENCE_2026-11-28_14-38-34.md`
names subsets. It limits IEEE fraud to 100,000 rows and TSBS to 100,000 rows.
It starts TPC-H at scale factor 0.01. The user has now required the full data
set. This document records that change. The full data rule replaces the subset
limits in that plan. Do not report a subset result as a full data result.

## 6. Unsupported gates

1. Redis and Valkey key-value work is out of structure for ShelfDB. Record
   `unsupported` with that cause.
2. Kdb+ needs a license token. No token is present. Record `unsupported` until
   the token exists.
3. The `Tick` hypercell type is absent for the TSBS set. Record `unsupported`
   until that type exists.
4. Thirty-four pair plans give no exact SQL text. The approved plans forbid
   inventing text. Load text from the named tool at run time or record
   `unsupported`.

## 7. Warnings and cautions

- **CAUTION:** The three measured pairs used a synthetic Tick fixture. They do
  not satisfy the full data rule. Do not include them in the final comparison.
- **CAUTION:** The full IMDb data set is 1.900 GB. Run one database at a time.
  Give one container one CPU and 2 GB of memory.
- **NOTE:** ShelfDB is last in the table. Every other database is compared with
  it as the reference system.
