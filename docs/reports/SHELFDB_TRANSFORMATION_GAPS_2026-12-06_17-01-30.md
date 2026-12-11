# ShelfDB Transformation Gaps

Timestamp: 2026-12-06_17-01-30 (2026-12-06 17:01:30 +05:30)
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: a35244e417e43a317f1f545bf107f23c221af362

This document answers one question. Which data transformations from
`database_operations_master_reference.md` cannot ShelfDB do with its existing
Topological Query Language (TQL) grammar and its Binary Cellular Sheaf Format
(BCSF) storage.

The answer is short. 58 transformations are a gap. Each row names the cause and
the layer that blocks it. The code plan is in
`docs/design/SHELFDB_TRANSFORMATION_GAP_IMPLEMENTATION_PLAN_2026-12-06_17-01-30.md`.

A gap means no combination of existing productions computes the result. A
rewrite that the active parser rejects does not count as a substitute.

Correction. `docs/reports/SHELFDB_ARCHITECTURE_CORRECTIONS_2026-12-06_17-53-56.md` corrects
seven claims. The rows G12, G16, G19, G22, G50, and G57 in Table 2 carry the
corrected cause text. No count in Table 3 changes.

---

## 1. Gap classes

Table 1 answers which layer blocks each class of gap. Each row is one layer.
Each column is the layer and its meaning.

| Layer | Meaning |
|---|---|
| Grammar | The parser has no production for the operation |
| Executor | The parser accepts a related form, but the engine has no operator |
| Storage | The BCSF layout has no field for the data |
| Structure | The cell complex is two-level, so the traversal cannot exist |
| Out of scope | The operation needs a distributed deployment, not a query |

A gap can have more than one layer. The table names the first blocking layer.

---

## 2. The 58 gaps

Table 2 answers the cause of each gap. Each row is one transformation. Each
column is a property of that transformation.

- "BCSF data" says whether the stored format holds the data the operation needs.
- "Layer" is the first blocking layer from Table 1.

