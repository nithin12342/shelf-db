# TQL Viewpoint Mismatches and Genuine Grammar Lacks

Timestamp: 2026-12-06_16-02-51 (2026-12-06 16:02:51 +05:30)
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: 46521af42cc1880d9995124ee29dedf13ebde3c8

This document answers one question. Which benchmark and query gaps are a
classical database view imposed on the Topological Query Language (TQL), and
which gaps are a real lack of grammar or executor capability.

The answer is short. Seven of the twenty-eight operations in the corpus are a
viewpoint mismatch. A rewrite over existing productions computes the same
result. Fourteen operations are a genuine lack. Those fourteen rows collapse to
ten underlying mechanisms. One mechanism is grammar-only because the evaluator
already implements it.

---

## 1. The three layers

A gap can live in one of three layers. The layer decides the cost of the fix.

Table 1 answers which layer holds which capability. Each row is a layer. Each
column is a property of that layer.

| Layer | What it holds | Source |
|---|---|---|
| BCSF storage (the "C" representation) | Cell identifier, dimension, named 16-byte discrete columns, validity (null) bitmap, Float32 stalk, sorted boundary incidence, sparse morphism weights, fiber-domain key index, cover domains, monotone offsets | `sheaf-db/crates/sheaf-storage/src/bcsf/` |
| TQL grammar and Abstract Syntax Tree (AST) | `MATCH HYPERCELL`, `OVER` boundary list, `WHERE` with `AND`, `OR`, `NOT` and a comparison to a literal, `GROUP BY`, `RESTRICT TO BOUNDARY`, `SOLVE HARMONIC`, `EMIT SECTION {field, aggregate, energy, state}` | `sheaf-db/crates/sheaf-query/src/syntax/` |
| Executor | Insertion-order full scan, boundary arity and type match, discrete row build, boolean filter, hash group fold, harmonic solve | `sheaf-db/crates/sheaf-app/src/topological.rs` and `tql_eval.rs` |

`BCSF` means Binary Cellular Sheaf Format. The current `sheaf-app` executor
builds a typed in-memory map from the program text. The BCSF reader is the
persisted representation. The tables below state whether BCSF can persist the
data an operation needs. That is the "grounded in BCSF" test.

Two facts about the evaluator matter for the classification.

1. `model.rs` already defines `BinaryOp` with `Add`, `Sub`, `Mul`, and `Div`.
2. `model.rs` already defines `Expr::IsNull`. `tql_eval.rs` already evaluates
   `IsNull`, arithmetic, `Value::Null`, and `Text` ordering by `Ord`.

The grammar cannot produce those nodes. `ast.rs` has no `Null` literal, no
arithmetic node, and no `IsNull` node. `expr_parser.rs::parse_unary` reads one
dotted path, one comparison operator, and one literal. So the evaluator is
ahead of the grammar in three places.

---

## 2. Full classification

Table 2 answers the class of each operation. Each row is one classical
operation. Each column is a property of that row.

- "Class" is one of four values.
  - Native means an existing production already computes it.
  - Viewpoint means a rewrite over existing productions computes it.
  - Presentation means the row names a display detail and not a capability.
  - Genuine means no rewrite over existing productions computes it.
- "BCSF data" says whether the stored representation holds the needed data.
- "Limit" names the layer that blocks the operation.

