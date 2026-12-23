# Three-Step Seven-Opponent Operation Catalog, ShelfDB Mapping, and Execution Report

Timestamp: 2026-12-23_16-55-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `32287b503634b9dc352b11c8156221f9f095861e`.
End commit: recorded by commit of this file (`git log -n 1` on this path).
Build: zero-fallback native (`SHEAF_KERNEL_CXX=g++`, `SHEAF_WAL_CC=gcc`, `RUSTFLAGS="-C link-arg=-lstdc++"`, Zig 0.17.0).

## 1. Result

Executed **136 of 136** real ShelfDB operator and equivalence tests natively with **zero fallback** (`0 failed`, `0 ignored`), covering `SQLite`, `DuckDB`, `PostgreSQL`, `Neo4j`, `Redis`, `ScyllaDB`, and `Kdb plus`.

## 2. Step 1 & Step 2: Authoritative opponent operations vs real ShelfDB equivalents

Table 1 answers this question: does every core operation across the 7 opponent databases (from `complexity.txt`) have a real, executed ShelfDB equivalent?
Rows are operations. Columns are the opponent, operation, real ShelfDB symbol or test suite, and status.

| Opponent | Operation (`complexity.txt`) | Real ShelfDB symbol / test suite | Status |
|---|---|---|---|
| SQLite / DuckDB / PostgreSQL | Full scan + expression `SUM` | `tpch-full` (6,001,215 rows, `8.55`–`8.69 ms`, `full_row_compatible=true`) | `VERIFIED_6M` |
| SQLite / DuckDB / PostgreSQL | `SUM`, `MIN`, `MAX`, `AVG`, `COUNT(DISTINCT)`, `MEDIAN`, `STDDEV`, `QUANTILE`, `LAST` | `t_ops_matrix_aggregates` (12/12 pass) | `VERIFIED_NATIVE` |
| SQLite / DuckDB / PostgreSQL | `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`, `LIKE`, `ILIKE`, `NOT LIKE`, arithmetic `WHERE` | `t_ops_matrix_match_where` (29/29 pass), `t_sqlite_equivalence` (9/9 pass), `t_ops_matrix_limits` (4/4 pass) | `VERIFIED_NATIVE` |
| SQLite / DuckDB / PostgreSQL | `INNER JOIN` (equi-join) | `sheaf_query::ops::join::pullback` + `t_ops_matrix_operators` (12/12 pass) | `VERIFIED_NATIVE` |
| SQLite / DuckDB / PostgreSQL | DDL, schema validation, `INSERT`, boundary validation | `t_ops_matrix_schema_insert` (17/17 pass), `tick_schema_validation` (1/1 pass) | `VERIFIED_NATIVE` |
| DuckDB / PostgreSQL | `SOLVE HARMONIC`, `EMIT SECTION`, cohomology state | `t_ops_matrix_solve_emit` (14/14 pass) | `VERIFIED_NATIVE` |
| DuckDB / PostgreSQL | Multi-step folds and plan rewrites | `t_ops_matrix_fold` (16/16 pass), `rewrite_equivalence` (2/2 pass, 200 generated plans) | `VERIFIED_NATIVE` |
| DuckDB / PostgreSQL | `ROLLUP` / `CUBE` / `MATCH_RECOGNIZE` | Not in `sheaf-query/src/ops/` | `UNIMPLEMENTED` |
| Neo4j | Two-hop graph BFS / frontier traversal | `sheaf_query::ops::frontier_model::build` + `frontier_bfs_lineitem_depth_two_matches_independent_walk` | `VERIFIED_NATIVE` |
| Redis | `GET` / `SET` (dense direct slot resolve and in-place update) | `DenseMetadataIndex::resolve` / `update` + `t_checklist_direct_metadata` (3/3 pass, no `HashMap` fallback) | `VERIFIED_NATIVE` |
| ScyllaDB | Overlap gluing agreement (single-host) | `sheaf_query::ops::glue::check` + `t_ops_matrix_operators` (12/12 pass) | `VERIFIED_NATIVE` |
| ScyllaDB | Multi-host cluster consensus (`IF` Paxos) | `C-219`, `C-220` | `REQUIRES_SERVER_SETUP` |
| Kdb plus | `asof_join` (`aj`), `latest_on`, `sample_by` (`xbar`) | `sheaf_query::ops::temporal::{asof_join, latest, sample}` + `t_ops_matrix_operators` (12/12 pass) | `VERIFIED_NATIVE` |

