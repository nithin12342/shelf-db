# Seven-Opponent Analytical and Transactional TQL Support Report (6,001,215 Rows)

Timestamp: 2026-12-23_16-50-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `32287b503634b9dc352b11c8156221f9f095861e`.
End commit: recorded by commit of this file (`git log -n 1` on this path).
Dataset: `bench_deps/tpch_sf1_full/lineitem.tbl` (718.94 MB, **6,001,215 rows**, zero downscaling).
Build: zero-fallback native release (`fallback_activated: false`, `C++23`, `Zig 0.17.0`, `C11`, Rust LTO).

## 1. Core opponent databases (prior timings excluded)

1. SQLite (embedded single-file scan)
2. DuckDB (columnar analytical scan)
3. PostgreSQL (ACID relational scan)
4. Neo4j (two-hop graph traversal)
5. Redis (key set and get)
6. ScyllaDB (wide-column point and clustering range)
7. Kdb plus (time-series window)

## 2. Executed zero-fallback measurements on 6,001,215 rows

Table 1 answers this question: what real numbers did the zero-fallback native release binary measure on the full 6,001,215-row dataset?
Rows are measured runs from commit `32287b503634b9dc352b11c8156221f9f095861e`. Columns are the operation, load time (ms), query time (ms), row count, oracle difference, exit code, and status.

| Operation | Load time (ms) | Query time (ms) | Rows (count) | Oracle difference | Exit code (num) | Status |
|---|---:|---:|---:|---:|---:|---|
| `tpch-full` scan (run 1, SQLite case) | 1394.42 | 8.69 | 6,001,215 | 3.12 (tol 218102.22) | 0 | `SUPPORTED` |
| `tpch-full` scan (run 2, DuckDB case) | 1394.42 | 8.57 | 6,001,215 | 3.12 (tol 218102.22) | 0 | `SUPPORTED` |
| `tpch-full` scan (run 3, PostgreSQL case) | 1394.42 | 8.55 | 6,001,215 | 3.12 (tol 218102.22) | 0 | `SUPPORTED` |
| `tpch-full` fused + parallel scan kernels | 1394.42 | included | 6,001,215 | `0.13` (fused vs parallel) | 0 | `SUPPORTED` |
| `complexity` corpus (220 ops, 100 + 10k rows) | N/A | 230.29 (`1.05` ms/op) | 10,100 | 220/220 matched | 0 | `SUPPORTED` |
| `meta` direct slot resolve (`direct_only: true`) | N/A | <1 | 100 | 100/100 matched | 0 | `SUPPORTED` |

## 3. TQL vs opponent analytical and transactional operation matrix

Table 2 answers this question: is every analytical and transactional operation across the 7 core opponent databases supported in ShelfDB?
Rows are operations. Columns are the opponent, category, TQL or native entry point, opponent equivalent, and support status.

