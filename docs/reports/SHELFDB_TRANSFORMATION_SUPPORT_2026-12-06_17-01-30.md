# ShelfDB Transformation Support

Timestamp: 2026-12-06_17-01-30 (2026-12-06 17:01:30 +05:30)
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: a35244e417e43a317f1f545bf107f23c221af362

This document answers one question. Which data transformations from
`database_operations_master_reference.md` can ShelfDB do today with its
existing Topological Query Language (TQL) grammar and its Binary Cellular
Sheaf Format (BCSF) storage.

The answer is short. ShelfDB does 31 of the 89 transformations in this review.
Seventeen are native productions. Fourteen are a rewrite over existing
productions. The other 58 are in
`docs/reports/SHELFDB_TRANSFORMATION_GAPS_2026-12-06_17-01-30.md`.

A transformation counts as supported only when the active parser accepts the
text and the executor returns the stated result. A rewrite that the parser
rejects does not count.

---

## 1. Verdict summary

Table 1 answers how many transformations fall in each class. Each row is one
class. Each column is a count and a meaning.

| Class | Count | Meaning |
|---|---|---|
| Native | 17 | An existing production computes the transformation |
| Rewrite | 14 | A combination of existing productions computes the transformation |
| Gap | 58 | No combination of existing productions computes the transformation |
| Total | 89 | The distinct transformations in this review |

The 89 transformations come from the six foundational paradigms and the
thirteen engine sections. Duplicates across those sections are counted once.

---

## 2. Native transformations

Table 2 answers which transformations an existing production computes. Each
row is one transformation. Each column is a property of that transformation.

- "TQL form" is the production text.
- "BCSF basis" is the stored data the production reads.
- "Proof" is the test or the source that shows the result.

| # | Transformation | TQL form | BCSF basis | Proof |
|---|---|---|---|---|
| N1 | Projection (SQL `SELECT`, MQL `$project`) | `EMIT SECTION { h.f1, h.f2 }` | Named columns in the 16-byte discrete slab | `tql_gap_execution` TH-01 |
| N2 | Restriction (SQL `WHERE`, scalar `$elemMatch`) | `WHERE h.f1 == value` | Discrete column at a known offset | `tql_gap_execution` TH-01, TH-03 |
| N3 | Scalar aggregation | `EMIT SECTION { SUM(h.x), AVG(h.y) }` | Discrete columns | `tql_gap_execution` CB-03 |
| N4 | Grouped aggregation (SQL `GROUP BY`, MQL `$group`) | `GROUP BY h.k EMIT SECTION { h.k, COUNT(h.id) }` | Discrete columns | `tql_gap_execution` TH-06, TH-08 |
| N5 | Multi-aggregate single pass | `EMIT SECTION { SUM(a), COUNT(b), AVG(c) }` | Discrete columns | `tql_gap_execution` CB-03 |
| N6 | Single-hop equi-join (SQL `JOIN`, graph edge) | `MATCH HYPERCELL f:F OVER (a:A, b:B)` | Boundary incidence plus morphism | `tql_gap_execution` TH-10 |
| N7 | Star join (fact plus dimensions) | `MATCH HYPERCELL f:F OVER (d1:D1, ..., dn:Dn)` | Boundary incidence, 1..64 faces | `Local::load`, boundary check |
| N8 | Text join | Same as N6 | Boundary incidence | `tql_gap_execution` LDBC-03 |
| N9 | Point lookup by key (key-value `GET`) | `WHERE h.key == 7` | BCSF `NameIndex` equality index | `name_lookup.rs::lookup` |
| N10 | Ordered range slice (clustering key, score band) | `WHERE h.k >= lo AND h.k <= hi` | BCSF `NameIndex` range index | `name_lookup.rs::range` |
| N11 | Temporal slice (time window) | `WHERE t.time >= 900 AND t.time < 4500` | Discrete time column | `tql_gap_execution` KDB-02 |
| N12 | Temporal bucketing with a stored bucket | `GROUP BY t.bucket` | Precomputed discrete bucket column | `tql_gap_execution` KDB-02 |
| N13 | Latest row per key (`LATEST ON`, lastpoint) | `GROUP BY k EMIT { k, LAST(t.time) }` | Insertion order plus `AggFn::Last` | `tql_gap_execution` TSBS-01 |
| N14 | Denormalized wide-row read | `EMIT SECTION { h.f1, ..., h.fn }` | Up to 16 bytes per cell, or a wide hypercell | `arena.rs::discrete` |
| N15 | Schema validation on insert | `DEFINE CELL ... DISCRETE { ... }` plus `INSERT` | Declared field types and required fields | `Local::insert` type check |
| N16 | Append ingestion (columnar append) | `INSERT CELL` and `INSERT HYPERCELL` | Builder append with sorted boundary | `builder.rs::push` |
| N17 | Relationship creation (directed edge) | `INSERT HYPERCELL e:E OVER BOUNDARY [a:A, b:B]` | Boundary id list | `builder.rs::push` |

