# ShelfDB Architecture Corrections

Timestamp: 2026-12-06_17-53-56 (2026-12-06 17:53:56 +05:30)
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit: 9d3b87e3d87c46d9f7e50847504037e1e287fe59

This document answers one question. Which notes in the earlier gap register
and plan are wrong against the current Rust source.

The answer is short. Seven notes are wrong. The wrong notes come from reading
Markdown summaries and from reading only the Topological Query Language (TQL)
executor. The Rust code has a graded cell poset, a fiber-bundle stalk,
partition and sharding layers, a gluing consensus layer, and a replication
frame layer. Each correction below names the module and the symbol that prove
it.

A correction does not add a feature. It changes the cause text and the layer
text in the gap register. The gap rows remain gaps where the query surface
still cannot compute the result.

---

## 1. The corrected claims

Table 1 answers which earlier claim is wrong. Each row is one claim. Each
column is the claim, the code proof, and the corrected statement.

| # | Earlier claim | Code proof | Corrected statement |
|---|---|---|---|
| C1 | ShelfDB has no fiber bundle. | `sheaf-core/src/stalk/bundle.rs` defines `StalkBundle` with a discrete part and a continuous part. `discrete.rs` holds `[u8;16]`. `continuous.rs` holds `dim=4` and `[f32;4]`. | ShelfDB has a fiber-bundle stalk. The 16-byte discrete slab and the `f32` continuous stalk are the two fibers. |
| C2 | The cell complex is strictly two-level. | `sheaf-core/src/poset/cell.rs` defines a graded `Cell { id, dim }`. `poset/ordering.rs` has `can_be_face(face_dim < cell_dim)`. `poset/incidence.rs` generates virtual codim-1 faces for a k-cell that lists 0-cells. | The poset math is graded. Only the TQL executor `Local::load` requires every boundary face to have `dim == 0`. The limit is in the executor, not in the complex. |
| C3 | `sheaf-vcs/src/lca.rs` is a lowest-common-ancestor service. | The file header reads `logical collision avoidance and chronological writing (Pillar 10)`. It exposes `CollisionInspector`, `Route::Parallel`, and `Route::Chronological`. | `LCA` in `lca.rs` is logical collision avoidance. The SQL tree row G19 is a separate gap and must not cite this file. |
| C4 | The combined branch is a single-node engine with no distribution layer. | `sheaf-runtime/src/consensus/gluing.rs` defines `GluingCluster::agree`, which relaxes until `delta s = 0`. `sheaf-runtime/src/replication/frame.rs` encodes and decodes `SectionDelta` frames with CRC32. `sheaf-runtime/src/affinity.rs` pins partitions to cores. | The combined branch has a distribution layer. The TQL query path does not route across shards yet. The gap is wiring, not absence. |
| C5 | Declarative partition is absent and Binary Cellular Sheaf Format (BCSF) domains are only physical cache splits. | `sheaf-storage/src/bcsf/segment/sharding.rs` defines `SegmentSet::locate`. `sheaf-storage/src/bcsf/fiber_domain.rs` defines `FiberDomain`. `sheaf-runtime/src/nerve_partition_map.rs` defines `PartitionIndex`, a B+ tree over partition ranges with `lookup` and `floor`. | Partition and sharding exist at the segment, fiber-domain, and runtime-index layers. The missing part is a declarative partition clause in TQL. |
| C6 | The TQL model cannot hold a null. | `sheaf-app/src/model.rs` has `Value::Null`. `sheaf-app/src/tql_eval.rs` evaluates `IsNull`. | The model and evaluator hold a null. `ast::Lit` has no null, and `values()` requires every declared field. The first blocker is the grammar. |
| C7 | ShelfDB has no connectivity or cycle operator. | `sheaf-kernel/src/components.rs` defines `betti_zero` with union-find. `sheaf-vcs/src/h1.rs` reports a nonzero obstruction on a cycle. | The kernel computes H0 components and the VCS reports an H1 obstruction. The query surface does not wire these operators. |

---

## 2. Corrected gap rows

Table 2 answers which gap row text changes. Each row is one gap row. Each
column is the row id, the old cause text, and the corrected cause text.

