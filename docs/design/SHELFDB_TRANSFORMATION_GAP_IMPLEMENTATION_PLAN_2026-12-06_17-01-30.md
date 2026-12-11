# ShelfDB Transformation Gap Implementation Plan

Timestamp: 2026-12-06_17-01-30 (2026-12-06 17:01:30 +05:30)
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: a35244e417e43a317f1f545bf107f23c221af362

This document answers one question. How does the code base add the 58 gaps in
`docs/reports/SHELFDB_TRANSFORMATION_GAPS_2026-12-06_17-01-30.md`.

The answer is short. The 58 gaps collapse to 25 mechanisms. The plan adds one
new module and one new test file for each mechanism. Each phase ends at a
passing test gate. No phase changes the BCSF discrete slab from 16 bytes.

Correction. `docs/reports/SHELFDB_ARCHITECTURE_CORRECTIONS_2026-12-06_17-53-56.md` corrects
seven claims. The mechanisms M09, M21, and M25 below carry the corrected
scope text. The phase order does not change.

---

## 1. Guardrails

These rules apply to every phase.

1. Add a new file for each new feature. Do not grow an existing file.
2. Keep every code file under 500 lines. Split at about 400 lines.
3. Do not delete or compress a comment, docstring, or provenance header.
4. Keep one commit for one file, with the timestamp and the `git rev-parse HEAD`.
5. Call the production path with real input in every test. Derive the expected
   value from the input. Do not hardcode the answer.
6. Report `unsupported` with a clear error for an out-of-scope path. Do not
   return a fake result.
7. Call `change(operation:"impact")` before a signature change. Call
   `change(operation:"detect")` after it and check `tests`, `guards`, and
   `contract`.
8. Keep TQL free of Structured Query Language (SQL) tree nodes and relational
   scan nodes.

---

## 2. Mechanism map

Table 1 answers which mechanism closes which gap. Each row is one mechanism.
Each column is a property of that mechanism.

| ID | Mechanism | Gap rows | New module | New test |
|---|---|---|---|---|
| M01 | Scalar expression surface | G09, G10, G11, G44 | `syntax/expr_arith.rs` | `t_expr_arith.rs` |
| M02 | Null semantics | G12 | `syntax/literal_null.rs` | `t_null.rs` |
| M03 | Sort and slice | G01, G02, G03, G58 | `exec/order_by.rs` | `t_order_by.rs` |
| M04 | Post-fold filter | G04, G05 | `exec/having.rs` | `t_having.rs` |
| M05 | Aggregate state extension | G06, G34 | `exec/agg_extra.rs` | `t_agg_extra.rs` |
| M06 | Window operator | G25, G26, G27, G38 | `exec/window.rs` | `t_window.rs` |
| M07 | String predicate and similarity | G08, G42 | `exec/string_pred.rs` | `t_string_pred.rs` |
| M08 | Query composition | G13, G14, G55 | `exec/compose.rs` | `t_compose.rs` |
| M09 | Traversal and recursion | G15, G16, G17, G20, G21, G22 | `exec/traverse.rs` | `t_traverse.rs` |
| M10 | Path search | G18, G19 | `exec/path_search.rs` | `t_path_search.rs` |
| M11 | Graph analytics | G23, G24 | `exec/graph_algo.rs` | `t_graph_algo.rs` |
| M12 | Reshape | G28, G29 | `exec/reshape.rs` | `t_reshape.rs` |
| M13 | Document and array type | G30, G31, G32 | `storage/doc_type.rs` | `t_document.rs` |
| M14 | Multi-facet | G33 | `exec/facet.rs` | `t_facet.rs` |
| M15 | Temporal join and fill | G35, G36, G37 | `exec/temporal.rs` | `t_temporal.rs` |
| M16 | Approximate and bitmap state | G07, G39, G40 | `exec/sketch.rs` | `t_sketch.rs` |
| M17 | Text search | G41 | `exec/text_search.rs` | `t_text_search.rs` |
| M18 | Sequence matcher | G43 | `exec/sequence.rs` | `t_sequence.rs` |
| M19 | Row mutation | G45, G46, G47, G49 | `exec/mutation.rs` | `t_mutation.rs` |
| M20 | Collection types and sorted sets | G48, G54 | `storage/collection.rs` | `t_collection.rs` |
| M21 | Partitioning | G50 | `storage/partition_spec.rs` | `t_partition.rs` |
| M22 | TTL and retention | G51 | `storage/ttl.rs` | `t_ttl.rs` |
| M23 | Versioning and time travel | G52 | `storage/version.rs` | `t_version.rs` |
| M24 | Continuous aggregate | G53 | `exec/continuous.rs` | `t_continuous.rs` |
| M25 | Distribution | G56, G57 | none | `t_distribution.rs` |