| # | Classical operation | Class | BCSF data | Limit |
|---|---|---|---|---|
| 1 | Projection (select a column list) | Native | Yes | None |
| 2 | Wildcard projection (`SELECT *`) | Viewpoint | Yes | Grammar has no `*`, and `resolve` rejects it |
| 3 | Selection (`WHERE`) | Native | Yes | None |
| 4 | `AND`, `OR`, `NOT` predicate tree | Native | Yes | None |
| 5 | `IN` list | Viewpoint | Yes | Grammar only |
| 6 | `BETWEEN` | Viewpoint | Yes | Grammar only |
| 7 | Prefix `LIKE 'p%'` | Viewpoint | Yes | Grammar only, and `Text` ordering exists |
| 8 | Substring `LIKE '%p%'` or regex | Genuine | Yes | Executor has no string function |
| 9 | Field-to-field compare (`a == b`) | Genuine | Yes | AST right side is a literal |
| 10 | Arithmetic in `WHERE` or `EMIT` | Genuine | Yes | AST has no arithmetic node, evaluator is ready |
| 11 | `IS NULL` and `IS NOT NULL` | Genuine | Yes (validity bit) | TQL model cannot hold a null |
| 12 | `GROUP BY` plus aggregate | Native | Yes | None |
| 13 | `COUNT(*)` | Viewpoint | Yes | Grammar only |
| 14 | `COUNT(DISTINCT x)` | Genuine | Yes | Aggregate state has no set |
| 15 | `HAVING` on a group key | Viewpoint | Yes | Grammar only |
| 16 | `HAVING` on an aggregate value | Genuine | Yes | Executor has no post-fold filter |
| 17 | `SELECT DISTINCT` | Viewpoint | Yes | Grammar only |
| 18 | `ORDER BY` | Genuine | Yes | Executor has no sort |
| 19 | `LIMIT` and `OFFSET` | Genuine | Yes | Executor has no slice |
| 20 | Top-N (`ORDER BY` plus `LIMIT`) | Genuine | Yes | Composite of rows 18 and 19 |
| 21 | Star join (fact plus dimensions) | Native | Yes (incidence) | None |
| 22 | Multi-hop traversal | Genuine | Partial (boundary ids) | Loader allows dim-0 faces only |
| 23 | Subquery or semi-join | Genuine | Yes | Program allows one `MATCH` |
| 24 | Set operations across types | Genuine | Yes | Program allows one `MATCH` |
| 25 | Multi-table `FROM` or cross join | Genuine | Yes | One hypercell binds one type |
| 26 | Window function | Genuine | Yes | Executor has no window |
| 27 | Alias (`AS`) | Presentation | Yes | Output name is fixed `var.field` |
| 28 | Indexed point lookup | Performance | Yes (fiber index) | Executor full-scans, query text is valid |

Count of each class.

| Class | Count |
|---|---|
| Native | 5 |
| Viewpoint | 7 |
| Presentation | 1 |
| Genuine | 14 |
| Performance only | 1 |
| Total | 28 |

Row 28 is expressible today. `WHERE h.key == 7` parses and runs. The row is a
performance lack and not a grammar lack. It stays in the table because the
corpus counted it as a gap.

---

## 3. Viewpoint mismatches, with the exact rewrite

Table 3 answers which operations a combination or perturbation of existing
grammar can represent. Each row is one rewrite. Each column is a property of
that rewrite. Every rewrite uses only productions that `parser.rs`,
`define_parser.rs`, and `expr_parser.rs` already accept.

| Classical operation | Exact TQL rewrite | Precondition | Primitive used |
|---|---|---|---|
| `SELECT *` | `EMIT SECTION {h.f1, h.f2, ..., h.fn}` | The declared field list is known | `layout` already builds all fields |
| `x IN (a, b, c)` | `WHERE h.x == a OR h.x == b OR h.x == c` | A finite list | `Expr::Cmp` plus `Expr::Or` |
| `x NOT IN (a, b)` | `WHERE h.x != a AND h.x != b` | A finite list | `CmpOp::Ne` plus `And` |
| `x BETWEEN lo AND hi` | `WHERE h.x >= lo AND h.x <= hi` | Ordered type | `CmpOp::Ge` and `CmpOp::Le` |
| `x LIKE 'p%'` | `WHERE h.x >= "p" AND h.x < "q"` | Byte ordering, and a byte successor of the prefix | `compare` orders `Text` |
| `COUNT(*)` | `COUNT(h.f1)` for any declared field `f1` | Every declared field is non-null | `Acc::Count` skips only `Value::Null` |
| `HAVING key == v` | `WHERE h.key == v` | The predicate reads group keys | Keys are built from the row before the fold |
| `SELECT DISTINCT a, b` | `GROUP BY h.a, h.b EMIT SECTION {h.a, h.b}` | None | A non-empty `group_by` selects the fold path |
| Latest row (`ORDER BY t DESC LIMIT 1`) | `LAST(h.t), LAST(h.price)` | Append-only, and insertion order equals time order | `AggFn::Last` returns the last scan row |
| Star join (fact plus dimensions) | `MATCH HYPERCELL f:F OVER (d1:D1, ..., dn:Dn)` | Every dimension has a morphism to `F` | Boundary incidence is the join |
| `UNION ALL` of same-type filters | `WHERE (p1) OR (p2)` | Same type and same columns | `Expr::Or` |
| `NOT (a AND b)` | `NOT (h.a == 1 AND h.b == 2)` | None | `parse_unary` reads `NOT` and a parenthesised group |

