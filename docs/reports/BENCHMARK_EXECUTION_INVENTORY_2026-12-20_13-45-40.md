# Benchmark execution inventory

Timestamp: 2026-12-20_13-45-40, local time 13:45:40 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `69548c8793da2c8390d3677f13388510d50edf20`.

## 1. Purpose

This document lists every planned benchmark case before execution. It names the
database, the pair plan, the data set, the query text status, and the runner
status. This document does not run a benchmark. It does not claim a timing.

The source of truth for the case list is the folder
`docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/`. That folder holds
59 pair plans across 13 database families. The source of truth for the Topological
Query Language (TQL) equivalents is
`docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md`.
TQL is a declarative query over a cellular complex. Structured Query Language
(SQL) is the standard query language for relational databases.

## 2. Quantified result

Table 1 answers this question: how many cases the matrix holds. Rows are counts.
Columns are the item, the count, and the unit.

| Item | Count | Unit |
|---|---:|---|
| Database families | 13 | families |
| Pair plans | 59 | plans |
| Exact TQL query shapes in the corpus | 25 | shapes |
| SQL shapes with exact text in the corpus | 12 | shapes |
| Pair plans with an exact SQL block | 25 | plans |
| Pair plans with an exact TQL block | 38 | plans |
| Pair plans with no exact SQL block | 34 | plans |
| Pair plans with no exact TQL block | 21 | plans |

## 3. The 59 pair plans

Table 2 answers this question: which pair plans exist and what text each holds.
Rows are pair plans. Columns are the database, the plan identifier, the data
family, the exact query text status, and the runner status. The value `none`
means the approved source gives no exact SQL text. The value `description only`
means the source names a query but gives no executable text. Do not invent text
for those rows.

### 3.1 SQLite

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| TPCH_SF1 | TPC-H scale factor 1 | exact scan SQL | exact shape | local CLI present |
| IMDB_Q1 | IMDb TSV dump | exact Q1 SQL | exact shape | local CLI present |
| FRAUD_50 | IEEE-CIS fraud | exact case SQL | corpus shape | local CLI present |
| BENCHBASE_TPCC | BenchBase TPC-C | exact block in plan | none | tool absent |
| CLICKBENCH_SUBSET | ClickHouse hits | none | none | tool absent |

### 3.2 DuckDB

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| TPCH_SF1_SCAN | TPC-H scale factor 1 | exact scan SQL | exact shape | native tool absent |
| TPCH_SF1_JOIN | TPC-H scale factor 1 | exact join SQL | none | native tool absent |
| IMDB_Q1 | IMDb TSV dump | exact Q1 SQL | none | native tool absent |
| IMDB_Q2 | IMDb TSV dump | exact Q2 SQL | none | native tool absent |
| IMDB_Q3 | IMDb TSV dump | exact Q3 SQL | none | native tool absent |
| FRAUD_50 | IEEE-CIS fraud | none | corpus shape | native tool absent |
| CLICKBENCH_SUBSET | ClickHouse hits | none | none | native tool absent |
| KDB_TIMESERIES | Synthetic tick records | four exact SQL blocks | corpus shape | native tool absent |
| BENCHBASE_TPCC | BenchBase TPC-C | none | none | tool absent |

### 3.3 PostgreSQL

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| 01_TPCH_SF1 | TPC-H scale factor 1 | three exact SQL blocks | corpus shape | container absent |
| 02_IMDB_Q1 | IMDb TSV dump | exact Q1 SQL | exact shape | container absent |
| 03_50_FRAUD_CASES | IEEE-CIS fraud | none | corpus shape | container absent |
| 04_BENCHBASE_TPCC | BenchBase TPC-C | none | none | tool absent |
| 05_CLICKBENCH_SUBSET | ClickHouse hits | none | none | tool absent |
| 06_LDBC_SNB | LDBC social network benchmark | none | corpus shape | container absent |
| 07_IEEE_FRAUD | IEEE-CIS fraud | exact SQL | exact shape | container absent |
| 08_YCSB | Yahoo! Cloud Serving Benchmark | none | corpus shape | tool absent |

### 3.4 MariaDB

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| 01_TPCH_SF1 | TPC-H scale factor 1 | exact SQL | exact shape | container absent |
| 02_IMDB_Q1 | IMDb TSV dump | exact SQL | exact shape | container absent |
| 03_50_FRAUD_CASES | IEEE-CIS fraud | none | corpus shape | container absent |
| 04_BENCHBASE_TPCC | BenchBase TPC-C | none | none | tool absent |
| 05_CLICKBENCH_SUBSET | ClickHouse hits | none | none | tool absent |
| 06_IEEE_FRAUD | IEEE-CIS fraud | exact SQL | exact shape | container absent |