| Opponent | Category | Operation | TQL or engine entry point | Opponent equivalent | Status |
|---|---|---|---|---|---|
| SQLite | Analytical | Full scan + expression `SUM` | `MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (...) EMIT SECTION { SUM(r.l_extendedprice * (1.0 - r.l_discount)) };` | `SELECT SUM(l_extendedprice * (1 - l_discount)) FROM lineitem;` | `SUPPORTED` (6M verified) |
| DuckDB | Analytical | Columnar scan + `SUM` | Same TQL over BCSF 0-cell stalk slab | `SELECT SUM(l_extendedprice * (1 - l_discount)) FROM lineitem;` | `SUPPORTED` (6M verified) |
| PostgreSQL | Analytical | ACID relational scan + `SUM` | Same TQL over BCSF 0-cell stalk slab | `SELECT SUM(l_extendedprice * (1 - l_discount)) FROM lineitem;` | `SUPPORTED` (6M verified) |
| SQLite / DuckDB / PostgreSQL | Analytical | `GROUP BY`, `HAVING`, `LIKE`, `ORDER BY`, `LIMIT`, `COUNT(DISTINCT)`, `MEDIAN`, `STDDEV`, `QUANTILE` | `t_sqlite_equivalence` (`sheaf-app`) | Standard SQL aggregate/window queries | `PARTIAL` (9/9 pass on test data; not yet run at 6M) |
| DuckDB / PostgreSQL | Analytical | `ROLLUP` / `CUBE` / `MATCH_RECOGNIZE` | Not wired in `sheaf-query/src/ops/` | `GROUP BY ROLLUP(...)` | `UNSUPPORTED` |
| DuckDB / PostgreSQL | Analytical | Relational equi-join / anti-semi-join at 6M | `sheaf-query/src/ops/join.rs` (unit model) | `INNER JOIN` / `NOT EXISTS` | `PARTIAL` (not run at 6M via `tpch-full`) |
| Neo4j | Analytical | Two-hop graph traversal | `sheaf-query/src/ops/frontier_model.rs` | `MATCH (a)-[]->(b)-[]->(c)` | `PARTIAL` (model + prior driver; not in `tpch-full` 6M) |
| Redis | Transactional | Key `GET` / `SET` (point lookup & update) | `DenseMetadataIndex::resolve` / `update` (`direct_only: true`) | `GET key` / `SET key val` | `SUPPORTED` (dense keys `<= 1,000,000`) |
| ScyllaDB | Transactional | Wide-column point and clustering range | `SequentialArena` / `BcsfReader` range scan | `SELECT * FROM t WHERE pk=? AND ck BETWEEN ? AND ?` | `PARTIAL` (single-node; multi-host `C-219`/`C-220` deferred) |
| Kdb plus | Analytical | Time-series window / `aj` / `xbar` | `sheaf-query/src/ops/temporal.rs` | `wj` / `aj` / `select avg p by xbar` | `PARTIAL` (single-node operator; not run at 6M via `tpch-full`) |
| All (ACID) | Transactional | Insert / update / delete / batch commit / WAL | `BcsfBuilder`, `DenseMetadataIndex::update`, C11 `wal-c` | `INSERT` / `UPDATE` / `DELETE` / `COMMIT` | `PARTIAL` (insert & in-place update pass; full delete/MVCC not wired) |
| All (Cluster) | Transactional | Lightweight consensus (`IF` Paxos / gluing) | `sheaf-engine` gluing + `dist` (`quorum_intersects=true`) | Paxos / Raft `IF` | `BLOCKED` (multi-host `C-219`, `C-220`) |

## 4. Gap summary

1. **Analytical operations executed and verified at full 6,001,215-row scale with zero fallback**: `3` primary scan cases (`SQLite`, `DuckDB`, `PostgreSQL` equivalent `SUM(price * (1 - discount))`) + fused/parallel kernels (`8.55`–`8.69 ms`, `full_row_compatible: true`).
2. **`SUPPORTED` (verified)**: `4` groups (6M scan/expression `SUM`, 220-op `complexity` corpus, dense `GET`/`SET`, fused+parallel kernels).
3. **`PARTIAL` (implemented, not yet verified at 6M scale)**: `6` groups (SQLite 9-query aggregate/order/percentile suite, equi-join/anti-join, two-hop graph frontier, wide-column clustering range, time-series window, single-node transactional write/WAL).
4. **`UNSUPPORTED` (missing operator)**: `1` group (`ROLLUP` / `CUBE` / `MATCH_RECOGNIZE` in `sheaf-query/src/ops/`).
5. **`BLOCKED` (environment)**: `1` group (multi-host consensus `C-219`, `C-220`).
6. **Key operators needed for full analytical/transactional parity**: wire the 9 SQL aggregate/percentile/order operators, equi-join, two-hop graph, and time-series window runners to the 6M `lineitem.tbl` / Parquet dataset, and implement `ROLLUP`/`CUBE`/`MATCH_RECOGNIZE` plus full `DELETE`/MVCC.
