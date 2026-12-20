# Consolidated full-data comparison

Timestamp: 2026-12-20T17:37:01+05:30. Local time +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: 370b7bcad58f9987524067ae3e81f3f436f585e8

ShelfDB is the reference in every pair. It is not a separate opponent.

| Database | Full data set | Strength | Status | Numbers | Cause |
|---|---|---|---|---|---|
| SQLite | TPC-H SF1 full lineitem.tbl | Embedded single-file scan | Measured | SQLite best 1994.957 ms; ShelfDB best 72.6 ms; rows 6001215 |  |
| DuckDB | TPC-H SF1 full lineitem.tbl | Columnar analytical scan | Measured | DuckDB best 128 ms; ShelfDB best 73.5 ms; rows 6001215 |  |
| DuckDB | IMDb 1.900 GB | Columnar analytical join | Unsupported |  | No full-data IMDb driver |
| PostgreSQL | TPC-H SF1 full lineitem.tbl | Relational scan with ACID engine | Measured | PostgreSQL best 4626.062 ms; ShelfDB best 107.3 ms; rows 6001215 |  |
| PostgreSQL | IMDb 1.900 GB and LDBC SNB | Relational join with optimizer | Unsupported |  | No full-data join driver |
| Redis | redis-benchmark full workload, 5000000 operations per case | In-memory key set and get | Measured | Redis 38.68979336168263 us/op over 5000000 ops; ShelfDB 6894 us/op |  |
| ScyllaDB | IEEE fraud full, 100000 rows loaded | Wide-column point and clustering range | Measured | ScyllaDB point 2063140.1 us and range 1957465.7 us; ShelfDB point 12247 us and range 12142 us; rows 2526 |  |
| Neo4j | SNAP Facebook full graph, 4039 nodes and 88234 edges | Two-hop graph traversal | Measured | Neo4j best 3613.9285 ms; ShelfDB best 387.3528 ms; walks 18629698 |  |
| Kdb+ | Full synthetic tick series and IEEE fraud | Vector window aggregation and exact timestamp lookup | Unsupported |  | PyKX and q unavailable; Python exits 9009; token present |
