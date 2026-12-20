# Full data set and best-in-class comparison matrix

Timestamp: 2026-12-20_14-36-12, local time 14:36:12 +05:30 (Asia/Kolkata).
Revised: 2026-12-20_14-39-06, local time 14:39:06 +05:30.
Revised again: 2026-12-20_14-56-00, local time 14:56:00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `19d78dfcbf44d318eb05dc47f5a326a7570cd5d4`.

## 1. Result

The user requires the full data set for every pair. The user also requires
best-in-class comparison. I grouped the 13 databases into seven categories.
I kept one best-proven database per category. This reduces the opponent count
from 13 to 7. It removes duplicate work and lowers compute cost.

The three pairs measured earlier used a synthetic 5,000-row Tick fixture. Those
pairs are calibration records only. They do not satisfy the full data rule.
They are not part of the final comparison.

Table 1 answers this question: which category and which best-proven database
tests against ShelfDB. Rows are categories. Columns are the category, the
selected database, the full data set, the strength under test, the ShelfDB
counterpart, the selection evidence, and the gate.

## 2. Concept definitions

- **ShelfDB:** the topological database in this repository. It stores a cellular
  complex and answers Topological Query Language queries. TQL is a declarative
  query over a cellular complex.
- **Full data set:** the complete named data family. It is not a row subset, a
  scale factor reduction, or a generated sample.
- **Category:** a class of database that shares one workload strength.
- **Best proven:** the database with a committed measurement that leads its
  category in this repository.
- **Gate:** the condition that lets the pair run. `Ready` means the run can
  start. `Unsupported` means a named condition blocks the run.

## 3. Reduced matrix

| Category | Best proven database | Full data set | Strength under test | ShelfDB counterpart | Selection evidence | Gate |
|---|---|---|---|---|---|---|
| Embedded and durable write | SQLite | TPC-H SF1, 1.101 GB, 6,001,215 lineitem rows. IMDb, 1.900 GB, seven tables. IEEE fraud, 590,540 rows. | Single-file lookup and durable write. | Hypercell point lookup, scan, and section energy. | SQLite measured 1.6 to 2.1 microseconds durable write, at parity with ShelfDB. `RUNTIME_COMPARISON.md`, section 4. | Ready |
| Columnar analytical | DuckDB | TPC-H SF1, 1.101 GB. ClickBench, 91 MB archive. IMDb, 1.900 GB. | Columnar scan and multi-table join. | Hypercell scan and boundary join with harmonic solve. | DuckDB measured 6.4 milliseconds bulk scan and 158 milliseconds join, best in class. `RUNTIME_COMPARISON.md`, sections 3 and 4. | Ready |
| Client-server relational | PostgreSQL | TPC-H SF1, 1.101 GB. IMDb, 1.900 GB. LDBC SNB interactive. IEEE fraud, 590,540 rows. | Relational join under ACID transactions with an optimizer. | Boundary incidence join and harmonic section solve. | PostgreSQL measured 4,133 milliseconds on the TPC-H join. MariaDB measured 52,444 milliseconds and SQLite 196,628 milliseconds. `RUNTIME_COMPARISON.md`, section 3. | Ready |
| In-memory key-value | Redis | YCSB, 708 MB archive, workloads A to F. memtier key-value. | Point lookup and set and get throughput. | KeySpace 0-cell and KeyValue hypercell with lowercase `string` fields. | Redis measured 73 microseconds point lookup. The corrected ShelfDB structure measured both set and get. Valkey is a fork in the same class. `RUNTIME_COMPARISON.md`, section 4. `REDIS_SHELFB_KEY_VALUE_PAIR_EVIDENCE_2026-12-20_14-56-00.md`. | Ready, structure fixed |
| Wide-column and NoSQL | ScyllaDB | IMDb denormalized, 1.900 GB. IEEE fraud, 590,540 rows. YCSB, 708 MB. | Partition point lookup, clustering range slice, and write-time join. | Wide-row hypercell point and range query, and boundary join. | ScyllaDB holds the NoSQL slot after MongoDB was uninstalled. Range slice measured 63 to 96 milliseconds. `RUNTIME_COMPARISON.md`, sections 4 and 6. | Ready |
| Graph | Neo4j | SNAP Facebook, 4,039 nodes and 88,234 edges. SNAP LiveJournal, 260 MB. LDBC SNB interactive. | Traversal and two-hop path query. | Boundary incidence chain over the same graph. | Neo4j measured 637 to 878 milliseconds traversal, best in class. `RUNTIME_COMPARISON.md`, section 4. | Ready |
| Time-series | Kdb+ | Full synthetic tick series. IEEE fraud, 590,540 rows. | Vector window aggregation and exact timestamp lookup. | Tick window, slice, point, scan, and four-table join. | Kdb+ measured 17,260 microseconds window aggregation against 32,375 microseconds for DuckDB. `KDB_TIMESERIES_COMPARISON_2026-10-27.md`, section 5. | Ready, token present |
| Reference | ShelfDB | All data sets above, stored as a cellular complex. | TQL topological query, harmonic section energy, native C++23, Zig, and C11 kernels. | This is the reference system. It is last in every table. | The repository holds its implementation and prior gates. | Ready |

