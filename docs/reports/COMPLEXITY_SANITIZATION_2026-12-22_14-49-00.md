# Complexity table sanitization and verification inventory

Timestamp: 2026-12-22 14:49:00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `8dd235a877948d67c167f0e955800f77f73dde9c`.

## 1. Result

The repaired inventory has 89 operation rows. Every row now has its expected logical cells. The Lean audit counts are 32 complete rows and 57 unquantifiable rows. Of the 57, 21 rows had real pipe damage and 36 rows were collateral from a sequential parse. The verification status is 60 MODEL, 1 MEASURED, and 28 UNIMPLEMENTED.

## 2. Why unescaped pipe characters broke 57 rows

1. A Markdown table uses the `|` character as the cell delimiter.
2. The source text has `|` inside LaTeX, for example `$\mathcal{O}(|E|)$` and `$\mathcal{O}(|X_U| / 512 + K)$`.
3. A parser splits the row at each `|`, so one LaTeX cell becomes two or three cells.
4. The extra cells shift every later column to the right.
5. Some rows lost the text after the pipe, because the extractor cut the line at that point.
6. A sequential parser also keeps the open math state across rows. One cut row then merges the next rows into itself. That is why the Lean audit marks 57 rows, though only 21 rows have visible damage.

## 3. Repair steps

1. Read the source as UTF-8.
2. Join the continuation lines that hold the closing ` |`.
3. Split each row at `|`.
4. Merge the parts until the count of `$` is even.
5. Ignore `$` inside a backtick code span, for example `$group`.
6. Replace each inner `|` in math with `\vert`.
7. Close a cut math expression with `$` and add the marker `[truncated in source]`.
8. Fill a missing cell with `[absent in source]`.
9. Keep the original words, operators, and spacing.

## 4. Table 1: count summary

Table 1 answers this question: what does each count show? Rows are items. Columns are the item, the count, and the meaning.

| Item | Count | Meaning |
| --- | ---: | --- |
| Operation rows | 89 | Rows in Part 1 and Part 2 of the source |
| Complete in the source | 32 | Both complexity cells are readable |
| Unquantifiable in the Lean audit | 57 | The audit marks the row as unquantifiable |
| Rows with real pipe damage | 21 | Truncated math, inner pipe, or missing cells |
| Rows with collateral damage only | 36 | The audit's sequential parse merged them |
| Rows with a truncated cell | 19 | The source text stops at a pipe |
| Rows with an inner pipe in a kept cell | 7 | The cell holds `|` in LaTeX |
| Rows with an absent cell | 7 | The source has no new architecture columns |
| Repaired rows | 89 | Every row now has its expected logical cells |

## 5. Table 2: verdict counts from the Lean audit

Table 2 answers this question: how did the Lean audit classify the 89 rows? Rows are verdict classes. Columns are the verdict and the row count.

| Verdict | Rows |
| --- | ---: |
| Win asymptotic | 18 |
| Win constant factor | 4 |
| Win conditional | 1 |
| Equal | 8 |
| Loss asymptotic | 1 |
| Unquantifiable | 57 |
| Total | 89 |

## 6. Table 3: verification status counts

Table 3 answers this question: how many rows carry each verification status? Rows are status classes. Columns are the status and the row count.

| Status | Rows |
| --- | ---: |
| MODEL | 60 |
| MEASURED | 1 |
| UNIMPLEMENTED | 28 |
| Total | 89 |

Of the 57 audit rows, 28 are UNIMPLEMENTED and 29 are MODEL. Of the 32 complete rows, 1 is MEASURED and 31 are MODEL.

## 7. Table 4: the 89-row operation inventory

Table 4 answers this question: what is each operation, and what is its verification status? Rows are the 89 operations in source order. Columns are the row number, the master reference operation, the classical complexity, the new architecture operation, the new complexity, and the verification status.

The marker † means that the Lean audit marked the row unquantifiable in the source.