`t_distribution.rs` holds refusal tests. It proves that a single-node build
reports `unsupported` and does not fake a hash ring.

---

## 3. Phase 1: grammar surface

### M01 Scalar expression surface

- Gap rows: G09, G10, G11, G44.
- Goal: read an expression where the grammar reads one path and one literal.
- AST: add `Expr::Arith { left, op, right }` to `ast.rs`. Add `Expr::Path` for a
  path operand. Keep `Expr::Cmp { left, op, right }` with `left` and `right` as
  expressions.
- Parser: `expr_parser.rs::parse_unary` reads a primary, then an arithmetic
  operator, then a primary. `parse_path` stays the path reader.
- Executor: map the new AST node to `model::Expr::Binary`. The evaluator in
  `tql_eval.rs` already implements `Add`, `Sub`, `Mul`, and `Div`.
- Projection: add an `EmitItem::Expr(ast::Expr)` so `EMIT SECTION { h.a + h.b }`
  parses. `layout` gains an expression column name.
- Test gate: `a == 2`, `b == 3`. Assert `EMIT a + b` returns 5. Assert
  `WHERE a == b` selects the rows where the two fields are equal. Assert
  `EMIT * EXCLUDE h.b` returns every declared field except `b`.
- Exit: the parser accepts arithmetic, a field-to-field compare, and a wildcard
  expansion. The executor returns the derived value.

### M02 Null semantics

- Gap row: G12.
- Goal: insert, store, and test a null.
- AST: add `Lit::Null`. Allow an omitted field in `parse_kv_map` and set it to
  `Lit::Null`.
- Insert: `Local::insert` sets a validity flag for a missing field and does not
  reject the cell. `values` emits `Value::Null` for an absent field.
- Parser: add `IS NULL` and `IS NOT NULL` to `parse_unary`. Map to
  `model::Expr::IsNull`, which `tql_eval.rs` already evaluates.
- Storage: the BCSF `validity` bitmap already holds the bit. The write path sets
  bit 0 for a null field.
- Test gate: insert 3 cells with 1 null field. Assert `IS NULL` returns 1 row.
  Assert `COUNT(field)` returns 2. Assert `IS NOT NULL` returns 2 rows.
- Exit: a null survives insert, filter, and aggregate. The test names the null
  source as the in-memory map or BCSF.

---

## 4. Phase 2: query algebra

### M03 Sort and slice

- Gap rows: G01, G02, G03, G58.
- Goal: order the output and return a window of it.
- AST: add `order_by: Vec<(Vec<String>, bool)>` and
  `limit: Option<(usize, usize)>` to `ast::Query`.
- Parser: `ORDER BY path [ASC|DESC]` and `LIMIT n [OFFSET m]` after `EMIT`.
- Executor: after the emit loop, sort `out.rows` with `value::compare`. Then
  slice. Keep a stable tie break on the original row index.
- Out-of-order ingestion: `Local.order` stays append order. The sort step gives
  chronological output. G58 needs no new storage field.
- Test gate: insert times `30, 10, 20`. Assert `ORDER BY t.time` returns
  `10, 20, 30`. Assert the multiset is unchanged. Assert `LIMIT 2` returns the
  first 2 rows and `OFFSET 1 LIMIT 1` returns the second row.
- Exit: the sort is deterministic, and the slice is exact.

### M05 Aggregate state extension

- Gap rows: G06, G34.
- Goal: add `COUNT(DISTINCT x)`, `MEDIAN`, `QUANTILE`, and `STDDEV`.
- AST: add `AggFn::CountDistinct`, `Median`, `Quantile`, `StdDev`.
- Executor: `Acc` gains a `HashSet<Value>` for distinct, a sorted buffer for
  median and quantile, and a sum and sum-of-squares for stddev.