The last two rows show the strongest cases. A star join is not a gap at all.
The hypercell boundary is the foreign-key incidence, and the morphism is the
restriction map. `SELECT DISTINCT` is not a gap either. It is a group fold with
no aggregate state.

The `LAST` rewrite needs a stated condition. It is correct only when the
executor scan order equals the time order. `Local::load` pushes each cell onto
`Local.order` in program order. A data set that appends in time order meets the
condition. A data set that updates in place does not.

---

## 4. Genuine lacks, collapsed to mechanisms

Table 4 answers where the grammar or executor genuinely lacks a mechanism.
Each row is one mechanism. Each column is a property of that mechanism.

The fourteen genuine rows in Table 2 collapse to ten mechanisms. Five of the
fourteen rows share a mechanism with another row.

| Mechanism | Operations blocked | Missing layer | Minimal change | Test gate |
|---|---|---|---|---|
| M1 Sort | `ORDER BY`, row 20 | Executor | Evaluate sort keys per row and sort `out.rows` with `value::compare` | Out-of-order input. Assert ascending output order and an unchanged row multiset |
| M2 Slice | `LIMIT`, `OFFSET`, row 20 | Executor | Slice `out.rows` after the sort step | Known input. Assert the exact row count and the exact first and last row |
| M3 Post-fold predicate | `HAVING` on an aggregate, row 16 | Executor | Evaluate the predicate on the finished row in `aggregate` before the push | Groups with known counts. Assert only the groups above the threshold |
| M4 Distinct aggregate | `COUNT(DISTINCT)`, row 14 | Executor | Add `AggFn::CountDistinct` with a per-group set, and return its size | Duplicate values. Assert the distinct count equals the known set size and is less than the row count |
| M5 String predicate | Substring `LIKE`, regex, row 8 | Executor | Add a `LIKE` keyword or a `CmpOp::Like` with a bounded matcher | Names. Assert the matched set equals a hand-computed set |
| M6 Scalar expression | Field-to-field compare, arithmetic, rows 9 and 10 | Grammar only | Add an `ast::Expr::Binary` node and map it to `model::Expr` | Fields `a == 2` and `b == 3`. Assert `EMIT a + b` gives 5, and `WHERE a == b` selects the known rows |
| M7 Null bridge | `IS NULL`, null literal, row 11 | Grammar plus insert | Add `Lit::Null`, allow an omitted field, set the validity bit, add the `IS NULL` production | Insert 3 cells with 1 null field. Assert `IS NULL` returns 1 row and `COUNT(field)` returns 2 |
| M8 Query composition | Subquery, set operations, multi-table, rows 23, 24, 25 | Executor | Allow more than one `MATCH`, or add a `UNION` production | Two types. Assert `UNION` equals the concatenation, and a subquery equals a two-step manual result |
| M9 Higher-order incidence | Multi-hop traversal, row 22 | Loader plus grammar | Relax the dim-0 boundary check in `Local::load` and allow a second hypercell variable | Chain `A -> B -> C`. Assert the reachable set equals the hand-computed set |
| M10 Window | Window functions, row 26 | Executor | Add `OVER (PARTITION BY ... ORDER BY ...)` on an aggregate | Two partitions. Assert the per-partition aggregate equals a hand-computed value per partition |

Mechanism M6 is the cheapest. The evaluator already implements `Add`, `Sub`,
`Mul`, `Div`, and `Text` ordering. The fix adds an AST node and one match arm
in `expression`.

Mechanism M7 is the next cheapest. `arena.rs` already stores a validity bitmap.
The fix connects that bit to the TQL model, which currently rejects a missing
field.

The other eight mechanisms need a new executor operator or a change to query
composition. None of them needs a change to the BCSF layout. The stored data is
already in place.