| # | Transformation | Source engines | Cause | BCSF data | Layer |
|---|---|---|---|---|---|
| G01 | `ORDER BY` any field | SQL, MQL, Kdb+ | Executor emits insertion order only | Yes | Executor |
| G02 | `LIMIT` and `OFFSET` | SQL, Cypher | Executor has no row window | Yes | Executor |
| G03 | Top-N (sort plus limit) | SQL, Redis | Composite of G01 and G02 | Yes | Executor |
| G04 | `HAVING` on an aggregate value | SQL | Executor has no post-fold filter | Yes | Executor |
| G05 | `QUALIFY` (post-window filter) | DuckDB | No window operator and no post-window filter | Yes | Executor |
| G06 | `COUNT(DISTINCT)` | SQL, MQL | Aggregate state has no set | Yes | Executor |
| G07 | HyperLogLog cardinality (`PFADD`, `PFCOUNT`) | Redis, Valkey | No sketch state and no approximate count | No | Storage |
| G08 | Substring `LIKE` and regex | SQL, MariaDB | No string predicate function | Yes | Executor |
| G09 | Field-to-field compare (`a == b`) | SQL, MQL | AST comparison right side is a literal | Yes | Grammar |
| G10 | Arithmetic in `WHERE` or `EMIT` | SQL, Kdb+ | AST has no arithmetic node | Yes | Grammar |
| G11 | On-the-fly time bucket (`xbar`, `DATE_BIN`) | Kdb+, InfluxDB | Needs arithmetic `t / step` | Yes | Grammar |
| G12 | `IS NULL` and `IS NOT NULL` | SQL, MQL `$exists` | `ast::Lit` has no null and `values()` requires every declared field. `Value::Null` and `IsNull` already exist in the evaluator. | Yes | Grammar |
| G13 | Subquery, semi-join, anti-join | SQL | Program allows one `MATCH` | Yes | Executor |
| G14 | Cross-type `UNION`, `INTERSECT`, `EXCEPT` | SQL | Program allows one `MATCH` | Yes | Executor |
| G15 | Multi-table `FROM`, cross join, `CROSS JOIN LATERAL` | SQL | One hypercell binds one type and its faces | Yes | Structure |
| G16 | Recursive CTE, `CONNECT BY`, transitive closure | SQLite, MariaDB, PostgreSQL | The TQL executor `Local::load` requires `dim == 0` for every boundary face. The poset and incidence layer supports graded composites and virtual codim-1 faces. | Partial | Structure |
| G17 | Variable-length path (`*1..N`) | Cypher, GQL | No path expansion over incidence | Partial | Structure |
| G18 | Shortest path | Cypher, GQL | No path search | Partial | Structure |
| G19 | Lowest common ancestor | Tree SQL | No ancestor path intersection in TQL. `sheaf-vcs/src/lca.rs` is logical collision avoidance and is not an ancestor operator. | Partial | Structure |
| G20 | Depth, leaf, branching evaluation | Tree SQL, `ltree` | No recursive depth walk | Partial | Structure |
| G21 | Hierarchical rollup | Tree SQL, `CUBE` | No recursive rollup | Partial | Structure |
| G22 | Acyclicity and invariant validation | Tree SQL | No cycle predicate is wired to the query surface. `components::betti_zero` gives H0 components and `h1.rs` reports a cycle obstruction. | Partial | Executor |
| G23 | PageRank and betweenness | Neo4j GDS | No iterative centrality operator | Partial | Executor |
| G24 | Community detection (Louvain, label propagation) | Neo4j GDS | No clustering operator | Partial | Executor |
| G25 | Window function (`ROW_NUMBER`, `RANK`, `LAG`, `LEAD`) | SQL, PostgreSQL | No window operator | Yes | Executor |
| G26 | Moving average and moving deviation (`mavg`, `mdev`) | Kdb+ | No window frame | Yes | Executor |
| G27 | State-change detection (`LAG` on status) | TimescaleDB | No window and no prior-row access | Yes | Executor |
| G28 | `PIVOT` | SQL, DuckDB | Output column set is fixed by `DEFINE` | Yes | Executor |
| G29 | `UNPIVOT` | SQL, DuckDB | One output row per matched hypercell | Yes | Executor |
| G30 | `UNNEST`, `$unwind`, array explosion | SQL, DuckDB, MQL | Discrete slab holds scalars, not arrays | No | Storage |
| G31 | JSON path extraction (`json_extract`, `jsonb_set`, `JSON_TABLE`) | SQLite, PostgreSQL, MariaDB | Discrete slab holds scalars, not JSON | No | Storage |
| G32 | `$lookup` and `$graphLookup` | MongoDB | No recursive join and no document nesting | Partial | Structure |
| G33 | `$facet` multi-pipeline | MongoDB | One `EMIT` pipeline per program | Yes | Executor |
| G34 | `$bucketAuto`, `QUANTILE`, `MEDIAN`, `STDDEV` | MQL, DuckDB | Aggregate set has only six functions | Yes | Executor |
| G35 | As-of join (`ASOF JOIN`, `aj`) | DuckDB, Kdb+, QuestDB | No nearest-prior join | Yes | Executor |
| G36 | Bounded window join (`wj`) | Kdb+ | No interval join | Yes | Executor |
| G37 | Gap fill, `locf`, `interpolate` | TimescaleDB, QuestDB | No generated rows and no interpolation | Yes | Executor |
| G38 | Derivative and velocity | InfluxDB | Needs arithmetic over ordered rows | Yes | Executor |
| G39 | Bitmap cohort intersection (`BITOP`, `BITCOUNT`) | Redis | No bit column and no bitwise predicate | No | Storage |
| G40 | Bloom, cuckoo, count-min sketch | Redis | No approximate membership state | No | Storage |
| G41 | Full-text BM25 and snippet | SQLite FTS | No text index and no rank function | No | Storage |
| G42 | Fuzzy similarity (Levenshtein, trigram, Jaccard) | SQL | No similarity function | Yes | Executor |
| G43 | Complex event processing (`MATCH_RECOGNIZE`) | SQL | No sequence matcher | Yes | Executor |
| G44 | `SELECT * EXCLUDE` and `REPLACE` | DuckDB | No wildcard and no expression projection | Yes | Grammar |
| G45 | `UPDATE` | All | Program has only `DEFINE`, `INSERT`, `MATCH` | Yes | Grammar |
| G46 | `DELETE` and `DETACH DELETE` | All | No delete production | Yes | Grammar |
| G47 | `MERGE`, upsert, `ON CONFLICT` | SQL, Cypher | No update or conflict branch | Yes | Grammar |
| G48 | Hash, list, stream, collection mutation | Redis, Valkey, ScyllaDB | No collection type and no mutation | No | Storage |
| G49 | Label morph (`SET`, `REMOVE` labels) | Neo4j | No label set and no update | Yes | Grammar |
| G50 | Declarative range, hash, or time partition | PostgreSQL, ScyllaDB, QuestDB | No declarative partition clause in TQL. Physical partition exists in `SegmentSet`, `FiberDomain`, and the `PartitionIndex` B+ tree. | Yes | Grammar |
| G51 | TTL and retention policy | Redis, ScyllaDB, InfluxDB | No expiry field and no sweeper | No | Storage |
| G52 | System versioning and time travel (`AS OF`) | MariaDB | No row history and no version predicate | No | Storage |
| G53 | Continuous aggregate and materialized view | TimescaleDB | No background rollup job | Yes | Executor |
| G54 | Sorted-set write (`ZADD`, `ZUNIONSTORE`, `ZREMRANGEBYSCORE`) | Redis, Valkey | No sorted structure and no mutation | No | Storage |
| G55 | Set algebra store (`SINTERSTORE`, `SUNIONSTORE`, `SDIFFSTORE`) | Redis, Valkey | Read set algebra exists, write-back does not | Yes | Grammar |
| G56 | Distributed mutex (`SET NX EX`) | Valkey | No lock primitive | No | Out of scope |
| G57 | Cluster routing, hash slot, token ring pagination | Redis, Valkey, ScyllaDB | The TQL query surface has no cross-shard router. The combined branch has a partition index, a shard cover, gluing consensus, and replication frames. | Partial | Out of scope |
| G58 | Out-of-order ingestion to chronological order | QuestDB | Append works, chronological order does not | Yes | Executor |