Row N14 has a constraint. The discrete slab is 16 bytes per cell. A wider row
needs a wide hypercell with several discrete columns, or a separate face cell.

---

## 3. Transformations supported by a rewrite

Table 3 answers which transformations a combination of existing productions
computes. Each row is one rewrite. Each column is a property of that rewrite.
Every rewrite parses on the active engine and has a test.

| # | Transformation | Rewrite | Source engine | Test |
|---|---|---|---|---|
| R1 | `IN (a, b, c)` | `f == a OR f == b OR f == c` | SQL, Cypher | `tql_viewpoint_rewrites` in_list |
| R2 | `NOT IN (a, b)` | `f != a AND f != b` | SQL | `tql_viewpoint_rewrites` not_in |
| R3 | `BETWEEN lo AND hi` | `f >= lo AND f <= hi` | SQL, Kdb+ | `tql_gap_execution` KDB-02 |
| R4 | Prefix `LIKE 'p%'` | `f >= "p" AND f < "q"` | SQL, MariaDB | `tql_viewpoint_rewrites` prefix_like |
| R5 | `COUNT(*)` | `COUNT(h.any_field)` | SQL, MQL | `tql_gap_execution` TH-03 |
| R6 | `SELECT DISTINCT` | `GROUP BY` all emitted fields | SQL, Redis `SADD` set | `tql_gap_execution` TH-08 |
| R7 | `HAVING key == v` | `WHERE key == v` | SQL | `tql_viewpoint_rewrites` having_key |
| R8 | `UNION ALL` same type | `WHERE (p1) OR (p2)` | SQL, Redis `SUNIONSTORE` read | `tql_viewpoint_rewrites` union_all |
| R9 | `INTERSECT` same type | `WHERE p1 AND p2` | SQL, Redis `SINTERSTORE` read | `tql_transformation_rewrites` intersect |
| R10 | `EXCEPT` same type | `WHERE p1 AND NOT p2` | SQL, Redis `SDIFFSTORE` read | `tql_transformation_rewrites` except |
| R11 | Score band (`ZRANGEBYSCORE`) | `WHERE score >= lo AND score < hi_plus_1` | Redis, Valkey | `tql_transformation_rewrites` score band |
| R12 | Lexicographic band (`ZRANGEBYLEX`) | `WHERE key >= "p" AND key < "q"` | Valkey | `tql_transformation_rewrites` lexicographic band |
| R13 | Latest state (`LATEST ON`, `ZREVRANGE ... 0 0`) | `GROUP BY k EMIT { k, LAST(t) }` | QuestDB, Redis | `tql_gap_execution` TSBS-01 |
| R14 | Star join (fact plus dimensions) | `OVER (d1:D1, ..., dn:Dn)` | SQL, Neo4j | `tql_gap_execution` TH-10 |

Rows R8, R9, and R10 are a rewrite only when both operands have the same type
and the same columns. A set operation across two types is a gap.

Row R13 holds only when the scan order equals the logical order. `Local::load`
pushes cells onto `Local.order` in program order. An append-only data set meets
this condition. An in-place update does not.

---

## 4. BCSF basis

Table 4 answers which stored structure supports each supported transformation.
Each row is one BCSF structure. Each column is a property of that structure.