---

## 5. Why the raw count is misleading

The corpus reports fourteen genuine gaps. That number overstates the work.
Three facts explain the difference.

1. Ten mechanisms cover fourteen rows. Row 20 is the sum of M1 and M2. Rows 23,
   24, and 25 are one composition mechanism.
2. One mechanism is grammar-only. M6 costs one AST node and one match arm.
3. One mechanism is a bridge to data that already exists. M7 costs one literal
   variant and one insert rule.

The genuine work is eight executor or composition mechanisms. Each one is a new
code file under the 500-line rule, behind a new test gate.

The viewpoint count is also not a defect count. Rows 5, 6, 7, 13, 15, and 17
are syntax sugar. A client that sends `IN`, `BETWEEN`, `LIKE 'p%'`, `COUNT(*)`,
`HAVING key`, or `SELECT DISTINCT` gets a correct answer after a rewrite. No
engine change is needed. A rewrite layer can live outside the parser.

---

## 6. Evidence

Table 5 answers which source line supports each claim. Each row is one claim.
Each column is a property of that claim.

| Claim | Source |
|---|---|
| `WHERE` reads one path, one operator, one literal | `expr_parser.rs::parse_unary`, line 33 |
| No `Null` literal exists in the AST | `ast.rs::Lit` has `Int`, `Float`, `Str`, `Bool` |
| No arithmetic or `IsNull` node exists in the AST | `ast.rs::Expr` has `And`, `Or`, `Not`, `Cmp` |
| The evaluator supports arithmetic and `IsNull` | `model.rs::BinaryOp` and `model.rs::Expr::IsNull` |
| The evaluator orders text | `tql_eval.rs::value::compare`, `(Text, Text) => a.cmp(b)` |
| `COUNT` skips only null | `topological.rs::Acc::add`, line 360 |
| Every declared field is required on insert | `topological.rs::Local::insert`, line 209 |
| `GROUP BY` selects the fold path | `topological.rs::execute_with`, line 428 |
| Aggregate emit fields must be group keys | `topological.rs::aggregate`, line 541 |
| Output keeps insertion order | `topological.rs::execute_with` loops `local.order` |
| The program allows one `MATCH` | `execute_with` requires exactly one `Query` |
| Boundary faces must be dim 0 | `topological.rs::Local::load`, line 162 |
| The keyword set has no `ORDER`, `LIMIT`, `DISTINCT`, `LIKE`, `IN`, `HAVING` | `lexer.rs::KEYWORDS` |
| BCSF stores a validity bitmap | `bcsf/arena.rs::StalkArena.validity` |
| BCSF stores named column offsets | `bcsf/catalog.rs::TableMeta.column_offsets` |
| BCSF stores sorted boundary incidence | `bcsf/reader.rs::boundary` |
| The rewrites execute against real input | `sheaf-db/crates/sheaf-app/tests/tql_viewpoint_rewrites.rs`, 5 of 5 pass |
| The distinct, count, star-join, and last-row rewrites execute | `sheaf-db/crates/sheaf-app/tests/tql_gap_execution.rs`, 9 of 9 pass |

---

## 7. Decision

The classification is complete. The split is seven viewpoint mismatches, five
native forms, one presentation detail, one performance lack, and fourteen
genuine rows. The genuine rows reduce to ten mechanisms, and one is grammar-only.

No production code changed in this step. The document states the minimal change
and the test gate for each mechanism. A later step implements a mechanism only
after the user selects it and after the plan gate passes.

The rewrite claim has a test. The command and the verbatim result follow.

Command: `cargo test -p sheaf-app --test tql_viewpoint_rewrites`

```text
test result: ok. 5 passed; 0 failed; 0 ignored
```

The earlier corpus test also proves the distinct, count, star-join, range, and
last-row rewrites against real input.

Command: `cargo test -p sheaf-app --test tql_gap_execution`

```text
test result: ok. 9 passed; 0 failed; 0 ignored
```

One caution applies to M7. The validity bitmap exists in BCSF. The TQL executor
does not read BCSF on the current path. The fix must report when it reads a
null from the in-memory map and when it reads a null from BCSF. Do not merge the
two paths without a test for each.
