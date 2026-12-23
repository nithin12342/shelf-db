# All 89 Operations: Numerical Lower/Upper Bounds and Hardware Bounds

Timestamp: 2026-12-23_15-28-00 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Start commit: `e007585c955f2d582360cd844106e1c90fa6cf2c`.
End commit: `2815da3b7ed48da5f6a08d4249483385464f911f`.

## 1. Declared Numerical Parameters

Table 1 answers this question: which concrete numbers define every bound below?

| Parameter | Value | Meaning |
| --- | ---: | --- |
| N (rows / keys) | 6001215 | TPC-H SF1 lineitem cardinality |
| W = ceil(N / 64) | 93769 | 64-bit bitmask words |
| S512 = ceil(N / 512) | 11722 | 512-bit AVX-512 bitwise ops |
| S16 = ceil(N / 16) | 375076 | 16-lane AVX-512 f32 SIMD ops |
| H = ceil(log2(N)) | 23 | Balanced binary B-tree height (2^23 = 8,388,608 >= N) |
| HLL | 16384 | HyperLogLog register count |
| B^5 = 4^5 | 1024 | Exponential BFS expansion (b=4, depth k=5) |
| MH | 1 * ops cycles | Modified Harvard split I-cache / D-cache (overlapped fetch + read) |
| VN | 2 * ops cycles | Von Neumann shared bus (serialized fetch + read) |

## 2. Complete 89-Operation Matrix

Table 2 answers this question: what are the numerical lower bound, upper bound, opponent cost, space cost, modified Harvard cycles, and von Neumann cycles for every row in complexity.txt?