### 3.5 Redis

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| 01_YCSB | Yahoo! Cloud Serving Benchmark | none | four shapes | container absent |
| 02_MEMTIER_GET_SET | memtier key-value | none | five shapes | tool absent |
| 03_KEY_VALUE_POINT_LOOKUP | Point lookup | none | four shapes | container absent |
| 04_TQL_CASE_4 | TQL case four | none | four shapes | container absent |

### 3.6 Valkey

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| 01_MEMTIER_GET_SET | memtier key-value | none | five shapes | container absent |
| 02_KEY_VALUE_POINT_LOOKUP | Point lookup | none | four shapes | container absent |

### 3.7 ScyllaDB

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| 01_IMDB_DENORMALIZED_Q1 | IMDb TSV dump | three exact SQL blocks | three shapes | container absent |
| 02_IEEE_FRAUD | IEEE-CIS fraud | none | three shapes | container absent |
| 03_YCSB | Yahoo! Cloud Serving Benchmark | none | two shapes | tool absent |
| 04_KEY_VALUE_POINT_LOOKUP | Point lookup | three exact SQL blocks | four shapes | container absent |
| 05_RANGE_SLICE | Wide row slice | three exact SQL blocks | three shapes | container absent |
| 06_TQL_CASE_4 | TQL case four | one exact SQL block | six shapes | container absent |

### 3.8 Neo4j

| Plan | Data family | Query text | TQL text | Runner status |
|---|---|---|---|---|
| 01_IMDB_Q2_CYPHER | IMDb TSV dump | Cypher description only | two shapes | container absent |
| 02_GRAPH_TRAVERSAL | Graph traversal | Cypher description only | two shapes | container absent |
| 03_SNAP_FACEBOOK_TWO_HOP | SNAP Facebook | Cypher description only | two shapes | container absent |
| 04_SNAP_LIVEJOURNAL | SNAP LiveJournal | Cypher description only | two shapes | container absent |
| 05_LDBC_SNB_INTERACTIVE | LDBC social network benchmark | Cypher description only | three shapes | container absent |

### 3.9 MongoDB

| Plan | Data family | Query text | TQL text | Runner status |
|---|---|---|---|---|
| 01_MIXED_32_THREAD | Mixed workload | PyMongo calls in script | one shape | container absent |
| 02_TSBS_TIME_SERIES | TSBS time series | PyMongo calls in script | one shape | container absent |

### 3.10 Kdb+

| Plan | Data family | Query text | TQL text | Runner status |
|---|---|---|---|---|
| TIME_WINDOW_AGGREGATION | Local synthetic tick records | exact q text | exact shape | q interpreter absent |
| RANGE_SLICE | Local synthetic tick records | exact q text | exact shape | q interpreter absent |
| EXACT_POINT_LOOKUP | Local synthetic tick records | exact q text | exact shape | q interpreter absent |
| FOUR_TABLE_FRAUD_JOIN | Controlled five-row fraud data | exact q text | exact shape | q interpreter absent |
| HIGH_VARIANCE_50 | IEEE-CIS fraud | none | none | runner absent, record unsupported |
| ONE_DIMENSIONAL_VECTOR_SLICE | Local synthetic tick records | exact q text | exact shape | q interpreter absent |

### 3.11 TimescaleDB

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| PAIR_01_TSBS_DEVOPS | TSBS devops, cpu-only | generated names only | shape, type absent | container absent |
| PAIR_02_TSBS_IOT | TSBS internet of things | generated names only | shape, type absent | container absent |

### 3.12 InfluxDB

| Plan | Data family | Query text | TQL text | Runner status |
|---|---|---|---|---|
| PAIR_01_TSBS_DEVOPS | TSBS devops, cpu-only | generated names only | shape, type absent | container absent |
| PAIR_02_TSBS_IOT | TSBS internet of things | generated names only | shape, type absent | container absent |

### 3.13 QuestDB

| Plan | Data family | SQL text | TQL text | Runner status |
|---|---|---|---|---|
| PAIR_01_TSBS_DEVOPS | TSBS devops, cpu-only | generated names only | shape, type absent | container absent |
| PAIR_02_TSBS_IOT | TSBS internet of things | generated names only | shape, type absent | container absent |

## 4. The 25 exact TQL shapes

Table 3 answers this question: which TQL shapes exist with exact text. Rows are
shapes. Columns are the shape identifier, the source SQL or source operation, and
the target databases. Every shape uses
`SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 25, ENERGY_THRESHOLD: 0.005)`.
`SECTION_ENERGY` is a topological certificate. SQL has no equivalent for it.