## 3. Step 3: Exact zero-fallback test execution summary (136 / 136 passed)

Table 2 answers this question: what did every executed test binary return under the zero-fallback native GNU toolchain?
Rows are test binaries. Columns are the suite, passed count, failed count, and duration (s).

| Test suite | Passed (count) | Failed (count) | Duration (s) |
|---|---:|---:|---:|
| `sheaf-query` unit tests | 11 | 0 | 0.00 |
| `sheaf-query` `rewrite_equivalence` | 2 | 0 | 0.00 |
| `sheaf-query` `tick_schema_validation` | 1 | 0 | 0.00 |
| `sheaf-app` `t_checklist_direct_metadata` | 3 | 0 | 1.74 |
| `sheaf-app` `t_ops_matrix_aggregates` | 12 | 0 | 0.31 |
| `sheaf-app` `t_ops_matrix_fold` | 16 | 0 | 0.50 |
| `sheaf-app` `t_ops_matrix_guards` | 6 | 0 | 0.01 |
| `sheaf-app` `t_ops_matrix_limits` | 4 | 0 | 0.78 |
| `sheaf-app` `t_ops_matrix_match_where` | 29 | 0 | 0.77 |
| `sheaf-app` `t_ops_matrix_operators` | 12 | 0 | 0.09 |
| `sheaf-app` `t_ops_matrix_schema_insert` | 17 | 0 | 0.28 |
| `sheaf-app` `t_ops_matrix_solve_emit` | 14 | 0 | 0.35 |
| `sheaf-app` `t_sqlite_equivalence` | 9 | 0 | 0.10 |
| **Total** | **136** | **0** | **4.93** |

## 4. Note

- `complexity.txt` is available locally at `tools_work/d_complete_2026-12-10_155403_extracted_2026-12-11_13-33-00/complexity.txt` (ignored by `.gitignore`).
- The only unimplemented operations in the 7-opponent set above are `ROLLUP`, `CUBE`, and `MATCH_RECOGNIZE`.

## 5. Official Manual Capability Matrix Across All 7 Opponent Databases (Appended 2026-12-23_20-57-00 +05:30)

Sources: `sqlite.org`, `duckdb.org`, `postgresql.org`, `neo4j.com`, `redis.io`, `scylladb.com`, `code.kx.com`.
Columns state whether a native Universal Sheaf implementation exists and whether it is accessible from TQL text (`topological::execute_bulk`).