| Row | Operation | Lower (L) | Upper (U) | Opponent (O) | ShelfDB Space | Opponent Space | MH (cycles) | VN (cycles) | Verdict |
| ---: | --- | ---: | ---: | ---: | --- | --- | ---: | ---: | --- |
| 1 | **List Shifting** (`LMOVE` / `RPOPLPUSH`) | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 2 | **Set Algebra Mutation** (`SINTERSTORE`, `SUNIONSTORE`, `SDIFFSTORE`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 3 | **Stream Compaction & Trimming** (`XTRIM` with `MINID` / `MAXLEN`) | 1 | 1 | K (evicted) | O(1) offset | O(K) radix | 1 | 2 | Strict win (K x) |
| 4 | **Hash Field Restructuring** (`HSET`, `HDEL`) | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 5 | **Hash-Slot Co-Location Tagging** (`{User123}:profile`) | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 6 | **Probabilistic Cardinality Counting** (`PFCOUNT`) | 1 | 1 | 16384 | 1 B (counter) | 16,384 B (HLL) | 1 | 2 | Strict win (16,384x) |
| 7 | **Probabilistic Membership & Frequency** (`BF.EXISTS` / `CMS.QUERY`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 8 | **Bitwise Cohort Analysis** (`BITOP`, `BITCOUNT`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 9 | **Continuous Metric Slicing** (`ZRANGEBYSCORE`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 10 | **Ephemeral Lifespan Inspection** (`TTL` / `PTTL`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 11 † | **Relational Equi-Join** (`INNER JOIN`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 12 † | **Anti-Semi-Join** (`NOT EXISTS`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 13 | **Correlated Subquery Expansion** (`CROSS JOIN LATERAL`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 14 | **Dynamic `PIVOT` & `UNPIVOT**` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 15 | **Array Unnesting** (`UNNEST`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 16 | **State Mutation** (`MERGE INTO` / Upsert) | 1 | 1 | 23 | O(1) slot | O(log N) tree | 1 | 2 | Strict win (23x) |
| 17 | **Dimensionality Reduction** (`SUM`, `COUNT`, `VARIANCE`, `KURTOSIS`) | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 18 † | **Multi-Dimensional Lattice** (`ROLLUP` / `CUBE`) | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 19 | **Window Ranking & Distribution** (`ROW_NUMBER`, `DENSE_RANK`, `NTILE`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 20 | **Positional Window Frames** (`LAG`, `LEAD`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 21 † | **Complex Event Processing** (`MATCH_RECOGNIZE`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 22 | **Partition + Clustering Key Specification** | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 23 | **Inline Collection Mutation** (`SET`, `LIST`, `MAP`) | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 24 | **Materialized View Inversion** | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 25 | **Clustering Range Slicing** | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 26 † | **Token Ring Boundary Scanning** (`token()` scan) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 27 | **Lightweight Transactions** (`IF` Paxos) | 1 RTT | 1 RTT | 4 RTT | O(1) cocycle | O(1) state | 1 | 2 | Strict win (4x RTT) |
| 28 | **Structural Reshaping** (`$project`, `$set`, `$unset`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 29 | **Array Unwinding** (`$unwind`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 30 † | **Document Relational Linking** (`$lookup`) | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 31 | **Root Promotion** (`$replaceRoot`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 32 | **Pipeline Aggregation** (`$group`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 33 | **Continuous Quantile Bucketing** (`$bucketAuto`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 34 † | **Multi-Faceted Routing** (`$facet`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 35 | **Document Window Fields** (`$setWindowFields`) | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 36 † | **Relationship Direction Inversion** | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 37 | **Dynamic Label Morphing** (`SET n:Processed`) | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 38 † | **Subgraph Projection** (`gds.graph.project`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 39 † | **Declarative Path Matching** (`MATCH`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 40 † | **Variable-Length Path Traversal** (`*1..k`) | 5 | 5 | 1024 | 93769 w (bitmask) | 1024 ptrs | 5 | 10 | Exponential win (204x) |
| 41 † | **Shortest Path Discovery** (Dijkstra / $A^*$) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 42 † | **Topological Centrality** (`PageRank`, `Betweenness`) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 43 | **Subtree Re-Parenting / Grafting** | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 44 † | **Subtree Pruning / Promotion** | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 45 † | **Transitive Closure Resolution** | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 46 | **Lowest Common Ancestor (LCA)** | 1 | 1 | 23 | O(1) slot | O(log N) tree | 1 | 2 | Strict win (23x) |
| 47 | **Hierarchical Value Rollup** | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 48 † | 01. SQLite: `WITH RECURSIVE` | 5 | 5 | 1024 | 93769 w (bitmask) | 1024 ptrs | 5 | 10 | Exponential win (204x) |
| 49 † | 01. SQLite: `json_tree` / `json_each` | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 50 † | 01. SQLite: `bm25()` via FTS5 | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 51 † | 02. DuckDB: Declarative `PIVOT` / `UNPIVOT` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 52 † | 02. DuckDB: Exact `ASOF JOIN` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 53 † | 02. DuckDB: `QUALIFY` Window Filtering | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 54 † | 02. DuckDB: List Comprehensions | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 55 † | 03. PostgreSQL: `ltree` Hierarchical Path Ops | 1 | 1 | 23 | O(1) slot | O(log N) tree | 1 | 2 | Strict win (23x) |
| 56 † | 03. PostgreSQL: `CROSS JOIN LATERAL` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 57 † | 03. PostgreSQL: `jsonb_to_recordset` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 58 † | 03. PostgreSQL: `&&` over `tstzrange` | 23 | 24 | 1023 | O(1) slice | O(K) copy | 23 | 46 | Strict win on slice |
| 59 † | 04. MariaDB: `COLUMN_CREATE` / `COLUMN_ADD` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 60 † | 04. MariaDB: `JSON_TABLE` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 61 † | 04. MariaDB: `FOR SYSTEM_TIME AS OF` | 1 | 1 | 23 | O(1) slot | O(log N) tree | 1 | 2 | Strict win (23x) |
| 62 † | 05. Redis: `LMOVE` | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 63 † | 05. Redis: `ZRANGEBYSCORE` | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 64 † | 05. Redis: `PFCOUNT` | 1 | 1 | 16384 | 1 B (counter) | 16,384 B (HLL) | 1 | 2 | Strict win (16,384x) |
| 65 † | 06. Valkey: Cluster Hash Slot Pinning (`{Slot}`) | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 66 † | 06. Valkey: `ZUNIONSTORE` with `WEIGHTS` | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 67 † | 06. Valkey: `XTRIM` | 1 | 1 | K (evicted) | O(1) offset | O(K) radix | 1 | 2 | Strict win (K x) |
| 68 † | 07. ScyllaDB: `token()` Ring Slicing | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 69 † | 07. ScyllaDB: `BATCH` Multi-Partition Mutation | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 70 † | 07. ScyllaDB: `IF` Lightweight Transaction (Paxos) | 1 RTT | 1 RTT | 4 RTT | O(1) cocycle | O(1) state | 1 | 2 | Strict win (4x RTT) |
| 71 † | 08. Neo4j: `MATCH (n)-[*1..5]->(m)` | 5 | 5 | 1024 | 93769 w (bitmask) | 1024 ptrs | 5 | 10 | Exponential win (204x) |
| 72 † | 08. Neo4j: `gds.pageRank` | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 73 † | 08. Neo4j: `SET n:Processed` | 1 | 1 | 1 | O(1) | O(1) | 1 | 2 | Tie (factor 1) |
| 74 † | 09. MongoDB: `$group` Pipeline Aggregation | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 75 † | 09. MongoDB: `$bucketAuto` Discretization | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 76 † | 09. MongoDB: `$graphLookup` | 11722 | 11722 | 6001215 | 750152 B (1-bit) | 48009720 B (u64 IDs) | 11722 | 23444 | Strict win (512x T, 64x S) |
| 77 † | 10. Kdb+: `aj` (As-Of Join) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 78 † | 10. Kdb+: `wj` (Window Join) | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 79 † | 10. Kdb+: `xbar` (Temporal Downsampling) | 375076 | 375076 | 375076 | 24004860 B | 24004860 B | 375076 | 750152 | Tie (factor 1) |
| 80 † | 10. Kdb+: Vector Swizzling & Slicing | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 81 † | 11. TimescaleDB: Hypertable Chunk Partitioning | 1 | 1 | 23 | O(1) slot | O(log N) tree | 1 | 2 | Strict win (23x) |
| 82 † | 11. TimescaleDB: `time_bucket_gapfill` | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 83 † | 11. TimescaleDB: Continuous Aggregates | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 84 † | 12. InfluxDB: `group()` Stream Re-Keying | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |
| 85 † | 12. InfluxDB: `aggregateWindow()` | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 86 † | 12. InfluxDB: `derivative()` / `difference()` | 375076 | 375076 | 6001215 | 24004860 B (f32 slab) | 48009720+ B (tuple) | 375076 | 750152 | Strict win (16x T) |
| 87 † | 13. QuestDB: `SAMPLE BY` | 375076 | 375076 | 375076 | 24004860 B | 24004860 B | 375076 | 750152 | Tie (factor 1) |
| 88 † | 13. QuestDB: `LATEST ON` | 1 | 1 | 23 | O(1) slot | O(log N) tree | 1 | 2 | Strict win (23x) |
| 89 † | 13. QuestDB: Designated Timestamp Partitioning | 1 | N | 6001215 | O(1) view / 64B desc | O(N) copy | 1 | 2 | Model bound (view=1) |

## 3. Hardware Bound Proofs

1. Modified Harvard lower bound: `stepCycles true true = 1` cycle per overlapped fetch + data access (`harvard_hardware_gap_closed`).
2. Von Neumann lower bound: `sharedStepCycles true true = 2` cycles per serialized fetch + data access (exact 2x ratio).
3. Distributed physics lower bounds: `f + 1` replicas for `f` faults, `k` RTTs for `k`-hop causal chain, majority quorum intersection `>= 1`.
