# Complete benchmark comparison 2026-12-22_16-42-04

Timestamp: 2026-12-22 16:42:04 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 6612aa275ba771f6450bf62afc189d9eb864e137.

Result: ShelfDB wins the 6 million row scan against SQLite, DuckDB, and PostgreSQL. ShelfDB also wins Neo4j two-hop graph traversal and ScyllaDB wide-column point and range cases. Redis wins the 5 million operation key set and get cases. Kdb plus has no measured opponent time on this host.

Table 1 answers this question: what are the complete 6 million row scan results? Rows are the three comparison cases. Columns are the opponent, the exact opponent SQL, the best opponent time, the best ShelfDB time, the unit, the margin, and the status. All three cases use the full `lineitem.tbl` of 6001215 rows.

| Opponent | Exact opponent SQL | Opponent time | ShelfDB time | Unit | Margin | Status |
|---|---|---:|---:|---|---|---|
| SQLite | `SELECT SUM(CAST(f6 AS REAL) * (1.0 - CAST(f7 AS REAL))) FROM lineitem;` | 1994.957 | 72.6 | milliseconds | 27.479 times faster | Measured |
| DuckDB | `SELECT SUM(CAST(f6 AS DOUBLE) * (1.0 - CAST(f7 AS DOUBLE))), COUNT(*) FROM lineitem;` | 128.0 | 73.5 | milliseconds | 1.741 times faster | Measured |
| PostgreSQL | `SELECT SUM(CAST(f6 AS DOUBLE PRECISION) * (1 - CAST(f7 AS DOUBLE PRECISION))), COUNT(*) FROM lineitem;` | 4626.062 | 107.3 | milliseconds | 43.113 times faster | Measured |

Topological Query Language text for the 6 million row scan:

```text
MATCH HYPERCELL l: LineItem OVER (r: LineItemRow) SOLVE HARMONIC (REGULARIZATION: 0.0, MAX_ITERATIONS: 1, ENERGY_THRESHOLD: 0.0) EMIT SECTION { SUM(r.l_extendedprice * (1.0 - r.l_discount)) };
```

Native equivalent for the 6 million row scan:

```text
SELECT SUM(l_extendedprice * (1 - l_discount)) FROM lineitem; -- BCSF 0-cell stalk slab: sum(stalk[0] * (1.0 - stalk[1]))
```

Table 2 answers this question: what is the complete benchmark matrix across all compared strengths? Rows are each benchmark case. Columns are the database, its specific strength, the full data set, the opponent time, the ShelfDB time, the unit, the margin, and the status. ShelfDB is the reference and is not an extra database.

| Database | Specific strength | Full data set | Opponent time | ShelfDB time | Unit | Margin | Status |
|---|---|---|---:|---:|---|---|---|
| SQLite | Embedded single-file scan | TPC-H SF1 full lineitem.tbl, 6001215 rows | 1994.957 | 72.6 | milliseconds | 27.479 faster | Measured |
| DuckDB | Columnar analytical scan | TPC-H SF1 full lineitem.tbl, 6001215 rows | 128.0 | 73.5 | milliseconds | 1.741 faster | Measured |
| PostgreSQL | ACID relational scan | TPC-H SF1 full lineitem.tbl, 6001215 rows | 4626.062 | 107.3 | milliseconds | 43.113 faster | Measured |
| Neo4j | Two-hop graph traversal | Full SNAP Facebook, 4039 nodes, 88234 edges | 3613.9285 | 387.3528 | milliseconds | 9.330 faster | Measured |
| Redis | Key set, 5000000 operations | 5000000 operations per workload | 38.689793 | 6894.0 | microseconds per operation | 178.187 slower | Measured |
| Redis | Key get, 5000000 operations | 5000000 operations per workload | 35.715600 | 5184.56 | microseconds per operation | 145.162 slower | Measured |
| ScyllaDB | Wide-column point | IEEE fraud full 100000 rows | 2063140.1 | 12247.0 | microseconds | 168.461 faster | Measured |
| ScyllaDB | Wide-column clustering range | IEEE fraud full 100000 rows | 1957465.7 | 12142.0 | microseconds | 161.214 faster | Measured |
| Kdb plus | Time-series window | Full 100000-row tick series | none | 10782.302 | milliseconds | no comparison | ShelfDB measured |