- Test gate: values `1, 1, 2, 3`. Assert `COUNT(DISTINCT x)` is 3 and
  `COUNT(x)` is 4. Assert `MEDIAN(x)` is 1.5. Assert `STDDEV(x)` equals the
  sample deviation computed from the input.
- Exit: each new aggregate returns the value derived from the input.

### M07 String predicate and similarity

- Gap rows: G08, G42.
- Goal: add `LIKE`, regex, and a similarity score.
- AST: add `CmpOp::Like`, `CmpOp::Regex`, and `Expr::Similarity { left, right, metric }`.
- Executor: add a bounded matcher in `string_pred.rs`. Cap the pattern length
  and the input length. Return `unsupported` if a regex feature is outside the
  supported subset.
- Test gate: names `Alpha, Beta, Avocado`. Assert `LIKE '%ph%'` returns
  `Alpha`. Assert `Levenshtein('kitten','sitting')` returns 3.
- Exit: the matcher reports the exact matched set.

---

## 5. Phase 3: window and post-fold filter

### M06 Window operator

- Gap rows: G25, G26, G27, G38.
- Goal: compute a value over a partition without collapsing rows.
- AST: add `WindowSpec { partition: Vec<Vec<String>>, order: Vec<(Vec<String>, bool)>, frame: Frame }` and `EmitItem::Window { func, arg, spec }`.
- Parser: `EMIT SECTION { ROW_NUMBER() OVER (PARTITION BY k ORDER BY t) }`.
- Executor: group by the partition, sort by the order, then compute the frame.
  Support `ROW_NUMBER`, `RANK`, `LAG`, `LEAD`, `MAVG`, and `MDEV`.
- Derivative: `DERIVATIVE(x)` is a frame of size 2 over the order key.
- Test gate: two partitions with times `10, 20, 30`. Assert `ROW_NUMBER` returns
  `1, 2, 3` per partition. Assert `LAG(t)` returns the prior time. Assert
  `MAVG(x, 2)` returns the average of the current and prior value.
- Exit: the window does not drop rows.

### M04 Post-fold filter

- Gap rows: G04, G05.
- Goal: filter a finished group or a finished window row.
- AST: add `having: Option<Expr>` to `ast::Query`.
- Parser: `HAVING expr` after `GROUP BY`.
- Executor: in `aggregate`, evaluate `having` on the finished row before the
  push. `QUALIFY` is the same filter over a window row.
- Test gate: groups with counts `1, 3, 5`. Assert `HAVING COUNT(x) > 2` returns
  the groups with 3 and 5. Assert `QUALIFY ROW_NUMBER() == 1` returns one row
  per partition.
- Exit: the filter reads the aggregate value, not a group key.

---

## 6. Phase 4: composition and traversal

### M08 Query composition

- Gap rows: G13, G14, G55.
- Goal: run more than one `MATCH` and combine the results.
- AST: add `Stmt::Union { op, left, right }` and `Stmt::Subquery { query }`.
  Allow `execute_with` to accept a plan of several queries.
- Parser: `UNION ALL`, `INTERSECT`, `EXCEPT` between two `MATCH` blocks. A
  `WHERE path IN (MATCH ...)` form for a semi-join.
- Executor: `compose.rs` runs each branch and combines rows. `set-store` is a
  `MATERIALIZE` statement that writes the result to a new table.
- Test gate: two types with known rows. Assert `UNION ALL` returns the
  concatenation. Assert `INTERSECT` returns the common keys. Assert a semi-join
  returns the driving rows that have a match.
- Exit: every branch returns a stated result and the combination is checked.

### M09 Traversal and recursion

- Gap rows: G15, G16, G17, G20, G21, G22.
- Goal: walk incidence beyond one hop.
- Structure: relax `Local::load` to allow a hypercell to reference another
  hypercell. The BCSF boundary already stores cell ids, so the format does not
  change. The graded poset (`poset/cell.rs`, `poset/ordering.rs`) and the
  virtual codim-1 faces (`poset/incidence.rs`) already support the math. The
  change is in the executor gate only.
- AST: add `Stmt::Path { from, edge, to, min, max }` and a recursive `MATCH`
  form.