The table has 58 rows. Row G03 is a composite of G01 and G02. Row G11 is a
subtype of G10. The rows collapse to 25 mechanisms in the plan document.

---

## 3. Gaps by layer

Table 3 answers how the gaps distribute across the layers. Each row is one
layer. Each column is the layer and the count.

| Layer | Count |
|---|---|
| Grammar | 11 |
| Executor | 27 |
| Storage | 10 |
| Structure | 8 |
| Out of scope | 2 |
| Total rows | 58 |

The count uses the first blocking layer in Table 2. A row can have a second
blocking layer. For example, G16 is a Structure gap and its fix also needs an
Executor operator.

---

## 4. What the gaps are not

1. A gap is not a wrong answer. The engine refuses the text or returns a
   different shape. It does not return a fake result.
2. A gap is not a missing index. The empty index is a performance lack, and
   the query text is valid. `WHERE key == 7` runs today. BCSF `NameIndex`
   already serves the equality and range case.
3. A gap is not a missing topological form. ShelfDB has harmonic solve,
   section energy, and cohomology state. The reference does not list them.
4. Out-of-scope rows name a deployment cause. A single-node engine cannot
   provide a hash-ring lock or a token-ring page. Mark them `unsupported` with
   that cause. Do not fake them.

---

## 5. Evidence

- Grammar: `sheaf-db/crates/sheaf-query/src/syntax/lexer.rs::KEYWORDS`, `parser.rs::parse_query`, `expr_parser.rs::parse_unary`.
- Executor: `sheaf-db/crates/sheaf-app/src/topological.rs::execute_with`, `aggregate`, `Local::load`.
- Storage: `sheaf-db/crates/sheaf-storage/src/bcsf/arena.rs` (16-byte slab, validity), `name_lookup.rs` (equality and range), `partition.rs` (physical domains).
- Grammar anchors: no `ORDER`, `LIMIT`, `DISTINCT`, `LIKE`, `IN`, `HAVING`, `UPDATE`, `DELETE`. `parse_unary` reads one path, one operator, one literal. `ast::Lit` has no null.
- Structure anchor: `Local::load` requires every boundary face to have `dim == 0`.

---

## 6. References

- `database_operations_master_reference.md` (source).
- `docs/reports/SHELFDB_TRANSFORMATION_SUPPORT_2026-12-06_17-01-30.md` (the 31 supported).
- `docs/design/SHELFDB_TRANSFORMATION_GAP_IMPLEMENTATION_PLAN_2026-12-06_17-01-30.md` (the code plan).
- `docs/design/TQL_VIEWPOINT_VS_GENUINE_LACK_2026-12-06_16-02-51.md` (prior mechanism list).