Table 3 answers this question: what were the four Kdb plus equivalent queries and ShelfDB times? Rows are queries. Columns are the query name, the native equivalent, the ShelfDB time, the output rows, and the status.

| Query | Native equivalent | ShelfDB time (milliseconds) | Output rows | Status |
|---|---|---:|---:|---|
| Window | One-minute bucket window aggregation | 10.782302 | 1667 | Measured |
| Slice | One-hour range slice filter | 9.421268 | 1 | Measured |
| Point | Exact timestamp point lookup | 9.348161 | 1 | Measured |
| Scan | Full column average scan | 8.863678 | 1 | Measured |

Table 4 answers this question: what did the fresh full 6 million row ShelfDB-only WSL run return with the final installed binary? Rows are the three Table 1 scan equivalents. Columns are the case, the ShelfDB time, the output sum, and the status. No opponent database ran in this pass.

| Case | ShelfDB time (milliseconds) | Output sum | Status |
|---|---:|---:|---|
| SQLite scan equivalent | 10.018721 | 218102223881.86432 | PASS |
| DuckDB scan equivalent | 9.847647 | 218102223881.86432 | PASS |
| PostgreSQL scan equivalent | 10.754727 | 218102223881.86432 | PASS |

Query and native equivalent details for the non 6 million row cases:

```text
Neo4j Cypher:
MATCH (a:Node)-[:LINK]-(b:Node)-[:LINK]-(c:Node) WHERE a <> c RETURN count(*) AS walks;
ShelfDB native equivalent: in-process incidence CSR over BCSF boundary slices.

Redis:
SET and GET through generated KeySpace and KeyValue Topological Query Language programs.
ShelfDB native equivalent: typed local scan, ordered boundary match, compact CSR, shifted conjugate gradient, EMIT.

ScyllaDB point:
SELECT clustering, value FROM shelfbench.wide_rows WHERE partition = 'product:S';
ShelfDB Topological Query Language file: wide_point_173335833663300.tql.

ScyllaDB range:
SELECT clustering, value FROM shelfbench.wide_rows WHERE partition = 'product:S' AND clustering >= 3012027 AND clustering < 3037017;
ShelfDB Topological Query Language file: wide_range_173335987533200.tql.

Kdb plus:
select avg price, sum size by 0D00:01:00 xbar time from quotes
ShelfDB Topological Query Language: sheaf-app/src/bin/tick_bench.rs::queries.
```

Evidence sources:

1. `sheaf-db/results/full_tpch_scan_2026-12-20_15-38-00/FULL_TPCH_SCAN_PAIR_2026-12-20_15-38-49.json`.
2. `sheaf-db/results/full_tpch_duckdb_2026-12-20_15-47-00/FULL_TPCH_DUCKDB_PAIR_2026-12-20_15-49-14.json`.
3. `sheaf-db/results/full_tpch_postgres_2026-12-20_15-59-00/FULL_TPCH_POSTGRES_PAIR_2026-12-20_16-07-54.json`.
4. `results/FULL_FACEBOOK_NEO4J_PAIR_2026-12-20_16-59-27.json`.
5. `sheaf-db/results/full_redis_final_2026-12-20_16-57-12/FULL_REDIS_SHELFB_PAIR_2026-12-20_17-03-32.json`.
6. `sheaf-db/results/scylla_widecolumn_full_2026-12-20_17-32-56/FULL_SCYLLA_WIDECOLUMN_PAIR_2026-12-20_17-33-41.json`.
7. `results/full_kdb_pair_2026-12-20_16-43-39/FULL_KDB_SHELFB_PAIR_2026-12-20_16-44-45.json`.
8. `docs/conversations/full-6m-tql-run_2026-12-22_15-59-46/FULL_TPCH_RESULT_2026-12-22_15-59-46.txt`.

WARNING: The original pairs ran on an AMD Ryzen 3 7320U with 8 logical cores, 5.7 GB RAM, one path at a time, 2 CPUs, and 4 GB limits unless the evidence file states another limit. The fresh WSL run did not start opponent databases. Do not mix those two timing bases in one performance claim.

NOTE: The Redis ShelfDB timing basis is not equivalent to 5000000 separate Redis operations. The ShelfDB generated program represents the key space and query workload. The margin shows that measurement difference honestly.

NOTE: The Neo4j ShelfDB path is the native incidence CSR. The Topological Query Language string in that evidence file was not executed over a 18629698 hypercell program.
