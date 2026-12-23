# Refined types and best opponent databases 2026-12-23_16-28-26

Timestamp: 2026-12-23 16:28:26 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Start commit: 32287b503634b9dc352b11c8156221f9f095861e.
End commit: cb87c6295f495b5c34745feaacff217199c0b8db.

Result: The benchmark corpus defines six refined query families, named Set A through Set F. Each family maps one or more opponent databases to a specific Topological Query Language cell shape. The strongest opponent by category is listed with the measured outcome.

Table 1 answers this question: what refined type and opponent database belong to each benchmark category? Rows are refined benchmark families. Columns are the set, the refined type, the category, the opponent database, the best opponent in that category, and the evidence status.

| Set | Refined type | Category | Opponent database | Best opponent in category | Status |
|---|---|---|---|---|---|
| A | `Customer` over `CustomerSegment`, `Order` over `Customer`, `LineItem` over `Order` | Relational and analytical | SQLite, DuckDB, PostgreSQL, MariaDB | DuckDB for analytical scan, PostgreSQL for ACID relational scan, SQLite for embedded scan and durable point write | Measured |
| B | `Title` over `Person`, plus Set A cell shapes | Document and graph | MongoDB, Neo4j | Neo4j for graph traversal | Measured for Neo4j |
| C | `KeyValue` over `KeySpace` | Key-value | Redis, Valkey | Redis for key set and key get | Measured |
| D | `WideRow` over `PartitionKey` | Wide-column | ScyllaDB | ScyllaDB for point and clustering range | Measured |
| E | `Tick` over `Symbol`, `Payment` over `Account`, `Merchant`, `Country` | Time series and multi-face payment | Kdb plus | Kdb plus is the named category opponent | ShelfDB measured, opponent unsupported on this host |
| F | `Tick` over `Symbol` | Time-series benchmark suite | TimescaleDB, InfluxDB, QuestDB | QuestDB and TimescaleDB in the earlier TSBS cycle | Historical evidence |

Table 2 answers this question: which opponent database is best in each measured category and what was the outcome? Rows are categories. Columns are the category, the best opponent, the opponent time, the ShelfDB time, the unit, the margin, and the status.

| Category | Best opponent | Opponent time | ShelfDB time | Unit | Margin | Status |
|---|---|---:|---:|---|---|---|
| Embedded single-file scan | SQLite | 1994.957 | 72.6 | milliseconds | 27.479 faster | Measured |
| Analytical scan | DuckDB | 128.0 | 73.5 | milliseconds | 1.741 faster | Measured |
| ACID relational scan | PostgreSQL | 4626.062 | 107.3 | milliseconds | 43.113 faster | Measured |
| Two-hop graph traversal | Neo4j | 3613.9285 | 387.3528 | milliseconds | 9.330 faster | Measured |
| Key set, 5000000 operations | Redis | 38.689793 | 6894.0 | microseconds per operation | 178.187 slower | Measured |
| Key get, 5000000 operations | Redis | 35.715600 | 5184.56 | microseconds per operation | 145.162 slower | Measured |
| Wide-column point | ScyllaDB | 2063140.1 | 12247.0 | microseconds | 168.461 faster | Measured |
| Wide-column clustering range | ScyllaDB | 1957465.7 | 12142.0 | microseconds | 161.214 faster | Measured |
| Durable point write | SQLite | 2.1 | 6.9 | microseconds | 3.290 slower | Historical |
| General SQL over rows | MariaDB | 970.9 | 197.8 | milliseconds | 4.910 faster | Historical |
| Native adjacency traversal | Neo4j | 889.0 | 41.7 | milliseconds | 21.300 faster | Historical |
| Transactional generality | PostgreSQL | 1918.1 | 197.8 | milliseconds | 9.700 faster | Historical |

1. The refined type is the cell and hypercell shape that receives the benchmark query.
2. The corpus source is `docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md`.
3. The category best table uses `docs/reports/COMPLETE_BENCHMARK_COMPARISON_2026-12-22_16-42-04.md` and `docs/reports/SEVEN_DATABASE_AREA_COMPARISON.md`.
4. Set C was marked out of structure in the original corpus. Later full Redis pair evidence measured the generated Topological Query Language key-value programs.
5. Set F was marked out of structure in the original corpus because `Tick` was absent. Later ShelfDB work defined `Tick` and measured the Kdb plus equivalent queries. Kdb plus itself was unsupported on this host because no q executable was present.

WARNING: Do not mix historical area comparison numbers with the final 2026-12-20 full benchmark pair numbers. Each row names its evidence class.

NOTE: This is an analysis report. No source code changed.
