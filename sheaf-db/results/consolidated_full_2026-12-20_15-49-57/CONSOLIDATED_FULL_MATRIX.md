# Consolidated full-data comparison

Timestamp: 2026-12-20_15-49-57. Local time +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: 9189324d0caf8cd645fa23606dfa24f8fc9a2b98

ShelfDB is the reference system. It is measured in every pair. It is not added as a seventh opponent.

| Database | Full data set | Strength | Status | Numbers | Cause |
|---|---|---|---|---|---|
| SQLite | TPC-H SF1 full lineitem.tbl | Embedded single-file scan | Measured | SQLite best 2180.289 ms; ShelfDB best 76.5 ms; rows 6001215 |  |
| DuckDB | TPC-H SF1 full lineitem.tbl | Columnar analytical scan | Measured | DuckDB best 123 ms; ShelfDB best 112.7 ms; rows 6001215 |  |
| DuckDB | IMDb 1.900 GB | Columnar analytical join | Unsupported |  | No full-data IMDb driver |
| PostgreSQL | TPC-H SF1 full lineitem.tbl and IMDb 1.900 GB | Relational join with ACID and optimizer | Unsupported |  | postgres_driver uses a synthetic Tick fixture; full loader not built |
| Redis | YCSB 0.17.0 full workload | In-memory key lookup and set and get throughput | Unsupported |  | Java and Maven absent; YCSB cannot build. redis_driver uses a generated key set |
| ScyllaDB | IMDb denormalized 1.900 GB and YCSB | Wide-column point lookup and range slice | Unsupported |  | No full-data ScyllaDB driver |
| Neo4j | SNAP Facebook and LiveJournal and LDBC SNB | Graph traversal and two-hop path | Unsupported |  | No full-data Neo4j driver |
| Kdb+ | Full synthetic tick series and IEEE fraud | Vector window aggregation and exact timestamp lookup | Unsupported |  | Token present but no full-data Kdb+ driver |