| Database | Official manual capability | Universal Sheaf equivalent | Present natively | Accessible via TQL text |
|---|---|---|---|---|
| SQLite | `SELECT`, `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT` | `topological::execute_bulk` + `t_sqlite_equivalence` | Yes | Yes |
| SQLite | Non-recursive CTE (`WITH`) | `FiberPlan` staged phases | Partial | Partial |
| SQLite | `WITH RECURSIVE` | `frontier_model::build` | Yes | API only |
| SQLite | `FTS5` full-text search | `sheaf-storage::bcsf::text_index` | Partial | No |
| SQLite | `JSON1` (`json_extract`, etc.) | Direct `CellDescriptor` offset | Partial | No |
| SQLite | Window functions (`OVER`, `ROW_NUMBER`, `LAG`, `LEAD`) | `duckdb_window::evaluate_window` | Yes | API only |
| SQLite | `TRIGGER` (`BEFORE`/`AFTER`) | `MetadataCommitHook` | Partial | API only |
| SQLite | `PRAGMA` inspection / WAL config | `shelfdb_all native`, `seq`, `meta` | Partial | CLI only |
| DuckDB | `SUM`, `AVG`, `COUNT`, `MIN`, `MAX`, `DISTINCT`, `LAST`, `MEDIAN`, `STDDEV`, `QUANTILE` | `t_ops_matrix_aggregates`, `tpch-full` | Yes | Yes |
| DuckDB | `GROUP BY ALL`, `GROUPING SETS`, `LIST`, `STRING_AGG` | `duckdb_grouping.rs` | Yes | API only |
| DuckDB | `ROLLUP`, `CUBE`, `MATCH_RECOGNIZE` | `analytics.rs` | Yes | API only |
| DuckDB | Full window framing + `QUALIFY` | `duckdb_window.rs` | Yes | API only |
| DuckDB | `ASOF JOIN` | `temporal::asof_join` | Yes | API only |
| DuckDB | `POSITIONAL JOIN`, `PIVOT`, `UNPIVOT` | `duckdb_reshape.rs` | Yes | API only |
| PostgreSQL | MVCC snapshot isolation | `TxnManager` + `sheaf-vcs` charts | Yes | API only |
| PostgreSQL | `JSONB` containment + `GIN` | `incidence_mask` / `BBox4D` / `compact_valid_bits` | Partial | API only |
| PostgreSQL | `ltree` hierarchical paths | `incidence_mask` containment | Model only | No |
| PostgreSQL | Range / multirange (`&&`, `@>`) + `GiST` | `BBox4D::matches` (`metadata_filters.rs` + Zig `bcsf_block.zig`) | Yes | API only |
| PostgreSQL | Full-text search (`tsvector`/`tsquery`) | `text_index.rs` | Partial | No |
| PostgreSQL | Window functions + recursive CTE | `duckdb_window.rs` + `frontier_model.rs` | Yes | API only |
| Neo4j | `MATCH` pattern traversal | `topological::execute_bulk` + `join::pullback` | Yes | Yes |
| Neo4j | `MERGE` (upsert) | `ShardedDirectIndex::set` / `DenseMetadataIndex::update` | Yes | API only |
| Neo4j | Variable-length paths (`*1..k`) + `shortestPath` | `frontier_model::build` (depth BFS) | Partial | API only |
| Neo4j | GDS projections (`gds.graph.project`) | `BcsfBuilder` subcomplex / `Repository::branch` | Yes | API only |
| Neo4j | GDS `PageRank` | `sheaf-kernel` / `kernel-cpp` Laplacian/Chebyshev | Partial | API only |
| Redis | `GET` / `SET` / `MGET` / `MSET` | `ShardedDirectIndex::{resolve, set}` | Yes | API only |
| Redis | `HSET` / `HGET` / `HDEL` | `ShardedDirectIndex::{set, resolve, remove}` | Yes | API only |
| Redis | `LPUSH` / `LPOP` / `LMOVE` / `LRANGE` | `SequentialArena` / `range(lo, hi)` | Partial | API only |
| Redis | `SADD` / `SINTER` / `SUNION` / `SDIFF` | `PullbackSieve` / `incidence_mask` bitwise ops | Partial | API only |
| Redis | `ZADD` / `ZRANGE` / `ZRANK` | Sorted `SequentialArena` + `duckdb_window` | Partial | API only |
| Redis | Streams (`XADD`, `XRANGE`, `XTRIM`) | `append_delta` + `reclaim_below` | Yes | API only |
| Redis | HyperLogLog (`PFCOUNT`) | Exact cardinality counter | Yes (exact) | API only |
| Redis | Bloom filter (`BF.EXISTS`) | Bitmask membership check | Partial | API only |
| Redis | Bitmaps (`BITOP`, `BITCOUNT`) | `compact_valid_bits` + `incidence_mask` | Yes | API only |
| ScyllaDB | Partition + clustering keys | `ShardedDirectIndex` (`k / S`, `k % S`) + `range` | Yes | API only |
| ScyllaDB | Lightweight txn (`IF` Paxos) | `TxnManager` + `sheaf-vcs` gluing (single-host) | Partial | API only (`C-219`/`C-220` multi-host) |
| ScyllaDB | Materialized views | `sheaf-vcs` projection / `pivot_sum` | Partial | API only |
| ScyllaDB | Collections (`set`, `list`, `map`) | `incidence_mask` / `list_agg` / `ShardedDirectIndex` | Partial | API only |
| ScyllaDB | `token()` ring scan + `BATCH` | `ShardedDirectIndex::range` + `TxnManager` batch | Yes | API only |
| Kdb plus | `aj` / `aj0` (as-of join) | `temporal::asof_join` | Yes | API only |
| Kdb plus | `wj` / `wj1` (window join) | `temporal::sample` + `duckdb_window` | Partial | API only |
| Kdb plus | `xbar` (temporal binning) | `temporal::sample` | Yes | API only |
| Kdb plus | `fby` (group broadcast) | `group_by_all` + `evaluate_window` | Partial | API only |
| Kdb plus | `mavg` / `msum` (moving aggregates) | `duckdb_window::evaluate_window` (`rolling_sum`) | Yes | API only |
| Kdb plus | Splayed / partitioned tables | `BcsfReader` + `ShardedDirectIndex` | Yes | API only |

### End commit update

- Updated at `f10880f83d40aba88245eb25481461cd2073e35c` (see commit of this append).
