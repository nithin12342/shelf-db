# Consolidated full-data comparison

Timestamp: 2026-12-20T16:08:14+05:30. Local time +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: e7faca5e74637d6f0ff35feed1504c133d27b9d1

ShelfDB is the reference in every pair. It is not a separate opponent.

| Database | Full data set | Strength | Status | Numbers | Cause |
|---|---|---|---|---|---|
| SQLite | TPC-H SF1 full lineitem.tbl | Embedded single-file scan | Measured | SQLite best 1994.957 ms; ShelfDB best 72.6 ms; rows 6001215 |  |
| DuckDB | TPC-H SF1 full lineitem.tbl | Columnar analytical scan | Measured | DuckDB best 128 ms; ShelfDB best 73.5 ms; rows 6001215 |  |
| DuckDB | IMDb 1.900 GB | Columnar analytical join | Unsupported |  | No full-data IMDb driver |
| PostgreSQL | TPC-H SF1 full lineitem.tbl | Relational scan with ACID engine | Measured | PostgreSQL best 4626.062 ms; ShelfDB best 107.3 ms; rows 6001215 |  |
| PostgreSQL | IMDb 1.900 GB and LDBC SNB | Relational join with optimizer | Unsupported |  | No full-data join driver |
| Redis | YCSB 0.17.0 full workload | In-memory key lookup and set and get | Unsupported |  | Java and Maven absent; YCSB cannot build |
| ScyllaDB | IMDb denormalized 1.900 GB and YCSB | Wide-column point lookup and range slice | Unsupported |  | No full-data ScyllaDB driver |
| Neo4j | SNAP Facebook and LiveJournal and LDBC SNB | Graph traversal and two-hop path | Unsupported |  | No full-data Neo4j driver |
| Kdb+ | Full synthetic tick series and IEEE fraud | Vector window aggregation and exact timestamp lookup | Unsupported |  | Token present but no full-data Kdb+ driver |