- Parser: `MATCH PATH p = (a)-[e*1..N]->(b)`.
- Executor: `traverse.rs` runs a bounded depth-first walk. A depth over the
  limit returns `unsupported` with the limit named.
- Rollup: a traversal that carries a metric upward is a post-order fold.
- Invariant check: an acyclicity test detects a repeated node on a path.
- Test gate: chain `A -> B -> C`. Assert the 2-hop set is `{C}`. Assert the
  1-hop set is `{B}`. Assert a cycle `A -> B -> A` reports one cycle path.
- Exit: the reachable set equals the hand-computed set.

### M10 Path search

- Gap rows: G18, G19.
- Goal: find a shortest path and a lowest common ancestor.
- AST: `Stmt::ShortestPath { from, to, weight }` and `Stmt::Lca { left, right }`.
- Executor: `path_search.rs` runs breadth-first search over the incidence. A
  weighted edge uses the morphism weight or a discrete weight field.
- Test gate: a diamond graph with two equal paths. Assert the shortest path
  length is 2. Assert the LCA of two leaves is the known parent.
- Exit: the path length and the ancestor node match the hand computation.

---

## 7. Phase 5: graph analytics

### M11 Graph analytics

- Gap rows: G23, G24.
- Goal: score node influence and group nodes into communities.
- AST: `EMIT SECTION { PAGERANK(...) }`, `BETWEENNESS(...)`, `LOUVAIN(...)`.
- Executor: `graph_algo.rs` reads the incidence list and iterates. PageRank
  uses a fixed iteration count and a stated tolerance.
- Test gate: a 3-node chain. Assert PageRank order matches the known order.
  Assert Louvain returns 2 communities for two disconnected triangles.
- Exit: the scores and the community count match the hand computation.

---

## 8. Phase 6: reshape and documents

### M12 Reshape

- Gap rows: G28, G29.
- Goal: pivot rows to columns and unpivot columns to rows.
- AST: `Stmt::Pivot { on, using, values }` and `Stmt::Unpivot { columns }`.
- Executor: `reshape.rs` computes the distinct key set first, then builds the
  output columns. The output schema is dynamic, so the result carries a column
  name list.
- Test gate: regions `A, B` with revenue. Assert `PIVOT` returns one row per
  region with the revenue in the named column. Assert `UNPIVOT` returns one row
  per column value.
- Exit: the output columns equal the distinct key set.

### M13 Document and array type

- Gap rows: G30, G31, G32.
- Goal: store a nested value and flatten it.
- Storage: add a variable-length side arena for a document or array value. The
  16-byte slab holds a reference, not the value. `storage/doc_type.rs` owns the
  arena and the reference encoding.
- AST: add `Value::Document`, `Value::Array`, and `Expr::PathExtract`.
- Executor: `UNNEST` and `$unwind` emit one row per element. `$lookup` is a
  traversal (M09) that embeds the matched cells.
- Test gate: one document with a 3-item array. Assert `UNNEST` returns 3 rows.
  Assert `json_extract` returns the nested value. Assert `$lookup` returns the
  joined child set.
- Exit: the flat and nested paths both return the stated value.

### M14 Multi-facet

- Gap rows: G33.
- Goal: run several pipelines over one input.
- AST: `Stmt::Facet { branches: Vec<Query> }`.
- Executor: `facet.rs` runs each branch on the same row set and packs the
  results into named output fields.
- Test gate: one input stream and two branch filters. Assert each branch count
  equals the independently computed count.
- Exit: the facets do not interfere.

---

## 9. Phase 7: temporal semantics

### M15 Temporal join and fill

- Gap rows: G35, G36, G37.
- Goal: join on the nearest prior time, join on a window, and fill a gap.
- AST: `Stmt::AsofJoin { left, right, on, time }`, `Stmt::WindowJoin { bounds }`,
  and `fill: Option<Fill>` on a bucket group.
- Executor: `temporal.rs` sorts both inputs by the time key and uses a merge
  join. A fill step generates the missing buckets and applies `PREV`, `NULL`, or
  a linear interpolation.