| Row | Old cause text | Corrected cause text |
|---|---|---|
| G12 | TQL model cannot hold a null. | `ast::Lit` has no null and `values()` requires every declared field. `Value::Null` and `IsNull` already exist in the evaluator. |
| G16 | Boundary faces must be dim 0. | The TQL executor `Local::load` requires `dim == 0` for every boundary face. The poset and incidence layer supports graded composites and virtual codim-1 faces. |
| G19 | No ancestor path intersection. | No ancestor path intersection in TQL. `sheaf-vcs/src/lca.rs` is logical collision avoidance and is not an ancestor operator. |
| G22 | No cycle predicate over incidence. | No cycle predicate is wired to the query surface. `components::betti_zero` gives H0 components and `h1.rs` reports a cycle obstruction. |
| G50 | BCSF domains are physical cache splits. | No declarative partition clause in TQL. Physical partition exists in `SegmentSet`, `FiberDomain`, and the `PartitionIndex` B+ tree. |
| G57 | Single-node engine, no ring. | The TQL query surface has no cross-shard router. The combined branch has a partition index, a shard cover, gluing consensus, and replication frames. |

---

## 3. What stays a gap

Table 3 answers what the corrections do not remove. Each row is one item. Each
column is the item and the reason it stays.

| Item | Reason it stays |
|---|---|
| G01, G02, G03, G58 | The grammar has no `ORDER BY` and no `LIMIT` before this change. This session adds the grammar, executor, and test. |
| G16, G17, G18, G20, G21 | The TQL executor still requires `dim == 0` boundary faces. The graded poset is not wired to `Local::load`. |
| G19 | There is no ancestor operator on a tree. The `lca.rs` module does not provide one. |
| G50 | There is no declarative partition clause. The physical segment and shard layers exist but are not declared in TQL. |
| G57 | The query path does not route across shards. A single-node executor still cannot answer a cross-shard page. |
| G12 | `ast::Lit` has no null. The evaluator alone cannot insert or filter a null. |

---

## 4. Scope note: main branch and combined branch

Table 4 answers which modules exist on each branch. Each row is one module.
Each column is the module and its branch.

| Module | Branch |
|---|---|
| `sheaf-core`, `sheaf-kernel`, `sheaf-storage`, `sheaf-vcs` | Both `main` and `combined-stack-feature-improvement` |
| `sheaf-app` (TQL executor) | Combined branch |
| `sheaf-codec`, `sheaf-ingress`, `sheaf-kdb`, `sheaf-native` | Combined branch |
| `sheaf-vcs/src/sharding/*` | Combined branch |
| `sheaf-runtime/src/{nerve_partition_map,consensus,replication}` | Combined branch |
| `sheaf-storage/src/bcsf/segment/sharding.rs` | Combined branch |

The combined branch is ahead of `main`. A statement about the current system
must name the branch.

---

## 5. Evidence

Read commands. Each command is a Gortex read of an indexed Rust file.

1. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-core/src/stalk/bundle.rs"})`
2. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-core/src/poset/incidence.rs"})`
3. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-app/src/topological.rs"})`
4. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-vcs/src/lca.rs"})`
5. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-runtime/src/consensus/gluing.rs"})`
6. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-runtime/src/replication/frame.rs"})`
7. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-storage/src/bcsf/segment/sharding.rs"})`
8. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-runtime/src/nerve_partition_map.rs"})`
9. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-kernel/src/components.rs"})`
10. `read(operation:"file", target:{file:"sheaf-db/crates/sheaf-vcs/src/h1.rs"})`

Test gate for the first closed mechanism is in
`sheaf-db/crates/sheaf-app/tests/t_order_by.rs`. The command is
`cargo test -p sheaf-app --test t_order_by`. The result is 3 passed.

---

## 6. References

- `docs/reports/SHELFDB_TRANSFORMATION_GAPS_2026-12-06_17-01-30.md` (the register to correct).
- `docs/design/SHELFDB_TRANSFORMATION_GAP_IMPLEMENTATION_PLAN_2026-12-06_17-01-30.md` (the plan to correct).
- `SKELETON.md` (the source of truth for the code).