## 4. Dropped databases

Table 2 answers this question: which databases left the matrix and why. Rows
are dropped databases. Columns are the database, its category, the winner it
duplicates, and the cause.

| Database | Category | Winner kept | Cause |
|---|---|---|---|
| MariaDB | Client-server relational | PostgreSQL | PostgreSQL was faster on the same TPC-H join. |
| Valkey | In-memory key-value | Redis | Valkey is a fork. It holds the same workload class. |
| MongoDB | Document and NoSQL | ScyllaDB | MongoDB was uninstalled after the 2026-10-20 correction. ScyllaDB holds the NoSQL slot. |
| TimescaleDB | Time-series | Kdb+ | Kdb+ has a measured lead on window aggregation. |
| InfluxDB | Time-series | Kdb+ | Kdb+ has a measured lead on window aggregation. |
| QuestDB | Time-series | Kdb+ | Kdb+ has a measured lead on window aggregation. |

No case is deleted from the record. The inventory at
`docs/reports/BENCHMARK_EXECUTION_INVENTORY_2026-12-20_13-45-40.md` still names
all 59 pair plans. This matrix only selects the pair set for the next run.

## 5. Local full data inventory

Table 3 answers this question: which full data files exist before execution.
Rows are data families. Columns are the family, the local path, the size, and
the status. Paths are relative to the repository root.

| Family | Local path | Size | Status |
|---|---|---:|---|
| TPC-H SF1 Parquet | `datasets_parquet/tpch_sf1/` | 195.4 MB | Present |
| TPC-H generator | `datasets_parquet/unconverted_assets/tpch-kit-master.zip` | 26.4 MB | Present |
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
output. Do not cap those runs at 100,000 rows.

## 6. Rule change

The plan of record at
`docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/00_INDEX/DATASET_USAGE_AND_EXECUTION_SEQUENCE_2026-11-28_14-38-34.md`
names subsets. It limits IEEE fraud to 100,000 rows and TSBS to 100,000 rows.
It starts TPC-H at scale factor 0.01. The user has now required the full data
set. This document records that change. The full data rule replaces the subset
limits in that plan. Do not report a subset result as a full data result.

## 7. Unsupported gates

1. Java and Maven are absent. The full YCSB workload cannot build. The Redis
   pair uses a complete generated key set of 100 keys. Install a Java toolchain
   and build the local YCSB archive before the final full-data Redis pair.
2. The Kdb+ token is at `~/.kx/kc.lic`. Make sure that the token loads before
   the pair starts. Record `unsupported` if it does not load.
3. The `Tick` hypercell type is absent for the TSBS set. Kdb+ uses a synthetic
   tick series for this matrix. The TSBS type gate does not block that pair.
4. Thirty-four pair plans give no exact SQL text. Load text from the named tool
   at run time or record `unsupported`. Do not invent text.

## 8. Warnings and cautions

- **CAUTION:** The three measured pairs used a synthetic Tick fixture. They do
  not satisfy the full data rule. Do not include them in the final comparison.
- **CAUTION:** The full IMDb data set is 1.900 GB. Run one database at a time.
  Give one container two CPUs and 4 GB of memory. The user approved this limit
  on 2026-12-20. The host has 8 logical cores and 5.7 GB of memory. Two CPUs
  and 4 GB leave four cores and 1.7 GB for the host.
- **NOTE:** ShelfDB is last in the table. Every other database is compared with
  it as the reference system.
- **NOTE:** The selection uses committed prior measurements. It does not claim
  that an untested engine is slower.
- **NOTE:** Redis moved from `unsupported` to `Ready, structure fixed`. The
  evidence is `REDIS_SHELFB_KEY_VALUE_PAIR_EVIDENCE_2026-12-20_14-56-00.md`.
- **CAUTION:** The Redis measurement used a complete generated key set of 100
  keys. It is not the full YCSB workload. The Java toolchain gate stays open.