- Test gate: trades at `10, 20` and quotes at `5, 15`. Assert the as-of join
  pairs `10` with `5` and `20` with `15`. Assert the window join returns the
  stated aggregate. Assert `FILL(PREV)` fills bucket `20` from bucket `10`.
- Exit: each row pairs with the stated prior record.

---

## 10. Phase 8: write path

### M19 Row mutation

- Gap rows: G45, G46, G47, G49.
- Goal: update, delete, merge, and change a label.
- AST: `Stmt::Update { set, filter }`, `Stmt::Delete { filter }`,
  `Stmt::Merge { key, insert, update }`, and `Stmt::SetLabel`.
- Executor: `mutation.rs` marks the target cell. A delete sets the BCSF remap
  entry to `u32::MAX`, which the builder already treats as dropped. An update
  writes a new cell version and tombstones the old one (see M23).
- Test gate: 3 rows. Assert `UPDATE ... WHERE k == 2` changes one row and keeps
  the other two. Assert `DELETE WHERE k == 3` leaves 2 rows. Assert a merge on
  an existing key updates and does not duplicate.
- Exit: the mutation count and the final row set match the input.

### M20 Collection types and sorted sets

- Gap rows: G48, G54.
- Goal: store a set, list, or sorted set and mutate it.
- Storage: `storage/collection.rs` adds a collection reference in the 16-byte
  slab and a side arena. A sorted set keeps a score and a member.
- AST: `Stmt::ZAdd`, `Stmt::ZRange`, `Stmt::ZRemRange`, `Stmt::SetAdd`,
  `Stmt::ListMove`.
- Test gate: `ZADD` 3 members. Assert `ZRANGE` returns the score order.
  Assert `ZREM` removes one member. Assert `SADD` then `SISMEMBER` returns true.
- Exit: the ordered read and the mutation match the input.

### M21 Partitioning

- Gap rows: G50.
- Goal: declare a query-visible partition and prune it.
- AST: add `partition: Option<PartitionSpec>` to `DefCell`. The spec holds a
  column and a range, hash, or time rule.
- Storage: `storage/partition_spec.rs` maps a partition value to a segment.
  This is a logical partition over the physical segments in `catalog.rs`.
  The physical layers already exist: `SegmentSet` in
  `bcsf/segment/sharding.rs`, `FiberDomain` in `bcsf/fiber_domain.rs`, and the
  `PartitionIndex` B+ tree in `sheaf-runtime/src/nerve_partition_map.rs`.
- Executor: a `WHERE` on the partition column reads only the named segments.
- Test gate: 4 segments by day. Assert a one-day filter reads 1 segment and
  returns the stated rows. Assert a full scan reads 4 segments.
- Exit: the segment count and the row set match the plan.

### M22 TTL and retention

- Gap rows: G51.
- Goal: expire a row after a stated age.
- Storage: add an expiry column to `TableMeta` and a sweeper that drops an
  expired cell through the same remap path as M19.
- AST: `Stmt::SetTtl { table, seconds }`.
- Test gate: insert 2 rows with a 1-second TTL. Advance the clock by 2 seconds.
  Assert the sweeper leaves 0 rows. Assert a row with no TTL survives.
- Exit: the expiry time is read from the stored field, not a constant.

### M23 Versioning and time travel

- Gap rows: G52.
- Goal: read a table as it existed at a past time.
- Storage: `storage/version.rs` stores a version list per cell and a commit
  time. A read at time `T` selects the newest version at or before `T`.
- AST: `Stmt::AsOf { timestamp }` before `EMIT`.
- Test gate: update one row at `T1` and again at `T2`. Assert `AS OF T1` returns
  the first value and `AS OF T2` returns the second value.
- Exit: the versioned read returns the stated historical value.

---

## 11. Phase 9: background and lagging mechanisms

### M24 Continuous aggregate

- Gap row: G53.
- Goal: keep a materialized rollup current.
- Executor: `continuous.rs` registers a query and a refresh rule. Each refresh
  runs the fold over the new cells and writes the delta to the target table.
- Test gate: insert 3 batches. Assert the rollup equals the direct fold after
  each batch. Assert a refresh does not double count.
- Exit: the rollup equals the direct aggregate at every checkpoint.

### M16 Approximate and bitmap state