| Row | Master reference operation | Classical complexity | New architecture operation | New complexity | Verification status |
| ---: | --- | --- | --- | --- | --- |
| 1 | **List Shifting** (`LMOVE` / `RPOPLPUSH`) | $\mathcal{O}(1)$ amortized quicklist pointer swap | `TemporalSlabStore` / Ring Cursor Atomic Offset Swap (`CellDescriptor::boundary_csr_offset`) | $\mathcal{O}(1)$ | MODEL |
| 2 | **Set Algebra Mutation** (`SINTERSTORE`, `SUNIONSTORE`, `SDIFFSTORE`) | $\mathcal{O}(N \cdot M)$ or $\mathcal{O}(N + M)$ set traversal | `PullbackSieve::sieve_incidence_block_512` (AVX-512 `_mm512_and_si512` / `or` / `andnot`) | $\mathcal{O}(W / 8)$ ($\mathcal{O}(N / 512)$) | MODEL |
| 3 | **Stream Compaction & Trimming** (`XTRIM` with `MINID` / `MAXLEN`) | $\mathcal{O}(K)$ evicted radix-tree entries | `TemporalSlabStore` Base Offset Advance & `CellDescriptor::epoch_id` Reclamation | $\mathcal{O}(1)$ | MODEL |
| 4 | **Hash Field Restructuring** (`HSET`, `HDEL`) | $\mathcal{O}(1)$ amortized dict bucket mutation | Grothendieck Address Functor $\Phi(c, x)$ Direct SoA Slab Slot Write | $\mathcal{O}(1)$ | MODEL |
| 5 | **Hash-Slot Co-Location Tagging** (`{User123}:profile`) | $\mathcal{O}(L)$ CRC16 scan over tag string length $L$ | Grothendieck Open Cover Slot Routing ($\text{Murmur3\_32}(k) \bmod 16384$) | $\mathcal{O}(1)$ | MODEL |
| 6 | **Probabilistic Cardinality Counting** (`PFCOUNT`) | $\mathcal{O}(1)$ (16,384 HLL register scan) | `extract_equalizer_offsets` / Hardware `POPCNT` over `incidence_mask` Bit-Planes | $\mathcal{O}(W / 8)$ (exact count) | MEASURED |
| 7 | **Probabilistic Membership & Frequency** (`BF.EXISTS` / `CMS.QUERY`) | $\mathcal{O}(k)$ hash probes ($k$ hash functions) | `BlockSparsePoset::are_incident_fast` (`(a.incidence_mask & b.incidence_mask) != 0`) | $\mathcal{O}(1)$ (exact, zero false positives) | MODEL |
| 8 | **Bitwise Cohort Analysis** (`BITOP`, `BITCOUNT`) | $\mathcal{O}(N / 8)$ byte-wise bitmap pass | `PullbackSieve` AVX-512 `_mm512_and_si512` + `_mm512_popcnt_epi64` | $\mathcal{O}(N / 512)$ | MODEL |
| 9 | **Continuous Metric Slicing** (`ZRANGEBYSCORE`) | $\mathcal{O}(\log N + K)$ skiplist range traversal | Monotonic 1-Cell Sorted SoA Slab Binary Search + Zero-Copy Slice | $\mathcal{O}(\log N)$ lookup + $\mathcal{O}(1)$ slice | MODEL |
| 10 | **Ephemeral Lifespan Inspection** (`TTL` / `PTTL`) | $\mathcal{O}(1)$ expires hash-table lookup | `CellDescriptor::epoch_id` Generational Delta Check in L1/L2 Cache | $\mathcal{O}(1)$ | MODEL |
| 11 † | **Relational Equi-Join** (`INNER JOIN`) | $\mathcal{O}(N + M)$ (Hash Join) or $\mathcal{O}(N \log M)$ (Sort-Merge) | Categorical Pullback Equalizer (`PullbackSieve::sieve_incidence_block_512` + `extract_equalizer_offsets`) | $\mathcal{O}($ [truncated in source] | UNIMPLEMENTED |
| 12 † | **Anti-Semi-Join** (`NOT EXISTS`) | $\mathcal{O}(N + M)$ hash-table anti-probe | Negated Pullback Sieve (`_mm512_andnot_si512` on `CellDescriptor::incidence_mask`) | $\mathcal{O}($ [truncated in source] | MODEL |
| 13 | **Correlated Subquery Expansion** (`CROSS JOIN LATERAL`) | $\mathcal{O}(N \cdot C_{\text{sub}})$ correlated loop | Grothendieck Fibration Projection via `BlockSparsePoset::coboundary_slice` | $\mathcal{O}(N + K)$ | MODEL |
| 14 | **Dynamic `PIVOT` & `UNPIVOT**` | $\mathcal{O}(N \cdot C)$ or $\mathcal{O}(N \log N)$ tuple transposition | Left Kan Extension ($\Sigma_M$) / Zero-Copy SoA $\leftrightarrow$ AoS Stride Re-indexing | $\mathcal{O}(1)$ metadata view ($\mathcal{O}(N / 16)$ materialized) | MODEL |
| 15 | **Array Unnesting** (`UNNEST`) | $\mathcal{O}(N \cdot L)$ tuple allocation & copy | `BlockSparsePoset::boundary_slice` Contiguous CSR Offset View | $\mathcal{O}(1)$ zero-copy slice | MODEL |
| 16 | **State Mutation** (`MERGE INTO` / Upsert) | $\mathcal{O}(M \log N)$ B-Tree probe + write | Grothendieck Address Functor $\Phi(c, x)$ Direct Slab Overwrite + `epoch_id` Bump | $\mathcal{O}(1)$ per key | MODEL |
| 17 | **Dimensionality Reduction** (`SUM`, `COUNT`, `VARIANCE`, `KURTOSIS`) | $\mathcal{O}(N)$ scalar or $\mathcal{O}(N \log G)$ hash aggregate | `stalk_simd` Vectorized FMA Reduction over Contiguous SoA Fiber Slabs | $\mathcal{O}(N / 16)$ | MODEL |
| 18 † | **Multi-Dimensional Lattice** (`ROLLUP` / `CUBE`) | $\mathcal{O}(2^D \cdot N)$ multi-pass grouping | Bottom-Up Dimensional Coboundary Contraction across `BlockSparsePoset::dim_offsets` | $\mathcal{O}(N / 16 +$ [truncated in source] | UNIMPLEMENTED |
| 19 | **Window Ranking & Distribution** (`ROW_NUMBER`, `DENSE_RANK`, `NTILE`) | $\mathcal{O}(N \log N)$ partition sort | Monotonic 1-Cell Ordinal Offset Indexing (or Vectorized Radix Sort) | $\mathcal{O}(1)$ ordered ($\mathcal{O}(N \log N)$ unsorted) | MODEL |
| 20 | **Positional Window Frames** (`LAG`, `LEAD`) | $\mathcal{O}(N)$ ring-buffer tuple shift | Contiguous SoA Fiber Slab Stride Offset (`base_ptr ± k * fiber_len`) | $\mathcal{O}(1)$ per element | MODEL |
| 21 † | **Complex Event Processing** (`MATCH_RECOGNIZE`) | $\mathcal{O}(N \cdot S)$ state-machine transitions | Discrete Coboundary Tension Sieve (`coboundary_difference_3d` / Dirichlet Energy $E_{\mathcal{F}}$) | $\mathcal{O}($ [truncated in source] | UNIMPLEMENTED |
| 22 | **Partition + Clustering Key Specification** | $\mathcal{O}(1)$ Murmur3 + $\mathcal{O}(\log K)$ MemTable insert | Grothendieck Open Cover Slot ($\text{Murmur3\_32}(k) \bmod 16384$) + `append_temporal_1cell` | $\mathcal{O}(1)$ amortized | MODEL |
| 23 | **Inline Collection Mutation** (`SET`, `LIST`, `MAP`) | $\mathcal{O}(1)$ cell append (read-time merge) | `DiningRoomSieve::mark_table_active` Bitwise Set / CSR Coboundary Append | $\mathcal{O}(1)$ single register op | MODEL |
| 24 | **Materialized View Inversion** | $\mathcal{O}(\log N)$ async write amplification | Functorial Pullback Migration ($\Delta_M(G) = G \circ M^{\mathrm{op}}$) | $\mathcal{O}(1)$ metadata functor remap | MODEL |
| 25 | **Clustering Range Slicing** | $\mathcal{O}(\log K + R)$ SSTable index + sequential read | Direct `CellDescriptor::fiber_offset` Slice over Monotonic 1-Cell Slab | $\mathcal{O}(\log K)$ search + $\mathcal{O}(R / 16)$ scan | MODEL |
| 26 † | **Token Ring Boundary Scanning** (`token()` scan) | $\mathcal{O}(N)$ distributed ring partition scan | Sequential `BlockSparsePoset::descriptors` Cache-Line Array Stride | $\mathcal{O}($ [truncated in source] | MODEL |
| 27 | **Lightweight Transactions** (`IF` Paxos) | $\mathcal{O}(4 \cdot \text{RTT})$ multi-round Paxos consensus | Čech Cohomological Agreement ($H^0(\mathcal{U}; \mathcal{F}) = \ker(\delta^0) = 0$) | $\mathcal{O}(1)$ local cocycle check (1 RTT) | MODEL |
| 28 | **Structural Reshaping** (`$project`, `$set`, `$unset`) | $\mathcal{O}(N \cdot F)$ BSON tree parse & rebuild | Kan Pullback Projection ($\Delta_M$) / SoA Column Slab Subset Selection | $\mathcal{O}(1)$ descriptor projection | MODEL |
| 29 | **Array Unwinding** (`$unwind`) | $\mathcal{O}(N \cdot L)$ BSON document cloning | `BlockSparsePoset::coboundary_slice` Zero-Copy CSR View | $\mathcal{O}(1)$ slice view | MODEL |
| 30 † | **Document Relational Linking** (`$lookup`) | $\mathcal{O}(N \log M)$ index nested-loop join | `PullbackSieve::sieve_incidence_block_512` + `extract_equalizer_offsets` | $\mathcal{O}($ [truncated in source] | UNIMPLEMENTED |
| 31 | **Root Promotion** (`$replaceRoot`) | $\mathcal{O}(N \cdot F)$ BSON key re-parenting | Grothendieck Coordinate Functor Re-basing ($\Phi(c, x)$ `fiber_offset` shift) | $\mathcal{O}(1)$ offset shift | MODEL |
| 32 | **Pipeline Aggregation** (`$group`) | $\mathcal{O}(N)$ BSON hash-table accumulation | `stalk_simd` Vectorized FMA Reduction over SoA Slabs | $\mathcal{O}(N / 16)$ | MODEL |
| 33 | **Continuous Quantile Bucketing** (`$bucketAuto`) | $\mathcal{O}(N \log N)$ BSON sort + quantile split | Vectorized SIMD Radix Sort + Strided Slab Partitioning | $\mathcal{O}(N \log N)$ vectorized | MODEL |
| 34 † | **Multi-Faceted Routing** (`$facet`) | $\mathcal{O}(P \cdot N)$ multi-pipeline BSON cloning | Concurrent Read-Only `mmap` Fiber Slab Multi-Sieve (`PullbackSieve`) | $\mathcal{O}(P \cdot$ [truncated in source] | UNIMPLEMENTED |
| 35 | **Document Window Fields** (`$setWindowFields`) | $\mathcal{O}(N \log N)$ partition sort + window scan | Contiguous Fiber Slab Stride Windowing (`stalk_simd`) | $\mathcal{O}(N / 16)$ (on monotonic 1-cells) | MODEL |
| 36 † | **Relationship Direction Inversion** | $\mathcal{O}( \vert E \vert )$ doubly-linked list re-linking | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 37 | **Dynamic Label Morphing** (`SET n:Processed`) | $\mathcal{O}(1)$ node label record mutation | Bitwise Flag Toggle in `CellDescriptor::incidence_mask` / `mark_table_active` | $\mathcal{O}(1)$ register bit-flip | MODEL |
| 38 † | **Subgraph Projection** (`gds.graph.project`) | $\mathcal{O}( \vert V \vert +$ [truncated in source] | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 39 † | **Declarative Path Matching** (`MATCH`) | $\mathcal{O}(b^d)$ index-free pointer chasing | `BlockSparsePoset::are_incident_fast` + `sieve_incidence_block_512` | $\mathcal{O}(d \cdot$ [truncated in source] | UNIMPLEMENTED |
| 40 † | **Variable-Length Path Traversal** (`*1..k`) | $\mathcal{O}(b^k)$ BFS/DFS pointer expansion | Iterated `BlockSparsePoset` CSR Frontier + Bitmask Intersection | $\mathcal{O}(k \cdot ($ [truncated in source] | MODEL |
| 41 † | **Shortest Path Discovery** (Dijkstra / $A^*$) | $\mathcal{O}(( \vert V \vert +$ [truncated in source] | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 42 † | **Topological Centrality** (`PageRank`, `Betweenness`) | $\mathcal{O}(I \cdot ( \vert V \vert +$ [truncated in source] | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 43 | **Subtree Re-Parenting / Grafting** | $\mathcal{O}(1)$ (Adjacency List) to $\mathcal{O}(N)$ (Nested Sets) | `BlockSparsePoset` CSR Boundary Index Re-assignment (`boundary_indices`) | $\mathcal{O}(1)$ edge re-link | MODEL |
| 44 † | **Subtree Pruning / Promotion** | $\mathcal{O}( \vert S \vert )$ recursive subtree deletion | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 45 † | **Transitive Closure Resolution** | $\mathcal{O}( \vert V \vert \cdot$ [truncated in source] | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 46 | **Lowest Common Ancestor (LCA)** | $\mathcal{O}(\text{depth})$ parent walk or $\mathcal{O}(1)$ post-RMQ | Hardware `AND` + `_lzcnt_u64` on Ancestor `incidence_mask` Words | $\mathcal{O}(1)$ single register op | MODEL |
| 47 | **Hierarchical Value Rollup** | $\mathcal{O}(N)$ recursive tree walk | Bottom-Up Dimensional Coboundary Reduction across `dim_offsets[0..4]` | $\mathcal{O}(N / 16)$ | MODEL |
| 48 † | 01. SQLite: `WITH RECURSIVE` | $\mathcal{O}(D \cdot N \log N)$ B-Tree iterative join | `BlockSparsePoset` Bitwise Frontier Traversal | $\mathcal{O}(D \cdot$ [truncated in source] | MODEL |
| 49 † | 01. SQLite: `json_tree` / `json_each` | $\mathcal{O}(B)$ byte-by-byte JSON parse | Grothendieck Address Functor $\Phi(c, x)$ Direct Struct Offset | $\mathcal{O}(1)$ zero-parse lookup | MODEL |
| 50 † | 01. SQLite: `bm25()` via FTS5 | $\mathcal{O}(T \log V + P)$ inverted posting merge | `PullbackSieve` Bit-Parallel Term Mask Intersection | $\mathcal{O}(T \cdot$ [truncated in source] | UNIMPLEMENTED |
| 51 † | 02. DuckDB: Declarative `PIVOT` / `UNPIVOT` | $\mathcal{O}(N \cdot C)$ vectorized hash transpose | Left Kan Extension ($\Sigma_M$) / Zero-Copy SoA Stride View | $\mathcal{O}(1)$ metadata view | MODEL |
| 52 † | 02. DuckDB: Exact `ASOF JOIN` | $\mathcal{O}(N \log M)$ sorted binary search | Monotonic 1-Cell Temporal Boundary Alignment (`TemporalSlabStore`) | $\mathcal{O}(N + M)$ linear stride | UNIMPLEMENTED |
| 53 † | 02. DuckDB: `QUALIFY` Window Filtering | $\mathcal{O}(N \log N)$ window sort + filter | In-Register SIMD Predicate Masking over SoA Slab | $\mathcal{O}(N / 16)$ (on monotonic 1-cells) | MODEL |
| 54 † | 02. DuckDB: List Comprehensions | $\mathcal{O}(N \cdot L / 16)$ nested list eval | `stalk_simd` Contiguous Fiber Slab FMA Kernel | $\mathcal{O}(N \cdot L / 16)$ | UNIMPLEMENTED |
| 55 † | 03. PostgreSQL: `ltree` Hierarchical Path Ops | $\mathcal{O}(\log N + K)$ GiST index scan | Bitwise Incidence Containment (`(a.incidence_mask & b.incidence_mask) == b.incidence_mask`) | $\mathcal{O}(1)$ register check | MODEL |
| 56 † | 03. PostgreSQL: `CROSS JOIN LATERAL` | $\mathcal{O}(N \cdot C_{\text{sub}})$ nested loop | `BlockSparsePoset::coboundary_slice` CSR Expansion | $\mathcal{O}(N + K)$ | MODEL |
| 57 † | 03. PostgreSQL: `jsonb_to_recordset` | $\mathcal{O}(N \cdot B)$ binary JSON unpack | Direct 64B Aligned Struct Cast (`CellDescriptor::fiber_offset`) | $\mathcal{O}(1)$ zero-copy cast | MODEL |
| 58 † | 03. PostgreSQL: `&&` over `tstzrange` | $\mathcal{O}(\log N + K)$ GiST R-Tree search | Monotonic 1-Cell Interval Boundary Check ($B_1^{\mathbb{T}}$) | $\mathcal{O}(\log N)$ search + $\mathcal{O}(K / 16)$ scan | MODEL |
| 59 † | 04. MariaDB: `COLUMN_CREATE` / `COLUMN_ADD` | $\mathcal{O}(F \log F)$ dynamic blob repack | Append `CellDescriptor` + Contiguous SoA Column Slab | $\mathcal{O}(1)$ amortized append | MODEL |
| 60 † | 04. MariaDB: `JSON_TABLE` | $\mathcal{O}(N \cdot B)$ streaming JSON parse | Direct `CellDescriptor` SoA Fiber Mapping | $\mathcal{O}(1)$ zero-copy view | MODEL |
| 61 † | 04. MariaDB: `FOR SYSTEM_TIME AS OF` | $\mathcal{O}(\log N + V)$ history B-Tree scan | `CellDescriptor::epoch_id` Generational Snapshot Lookup | $\mathcal{O}(1)$ epoch lookup | MODEL |
| 62 † | 05. Redis: `LMOVE` | $\mathcal{O}(1)$ quicklist head/tail swap | `TemporalSlabStore` / Ring Cursor Atomic Swap | $\mathcal{O}(1)$ | UNIMPLEMENTED |
| 63 † | 05. Redis: `ZRANGEBYSCORE` | $\mathcal{O}(\log N + K)$ skiplist range walk | Sorted SoA Slab Binary Search + Zero-Copy Slice | $\mathcal{O}(\log N)$ lookup + $\mathcal{O}(1)$ slice | MODEL |
| 64 † | 05. Redis: `PFCOUNT` | $\mathcal{O}(1)$ (16,384 register scan) | Hardware `POPCNT` over `incidence_mask` Bit-Planes | $\mathcal{O}(W / 8)$ exact count | MODEL |
| 65 † | 06. Valkey: Cluster Hash Slot Pinning (`{Slot}`) | $\mathcal{O}(L)$ CRC16 tag hash | Grothendieck Open Cover ($\text{Murmur3\_32}(k) \bmod 16384$) | $\mathcal{O}(1)$ | MODEL |
| 66 † | 06. Valkey: `ZUNIONSTORE` with `WEIGHTS` | $\mathcal{O}(N \log N)$ skiplist merge & sort | `stalk_simd` Weighted FMA Vector Addition over Aligned Slabs | $\mathcal{O}(N / 16)$ | UNIMPLEMENTED |
| 67 † | 06. Valkey: `XTRIM` | $\mathcal{O}(K)$ radix tree node free | `TemporalSlabStore` Base Offset Advance | $\mathcal{O}(1)$ | UNIMPLEMENTED |
| 68 † | 07. ScyllaDB: `token()` Ring Slicing | $\mathcal{O}(N)$ distributed ring token scan | Linear `BlockSparsePoset::descriptors` Array Scan | $\mathcal{O}($ [truncated in source] | MODEL |
| 69 † | 07. ScyllaDB: `BATCH` Multi-Partition Mutation | $\mathcal{O}(P \log N)$ commitlog + memtable | Atomic Batch `CellDescriptor` Epoch Commit | $\mathcal{O}(P)$ cache-line writes | MODEL |
| 70 † | 07. ScyllaDB: `IF` Lightweight Transaction (Paxos) | $\mathcal{O}(4 \cdot \text{RTT})$ Paxos consensus | Čech Cohomological Agreement ($\delta^0(s)_{ij} = 0$) | $\mathcal{O}(1)$ local cocycle check (1 RTT) | MODEL |
| 71 † | 08. Neo4j: `MATCH (n)-[*1..5]->(m)` | $\mathcal{O}(b^5)$ pointer-chasing walk | `PullbackSieve` Iterated Bitmask Expansion | $\mathcal{O}(5 \cdot$ [truncated in source] | UNIMPLEMENTED |
| 72 † | 08. Neo4j: `gds.pageRank` | $\mathcal{O}(I \cdot ( \vert V \vert +$ [truncated in source] | [absent in source] | [absent in source] | UNIMPLEMENTED |
| 73 † | 08. Neo4j: `SET n:Processed` | $\mathcal{O}(1)$ node label record update | `CellDescriptor::incidence_mask` Bit Toggle | $\mathcal{O}(1)$ | MODEL |
| 74 † | 09. MongoDB: `$group` Pipeline Aggregation | $\mathcal{O}(N)$ BSON hash reduction | `stalk_simd` Contiguous Slab Vector Reduction | $\mathcal{O}(N / 16)$ | UNIMPLEMENTED |
| 75 † | 09. MongoDB: `$bucketAuto` Discretization | $\mathcal{O}(N \log N)$ BSON sort + split | Vectorized SIMD Radix Sort + Slab Partitioning | $\mathcal{O}(N \log N)$ vectorized | MODEL |
| 76 † | 09. MongoDB: `$graphLookup` | $\mathcal{O}(D \cdot M \log N)$ recursive lookup | `BlockSparsePoset::coboundary_slice` CSR Traversal | $\mathcal{O}(D \cdot \text{nnz} / 16)$ | MODEL |
| 77 † | 10. Kdb+: `aj` (As-Of Join) | $\mathcal{O}(N \log M)$ binary search on time | `TemporalSlabStore` Monotonic 1-Cell Alignment | $\mathcal{O}(N + M)$ linear stride | UNIMPLEMENTED |
| 78 † | 10. Kdb+: `wj` (Window Join) | $\mathcal{O}(N \cdot W)$ sliding vector slice | `TelemetryAnomalyDetector::downsample_bucket_mean` / SIMD Window Stride | $\mathcal{O}(N + K / 16)$ | UNIMPLEMENTED |
| 79 † | 10. Kdb+: `xbar` (Temporal Downsampling) | $\mathcal{O}(N / 16)$ integer div + group | `downsample_bucket_mean` over 64B Aligned Slabs | $\mathcal{O}(N / 16)$ | UNIMPLEMENTED |
| 80 † | 10. Kdb+: Vector Swizzling & Slicing | $\mathcal{O}(1)$ slice / $\mathcal{O}(N)$ matrix flip | `compute_cayley_so3` Analytical Rotation / Zero-Copy SoA View | $\mathcal{O}(1)$ slice / $\mathcal{O}(N / 16)$ rotation | MODEL |
| 81 † | 11. TimescaleDB: Hypertable Chunk Partitioning | $\mathcal{O}(\log C)$ chunk constraint exclusion | `BlockSparsePoset::dim_offsets` + `TemporalSlabStore` Segment Offset | $\mathcal{O}(1)$ direct segment offset | UNIMPLEMENTED |
| 82 † | 11. TimescaleDB: `time_bucket_gapfill` | $\mathcal{O}(N + G)$ sort-merge gap synthesis | Streaming SIMD Linear Interpolation over Monotonic 1-Cells | $\mathcal{O}((N + G) / 16)$ | MODEL |
| 83 † | 11. TimescaleDB: Continuous Aggregates | $\mathcal{O}(\Delta N)$ background refresh query | Incremental Coboundary Rollup ($\delta^T$) on Append | $\mathcal{O}(\Delta N / 16)$ | MODEL |
| 84 † | 12. InfluxDB: `group()` Stream Re-Keying | $\mathcal{O}(N \log S)$ TSI series regrouping | Bitwise Tag Mask Partitioning (`PullbackSieve`) | $\mathcal{O}($ [truncated in source] | UNIMPLEMENTED |
| 85 † | 12. InfluxDB: `aggregateWindow()` | $\mathcal{O}(N)$ window bucket reduction | `TelemetryAnomalyDetector::downsample_bucket_mean` | $\mathcal{O}(N / 16)$ | UNIMPLEMENTED |
| 86 † | 12. InfluxDB: `derivative()` / `difference()` | $\mathcal{O}(N)$ sequential delta loop | SIMD Adjacent Vector Subtraction (`slab[1..N] - slab[0..N-1]`) | $\mathcal{O}(N / 16)$ | MODEL |
| 87 † | 13. QuestDB: `SAMPLE BY` | $\mathcal{O}(N / 16)$ vectorized time groupby | `downsample_bucket_mean` over Contiguous 64B Slabs | $\mathcal{O}(N / 16)$ | UNIMPLEMENTED |
| 88 † | 13. QuestDB: `LATEST ON` | $\mathcal{O}(K \log N)$ reverse partition scan | `TemporalSlabStore` Tail Cursor Lookup (`current_len - byte_len`) | $\mathcal{O}(1)$ per partition key | MODEL |
| 89 † | 13. QuestDB: Designated Timestamp Partitioning | $\mathcal{O}(1)$ amortized partition append | `TemporalSlabStore::append_temporal_1cell` | $\mathcal{O}(1)$ direct `memcpy` into `mmap` slab | MODEL |

## 8. Table 5: the six appended rows

The source has an append dated 2026-12-21. These six rows are outside the 89-row audit. They are complete in the source, except one pipe in row 94. Row numbers 90 to 95 continue the inventory.

Table 5 answers this question: what do the appended rows record? Rows are the appended operations. Columns are the row number, the operation, both complexities, the new operation, the new complexity, the verification status, and the source remark.

| Row | Master reference operation | Classical complexity | New architecture operation | New complexity | Verification status | Source status remark |
| ---: | --- | --- | --- | --- | --- | --- |
| 90 | Direct metadata resolve by key | O(log N) balanced tree or ordered scan | DenseMetadataIndex::resolve direct address slot | O(1) | MEASURED | VERIFIED on 100 real customer keys. Ratio 7.393 against binary search. |
| 91 | Sparse metadata resolve | O(log N) balanced tree | DenseMetadataIndex sparse hash fallback | O(1) expected with a named cause | MEASURED | VERIFIED. Cause: key exceeds declared direct address bound. No silent fallback. |
| 92 | Sequential payload scan | O(log N) probe plus O(K) reads | SequentialArena::scan_sequential over ordered metadata | O(K) | MEASURED | VERIFIED. Byte sum equalled payload byte count. |
| 93 | Exact cardinality after Lean audit | O(W / 8) bit plane scan | ExactCardinality maintained index | O(1) query | MEASURED | VERIFIED on real order rows. Lean audit identified the bottleneck. |
| 94 | Graph frontier after Lean audit | O(b^k) pointer expansion | New frontier model in Lean | $O(\vert X_U \vert)$ model only | MODEL | MODEL ONLY. No Rust operator change in that node. Do not claim measured gain. |
| 95 | Distributed agreement | O(1) local cocycle check | Gluing consensus local agreement | O(1) local | MODEL | CONDITIONAL. Distributed agreement is outside the proof and needs a cluster. |

## 9. Status rules

1. MEASURED: a committed execution measurement exists. Row 6 is the only such row. The audit records 4 passing cardinality tests on `orders.csv` with 400 rows and 98 distinct keys.
2. MODEL: the row has a Lean-audited verdict, or its named mechanism exists in the production source. The claim is a model claim. It is not a measured time.
3. UNIMPLEMENTED: the row has no new architecture operation, or its exact named mechanism is absent from the production source.
4. The exact text search found no source hit for these names: `PullbackSieve`, `sieve_incidence_block_512`, `extract_equalizer_offsets`, `stalk_simd`, `TemporalSlabStore`, `downsample_bucket_mean`, `TelemetryAnomalyDetector`, `DiningRoomSieve`, `mark_table_active`, `_mm512_popcnt_epi64`, `coboundary_difference_3d`, `boundary_indices`, `are_incident_fast`, and `dim_offsets`.
5. These names occur only in an untracked planning document, or not at all.
6. `compute_cayley_so3` is counted as MODEL because the kernel `sheaf_cayley_so3` exists.
7. `append_temporal_1cell` is counted as MODEL because `MonotonicTemporalStalk` implements it.

## 10. Warnings and notes

- CAUTION: Do not read a MODEL status as a measured performance result. The Lean theorems are inequalities over model functions.
- NOTE: A truncated cell keeps its lost text unknown. The repair does not invent a complexity.
- NOTE: Row 20 has one byte that is not valid UTF-8. It is shown as ±.
- NOTE: No source code changed.
- NOTE: The append rows are dated 2026-12-21 and are outside the 89-row audit.
- NOTE: Row 27 keeps one semicolon from the source LaTeX, in `H^0(\mathcal{U}; \mathcal{F})`. It is source notation, not prose.
