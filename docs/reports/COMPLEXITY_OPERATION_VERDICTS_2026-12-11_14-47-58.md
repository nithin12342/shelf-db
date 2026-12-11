# Quantified operation verdicts from complexity.txt

Timestamp: 2026-12-11_14-47-58 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `41374e7`.

This file lists all 89 operation rows in `complexity.txt`. The document says 88 operations, so the register has an off-by-one error. Each row gives the stated classical complexity, the stated ShelfDB complexity, and the verdict.

| Operation | Classical | ShelfDB | Verdict | Cause or remark |
|---|---|---|---|---|
| List Shifting (`LMOVE` / `RPOPLPUSH`) | O(1) | O(1) | equal or conditional |  |
| Set Algebra Mutation (`SINTERSTORE`, `SUNIONSTORE`, `SDIFFSTORE`) | O(N \cdot M) | O(W / 8) | win asymptotic |  |
| Stream Compaction & Trimming (`XTRIM` with `MINID` / `MAXLEN`) | O(K) | O(1) | win asymptotic |  |
| Hash Field Restructuring (`HSET`, `HDEL`) | O(1) | O(1) | equal or conditional |  |
| Hash-Slot Co-Location Tagging (`{User123}:profile`) | O(L) | O(1) | win asymptotic |  |
| Probabilistic Cardinality Counting (`PFCOUNT`) | O(1) | O(W / 8) | loss asymptotic | Redis PFCOUNT is O(1). Lean P18 proves a win only at the 1M fixture. |
| Probabilistic Membership & Frequency (`BF.EXISTS` / `CMS.QUERY`) | O(k) | O(1) | win asymptotic |  |
| Bitwise Cohort Analysis (`BITOP`, `BITCOUNT`) | O(N / 8) | O(N / 512) | win constant factor |  |
| Continuous Metric Slicing (`ZRANGEBYSCORE`) | O(\log N + K) | O(\log N) | win asymptotic |  |
| Ephemeral Lifespan Inspection (`TTL` / `PTTL`) | O(1) | O(1) | equal or conditional |  |
| Relational Equi-Join (`INNER JOIN`) | O(N + M) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Anti-Semi-Join (`NOT EXISTS`) | O(N + M) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Correlated Subquery Expansion (`CROSS JOIN LATERAL`) | O(N \cdot C_{\text{sub}}) | O(N + K) | win asymptotic |  |
| Dynamic `PIVOT` & `UNPIVOT` | O(N \cdot C) | O(1) | win asymptotic |  |
| Array Unnesting (`UNNEST`) | O(N \cdot L) | O(1) | win asymptotic |  |
| State Mutation (`MERGE INTO` / Upsert) | O(M \log N) | O(1) | win asymptotic |  |
| Dimensionality Reduction (`SUM`, `COUNT`, `VARIANCE`, `KURTOSIS`) | O(N) | O(N / 16) | win constant factor |  |
| Multi-Dimensional Lattice (`ROLLUP` / `CUBE`) | O(2^D \cdot N) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Window Ranking & Distribution (`ROW_NUMBER`, `DENSE_RANK`, `NTILE`) | O(N \log N) | O(1) | win asymptotic |  |
| Positional Window Frames (`LAG`, `LEAD`) | O(N) | O(1) | win asymptotic |  |
| Complex Event Processing (`MATCH_RECOGNIZE`) | O(N \cdot S) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Partition + Clustering Key Specification | O(1) | O(1) | equal or conditional |  |
| Inline Collection Mutation (`SET`, `LIST`, `MAP`) | O(1) | O(1) | equal or conditional |  |
| Materialized View Inversion | O(\log N) | O(1) | win asymptotic |  |
| Clustering Range Slicing | O(\log K + R) | O(\log K) | win asymptotic |  |
| Token Ring Boundary Scanning (`token()` scan) | O(N) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Lightweight Transactions (`IF` Paxos) | O(4 \cdot \text{RTT}) | O(1) | win conditional | Local cocycle check is O(1); distributed agreement needs a named consensus proof. |
| Structural Reshaping (`$project`, `$set`, `$unset`) | O(N \cdot F) | O(1) | win asymptotic |  |
| Array Unwinding (`$unwind`) | O(N \cdot L) | O(1) | win asymptotic |  |
| Document Relational Linking (`$lookup`) | O(N \log M) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Root Promotion (`$replaceRoot`) | O(N \cdot F) | O(1) | win asymptotic |  |
| Pipeline Aggregation (`$group`) | O(N) | O(N / 16) | win constant factor |  |
| Continuous Quantile Bucketing (`$bucketAuto`) | O(N \log N) | O(N \log N) | equal | No asymptotic gain; the same class remains. |
| Multi-Faceted Routing (`$facet`) | O(P \cdot N) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Document Window Fields (`$setWindowFields`) | O(N \log N) | O(N / 16) | win asymptotic |  |
| Relationship Direction Inversion | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Dynamic Label Morphing (`SET n:Processed`) | O(1) | O(1) | equal or conditional |  |
| Subgraph Projection (`gds.graph.project`) | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Declarative Path Matching (`MATCH`) | O(b^d) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Variable-Length Path Traversal (`*1..k`) | O(b^k) | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Shortest Path Discovery (Dijkstra / $A^*$) | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Topological Centrality (`PageRank`, `Betweenness`) | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Subtree Re-Parenting / Grafting | O(1) | O(1) | equal or conditional |  |
| Subtree Pruning / Promotion | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Transitive Closure Resolution | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| Lowest Common Ancestor (LCA) | O(\text{depth}) | O(1) | win asymptotic |  |
| Hierarchical Value Rollup | O(N) | O(N / 16) | win constant factor |  |
| 01. SQLite | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 01. SQLite | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 01. SQLite | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 02. DuckDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 02. DuckDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 02. DuckDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 02. DuckDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 03. PostgreSQL | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 03. PostgreSQL | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 03. PostgreSQL | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 03. PostgreSQL | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 04. MariaDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 04. MariaDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 04. MariaDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 05. Redis | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 05. Redis | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 05. Redis | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 06. Valkey | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 06. Valkey | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 06. Valkey | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 07. ScyllaDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 07. ScyllaDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 07. ScyllaDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 08. Neo4j | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 08. Neo4j | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 08. Neo4j | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 09. MongoDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 09. MongoDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 09. MongoDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 10. Kdb+ | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 10. Kdb+ | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 10. Kdb+ | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 10. Kdb+ | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 11. TimescaleDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 11. TimescaleDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 11. TimescaleDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 12. InfluxDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 12. InfluxDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 12. InfluxDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 13. QuestDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 13. QuestDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
| 13. QuestDB | not stated | truncated | unquantifiable | new complexity cell truncated in complexity.txt |