- Gap rows: G07, G39, G40.
- Goal: add HLL, bitmap, bloom, cuckoo, and count-min state.
- Storage: a sketch reference in the slab and a side arena. A bitmap uses a
  `Vec<u64>`.
- AST: `PFADD`, `PFCOUNT`, `BITOP`, `BITCOUNT`, `BF.ADD`, `BF.EXISTS`.
- Test gate: add 100 distinct values to an HLL. Assert the estimate is within
  the stated error band. Assert `BITCOUNT` equals the set-bit count of the
  input. Assert `BF.EXISTS` has zero false negatives.
- Exit: the estimate band and the exact bitmap count match the input.

### M17 Text search

- Gap row: G41.
- Goal: rank documents with BM25 and return a snippet.
- Storage: an inverted index in a side arena. The token set and the term
  frequencies are the source.
- AST: `MATCH TEXT ... RANK BM25`.
- Test gate: 3 documents with known term counts. Assert the rank order matches
  the BM25 order computed from the input. Assert the snippet contains a query
  term.
- Exit: the order and the snippet match the hand computation.

### M18 Sequence matcher

- Gap row: G43.
- Goal: match a row-state pattern over an ordered sequence.
- AST: `MATCH_RECOGNIZE (PARTITION BY k ORDER BY t PATTERN (A B+ C) DEFINE ...)`.
- Executor: `sequence.rs` runs a bounded matcher over the ordered partition.
- Test gate: a status sequence `OK, FAIL, FAIL, OK`. Assert the pattern
  `FAIL+` returns one span with length 2. Assert no span crosses a partition.
- Exit: the span boundaries match the input.

---

## 12. Phase 10: out of scope

### M25 Distribution

- Gap rows: G56, G57.
- Goal: state the limit and refuse the operation.
- Behavior: a `SET NX EX`, a hash-slot tag, and a token-ring page return
  `unsupported` with the cause `the TQL query surface has no cross-shard router`.
  The combined branch has a partition index, a shard cover, gluing consensus,
  and replication frames. They are not wired to `topological::execute_with`.
- Test gate: `t_distribution.rs` asserts the error text and asserts that
  `affected == 0` and `rows` is empty.
- Exit: the refusal is explicit. No fake lock and no fake ring.

---

## 13. Order and dependencies

Table 2 answers the build order. Each row is one phase. Each column is the
phase, its mechanisms, and its dependency.

| Order | Phase | Mechanisms | Depends on |
|---|---|---|---|
| 1 | Grammar surface | M01, M02 | None |
| 2 | Query algebra | M03, M05, M07 | M01 for arithmetic filters |
| 3 | Window and filter | M06, M04 | M03 and M05 |
| 4 | Composition and traversal | M08, M09, M10 | M08 before M09 for a subquery |
| 5 | Graph analytics | M11 | M09 |
| 6 | Reshape and documents | M12, M13, M14 | M08 for facet branches |
| 7 | Temporal | M15 | M03 and M06 |
| 8 | Write path | M19, M20, M21, M22, M23 | M02 for nulls |
| 9 | Background and lagging | M24, M16, M17, M18 | M05 and M06 |
| 10 | Distribution refusal | M25 | None |

---

## 14. Completion rule

A mechanism is complete only when all of these are true.

1. The new module is under 500 lines.
2. The parser accepts the new text.
3. The test calls the production path with real input.
4. The expected value is derived from the input.
5. The test passes, and the command and the output are in the commit message.
6. The BCSF 16-byte slab is unchanged, or the change is a new side arena with
   its own test.
7. `SKELETON.md` names the new module and its requirement.

---

## 15. References

- `docs/reports/SHELFDB_TRANSFORMATION_GAPS_2026-12-06_17-01-30.md` (the 58 gaps).
- `docs/reports/SHELFDB_TRANSFORMATION_SUPPORT_2026-12-06_17-01-30.md` (the 31 supported).
- `docs/design/TQL_VIEWPOINT_VS_GENUINE_LACK_2026-12-06_16-02-51.md` (the first mechanism list).
- Grammar: `sheaf-db/crates/sheaf-query/src/syntax/`.
- Executor: `sheaf-db/crates/sheaf-app/src/topological.rs`.
- Storage: `sheaf-db/crates/sheaf-storage/src/bcsf/`.