| BCSF structure | What it stores | Supports |
|---|---|---|
| 16-byte discrete slab | Named columns at fixed offsets | Projection, filter, group, aggregate |
| `validity` bitmap | One bit per cell | Null state at storage |
| Sorted boundary ids | Incidence list per hypercell | Join, star join, edge creation |
| Float32 stalk | Continuous coordinates | Harmonic solve, section energy |
| Sparse morphism weights | Restriction matrix | Join projection, gluing |
| `NameIndex` equality map | Field value to cell range | Point lookup, `IN` |
| `NameIndex` range map | Big-endian value to cell range | Range slice, prefix band |
| `Catalog` segments | Table name, schema version, segment list | Stable read of a table |
| L3 domains and ghost map | Cache-sized cell ranges | Local solve, not query partitioning |

The last row needs a note. `partition.rs` divides cells into L3-sized domains
for cache locality. That is a physical split. It is not a query-visible range,
hash, or time partition. A declarative `PARTITION BY` is a gap.

---

## 5. ShelfDB-native transformations

ShelfDB has transformations that this reference does not list. They are not
gaps. They are additions.

| Transformation | TQL form | Result |
|---|---|---|
| Harmonic extension | `SOLVE HARMONIC (REGULARIZATION: r, MAX_ITERATIONS: n, ENERGY_THRESHOLD: e)` | Solved stalk per section |
| Section energy | `EMIT SECTION { SECTION_ENERGY }` | Float energy per section |
| Cohomology state | `EMIT SECTION { COHOMOLOGY_STATE }` | `HARMONIC_BOUNDED`, `UNBOUNDED`, or `NOT_CONVERGED` |
| Boundary restriction | `RESTRICT TO BOUNDARY (a, b)` | Projection of the solved stalk onto named faces |
| Sheaf gluing | The hypercell boundary plus morphism overlap | Local sections that agree on overlaps |

These forms have no direct equivalent in the reference. A relational database
cannot express them with a table scan.

---

## 6. Evidence

- Grammar: `sheaf-db/crates/sheaf-query/src/syntax/parser.rs`, `define_parser.rs`, `expr_parser.rs`, `lexer.rs`.
- Executor: `sheaf-db/crates/sheaf-app/src/topological.rs`, `tql_eval.rs`, `model.rs`.
- Storage: `sheaf-db/crates/sheaf-storage/src/bcsf/arena.rs`, `builder.rs`, `name_lookup.rs`, `partition.rs`, `catalog.rs`, `reader.rs`.
- Tests:
  - `cargo test -p sheaf-app --test tql_gap_execution` gives `9 passed`.
  - `cargo test -p sheaf-app --test tql_viewpoint_rewrites` gives `5 passed`.
  - `cargo test -p sheaf-app --test tql_transformation_rewrites` gives `4 passed`.
- Grammar anchors: `Lexer::KEYWORDS` has no `ORDER`, `LIMIT`, `DISTINCT`, `LIKE`, `IN`, `HAVING`. `parse_unary` reads one path, one operator, one literal.

---

## 7. Limits of this document

1. A supported form runs on the `sheaf-app` in-memory executor. The BCSF reader is the persisted format. The two paths share the schema and the incidence model, but the current `sheaf-app` query path does not read BCSF directly. This document states the BCSF capacity, not a live BCSF query.
2. Row N16 is append only. An update in place is a gap.
3. A single table needs a hypercell plus at least one dim-0 face. `OVER` requires 1..64 face variables. A query over a lone hypercell is not accepted.

---

## 8. References

- `database_operations_master_reference.md` (source, `C:/Users/thela/Downloads`).
- `docs/design/TQL_VIEWPOINT_VS_GENUINE_LACK_2026-12-06_16-02-51.md` (prior classification).
- `docs/reports/SHELFDB_TRANSFORMATION_GAPS_2026-12-06_17-01-30.md` (the 58 gaps).
- `docs/design/SHELFDB_TRANSFORMATION_GAP_IMPLEMENTATION_PLAN_2026-12-06_17-01-30.md` (the code plan).