| Shape | Source SQL or source operation | Target databases |
|---|---|---|
| A-Q01 | `SELECT c_name FROM customer WHERE c_id = 42` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q02 | `SELECT o_id FROM orders WHERE o_total > 300000` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q03 | `SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q04 | `SELECT SUM(l_price) FROM lineitem` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q05 | `SELECT MIN(o_total), MAX(o_total) FROM orders` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q06 | `SELECT l_return, SUM(l_price) FROM lineitem GROUP BY l_return` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q07 | `SELECT c_segment, COUNT(*) FROM customer GROUP BY c_segment ORDER BY c_segment` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q08 | `SELECT DISTINCT l_return FROM lineitem` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q09 | `SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q10 | orders joined to customer with `o_total > 250000` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q11 | lineitem joined to orders with `l_quantity > 40` | SQLite, DuckDB, PostgreSQL, MariaDB |
| A-Q12 | customer joined to orders, top ten by total | SQLite, DuckDB, PostgreSQL, MariaDB |
| B-TWO-HOP | two-hop `PRINCIPAL` incidence chain | MongoDB, Neo4j |
| C-GET | key get, out of structure for ShelfDB | Redis, Valkey |
| C-SET | key set, out of structure for ShelfDB | Redis, Valkey |
| D-POINT | wide column point lookup | ScyllaDB |
| D-RANGE | wide column clustering range | ScyllaDB |
| E-SHAPE1 | one-minute tick window aggregation | Kdb+ |
| E-SHAPE2 | one-hour tick slice | Kdb+ |
| E-SHAPE3 | exact tick timestamp lookup | Kdb+ |
| E-SCAN | full tick column average | Kdb+ |
| E-JOIN | four-table fraud join | Kdb+ |
| F-GROUPBY | TSBS `single-groupby-1-1-1` | TimescaleDB, InfluxDB, QuestDB |
| F-LASTPOINT | TSBS `lastpoint` | TimescaleDB, InfluxDB, QuestDB |
| F-HIGHCPU | TSBS `high-cpu-1` | TimescaleDB, InfluxDB, QuestDB |

The exact text for every shape is in section 4 to section 9 of
`docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md`.
This inventory does not duplicate that text. The runner must load the corpus at
run time so that one source holds one text.

## 5. Data sets on disk

Table 4 answers this question: which data sets exist in the working directory.
Rows are data families. Columns are the folder, the content, and the use.

| Folder under `datasets_parquet/` | Content | First use |
|---|---|---|
| `benchbase_tpch_sf0_01/` | Eight TPC-H Parquet tables | TPC-H scan and join |
| `imdb/` | Seven IMDb Parquet tables | IMDb Q1 to Q3 |
| `ieee_fraud/` | Train and test transaction and identity tables | Fraud cases |
| `graph/` | Facebook and LiveJournal graph Parquet files | Graph traversal |
| `ldbc/` | LDBC dynamic and static Parquet tables | LDBC social network benchmark |
| `timeseries_tsbs/` | Time-series tool archive | TSBS generation |

The extraction path `attached_bundle_review_2026-11-28_14-19-54/` holds tool
archives. It is local only and excluded from Git.

## 6. Declared unsupported entries

1. Kdb+ has no runner for the 50 high-variance cases. Record `unsupported` with
   that cause. Do not substitute a result from another engine.
2. Kdb+ needs a license token. Record `unsupported` when the token is absent.
3. The `Tick` hypercell type is absent for the TSBS set. An earlier pair reported
   `unknown hypercell type 'Tick'`. Define the type before that set runs. Until
   then, record `unsupported` with that cause.
4. The key-value set is out of structure for ShelfDB. Record a named cause. Do
   not record a win or a loss.
5. TSBS query generators give query type names, not generated query text. Do not
   invent the text. Generate it with the tool at run time or record
   `unsupported`.
6. Neo4j and MongoDB plans give descriptions or script calls, not a query
   string. Do not translate a description into a new query.

## 7. Resource limits for execution

1. Reserve about one quarter to one half of the host central processing unit
   and memory. The host is a low-power laptop. Run slowly.
2. Run one database pair at a time. Do not run two database containers at once.
3. Use one central processing unit and 2 gigabytes of memory for each container
   unless a plan states another limit.
4. Warm up once without timing. Run three measured passes with one thread.
5. Record the start time and the end time with the UTC offset for each pair.
6. Record the native or fallback source for every ShelfDB path. A fallback must
   report `fallback observed` and its named cause.
7. Stop and fix a pair that hits an unexpected fallback. Do not report a
   fallback as a performance win.
8. Wait three minutes after each pair before the next pair.

## 8. Warnings and cautions

- **CAUTION:** The host has no Docker command line tool. Windows Subsystem for
  Linux version 2 with Ubuntu 22.04 is available. No container runtime is
  installed there. Execution of the 59 pairs needs that runtime first.
- **CAUTION:** The 34 pair plans without an exact SQL block cannot run as
  exact-text comparisons. Mark them `unsupported` or load text from the named
  tool at run time.
- **NOTE:** This inventory is a plan. It holds no measured time.
