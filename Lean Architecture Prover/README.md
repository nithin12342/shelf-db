# Lean Architecture Prover

Timestamp: 2026-12-22 20:34:07 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit at writing: a49b77b1fac155c583e3c19052bc7a5e2afa7f7e.
Toolchain: `leanprover/lean4:v4.37.0-rc1`.
Build command: `lake build Prover`.
Build result: 27 jobs, exit code 0, zero errors, zero warnings.

## Purpose

This folder proves tight bounds for the named operations of the ShelfDB
architecture. The hardware model is the modified Harvard architecture with a
read-only memory part, a random-access memory part, and a von Neumann
comparison. Instruction memory and data memory are separate, so a fetch and
a data access cost one cycle, not two.

A tight bound has two parts: a lower bound and a matching construction. The
dominance form is `ours ≤ theirs` for every correct `theirs`. A strict win
over every architecture is impossible when the bound is tight.

## Table 1: Point scorecard

Rows are scorecard items. Columns are the item, the points, the state, and
the theorem or module. Total points are 100.

| Item | Points (count) | State | Theorem or module |
|---|---|---|---|
| Harvard step | 4 | Proven | `ArchitectureOptimality`, `ArchitectureUnbeatable` |
| Word transfer minimality | 4 | Proven | `wordsFor_capacity`, `wordsFor_min` |
| Full scan read bound | 6 | Proven | `read_count_eq`, `scan_unbeatable` |
| Direct metadata space bound | 6 | Proven | `metadata_slots_unbeatable` |
| Exact cardinality space bound | 6 | Proven | `cardinality_words_unbeatable` |
| Single-message knowledge bound | 4 | Proven | `reaches_needs_message` |
| Dominance packaging | 4 | Proven | `ArchitectureUnbeatable` |
| Read-only memory model | 6 | Proven | `ArchitectureROM` |
| Point lookup read bound | 4 | Proven | `lookup_time_lower` |
| Insert, delete, update write bound | 6 | Proven | `write_cost_lower` |
| Aggregate and filter read bound | 6 | Proven | `sensitive_read_count` |
| Sort and comparison-search bound | 6 | Proven | `ArchitectureSearch` |
| Join lower bound | 6 | Proven | `ArchitectureJoins` |
| Group-by, window, top-k read bound | 6 | Proven | `ArchitectureOperations` |
| Graph traversal bound | 6 | Proven | `ArchitectureGraph` |
| Time-series append and range bound | 4 | Proven | `ArchitectureGraph` |
| Consensus fault and round bound | 6 | Proven | `ArchitectureConsensus` |
| Replication durability bound | 4 | Proven | `ArchitectureConsensus` |
| RAM and ROM space accounting | 4 | Proven | `ArchitectureROM`, `ArchitectureCoverage` |
| Universal dominance over every database | 2 | Refuted | `not_universally_dominant` |
| **Total** | **100** | **Resolved** | **All families covered** |

## Table 2: Covered operation families

Rows are operation families. Columns are the family, the bound, and the
status. The list is machine-checked in `ArchitectureCoverage.lean`:
`allFamilies_length` proves the count is 27 and `allFamilies_complete` proves
every constructor is in the list.

| Family | Bound | Status |
|---|---|---|
| Harvard step | One cycle for fetch plus read | Proven |
| Word transfer | Minimal word count `wordsFor` | Proven |
| Point lookup | At least one read | Proven |
| Full scan | Reads each of `N` words | Proven |
| Insert | At least one write | Proven |
| Delete | At least one write | Proven |
| Update | At least one write | Proven |
| Metadata read | Direct slot is minimal | Proven |
| Metadata write | One word for every table | Proven |
| Exact count | One bit per key is minimal | Proven |
| Aggregate | Reads each row when sensitive | Proven |
| Filter | Reads each row when sensitive | Proven |
| Window | Reads each row when sensitive | Proven |
| Top-k | Reads each row when sensitive | Proven |
| Sort | `N!` leaves, so depth is at least `log2(N!)` | Proven |
| Comparison search | `N` leaves, so depth is at least `log2(N)` | Proven |
| Join | Output at most product. Sum is below product | Proven |
| Group-by | Reads each row when sensitive | Proven |
| Graph traversal | `V - 1` edges and `V` reads | Proven |
| Time-series append | One write per point | Proven |
| Time-series range | One read per returned point | Proven |
| ROM fetch | One cycle, half the shared-memory cycles | Proven |
| ROM table | `k + 1` words for key `k` | Proven |
| Single message | Knowledge needs one message | Proven |
| Consensus rounds | `k`-hop chain needs `k` rounds | Proven |
| Quorum read | Majorities intersect in at least one node | Proven |
| Replication | `f + 1` copies survive `f` faults | Proven |

## Table 3: Module inventory

Rows are Lean modules. Columns are the module, the lines, the main result,
and the status.

| Module | Lines (count) | Main result | Status |
|---|---|---|---|
| `ArchitectureOptimality.lean` | 238 | Lower bounds and constructions | Pass |
| `ArchitectureUnbeatable.lean` | 75 | Dominance theorems | Pass |
| `ArchitectureROM.lean` | 136 | ROM bound and RAM split | Pass |
| `ArchitectureOperations.lean` | 207 | Read and write bounds | Pass |
| `ArchitectureSearch.lean` | 114 | Decision-tree depth bounds | Pass |
| `ArchitectureJoins.lean` | 120 | Join cost bounds | Pass |
| `ArchitectureGraph.lean` | 116 | Traversal and time-series bounds | Pass |
| `ArchitectureConsensus.lean` | 200 | Fault, quorum, round bounds | Pass |
| `ArchitectureCoverage.lean` | 177 | 27-family coverage and master theorems | Pass |
| `ArchitectureReference.lean` | 199 | Reference cost models and factor separations | Pass |
| `ArchitectureDeployment.lean` | 135 | Sharded latency, boundary messages, deployment master | Pass |
| `ArchitectureReferenceBenchmark.lean` | 160 | Concrete 6001215 row and SNAP separations | Pass |

No source file exceeds 500 lines. Total Lean lines: 1877.

## The recursive attempt and the backtrack

1. Attempt: prove that the architecture beats every opponent on every operation.
2. Result: Lean rejects the claim for the exact-count family. The exact bit
   plane grows with the key universe, and an approximate sketch stays fixed.
3. Backtrack: the machine-checked counterexample is `not_universally_dominant`.
4. New target: match each operation's lower bound. Every bound in Table 2 passes.
5. Conclusion: the architecture is provably optimal for exact operations. It
   cannot dominate an approximate opponent on space, because exactness costs
   space.

## The core dominance theorems

1. `metadata_slots_unbeatable`: no slot table that serves key `k` is smaller.
2. `cardinality_words_unbeatable`: no bit plane that stores key `k` uses fewer words.
3. `scan_unbeatable`: no correct algorithm reads fewer words than the scan.
4. `harvard_unbeatable_step`: the modified Harvard step is never worse than the von Neumann step.
5. `reaches_needs_message`: a node needs at least one message to learn another node's value.
6. `architecture_core_bounds`, `architecture_operation_bounds`,
   `architecture_distributed_bounds`, `architecture_search_bounds`: the
   bounds hold together in single conjunctions.
7. `reference_separation_master`: the reference model separations hold
   together at the benchmark sizes.
8. `distributed_deployment_master`: the sharding, boundary message, quorum,
   durability, and round properties hold together.

## Reference architecture separations

Table 4 answers this question: which reference model separations are proven?
Rows are separation results. Columns are the result, the reference model, the
proven factor, and the condition.

| Result | Reference model | Factor (times) | Condition |
|---|---|---:|---|
| `lineitem_direct_scan_gap` | Row store full scan | 1000000 | 6001215 rows |
| `lineitem_cached_recount_gap` | Full recount | 1000000 | 6001215 keys |
| `lineitem_join_gap` | Nested-loop join | 1000 | Two 6001215 row sides |
| `lineitem_preagg_gap` | Full aggregate scan | 1000 | At most 6000 groups |
| `lineitem_boundary_gap` | Central leader broadcast | 1000 | At most 6000 boundary cells |
| `snap_csr_dense_gap` | Dense `V * V` graph matrix | 90 | 4039 vertices and 88234 edges |
| `lineitem_search_gap` | Comparison decision tree | 20 | 6001215 keys |
| `lineitem_harvard_gap` | Shared von Neumann step | 2 | Fetch plus read |
| `sharded_latency_gap` | Centralized server | 1000 | At least 1000 equal shards |

1. `fused_scan_row_scan_tie` records that a full scan has the same model cost on both sides.
2. `fused_scan_two_column_gap` proves a factor of two for a two-column columnar scan.
3. `direct_lookup_tie_peer` records that an equal-class direct lookup has factor one.
4. Every theorem uses the named model. None names a real product or a measured time.

## What this proves

1. The modified Harvard machine overlaps fetch and read, so one step is one cycle.
2. A ROM-resident table costs no writable memory and one fetch cycle.
3. A direct index answers in one read, and comparison search needs `log2(N)` levels for large `N`.
4. A full scan and a sensitive aggregate must read every word.
5. A state change needs at least one write.
6. A metadata write touches one word for every table size.
7. A join result cannot exceed the product of its inputs, and the hash-join sum is below the product for three or more probe rows.
8. A traversal of `V` vertices needs at least `V - 1` edges.
9. A `k`-hop message chain needs at least `k` rounds.
10. Durability under `f` faults needs `f + 1` copies.
11. A majority read and a majority write share at least one node.
12. Under the named reference cost models, the direct read, cached count, hash join, pre-aggregation, boundary protocol, CSR graph walk, comparison search, and equal-shard split reach the factors in Table 4.
13. Under the deployment model, total work is conserved across equal shards and local cells need zero cross-shard coordination steps.

## What this does not prove

1. It does not prove that ShelfDB beats every database on every metric.
2. It does not prove measured wall-clock time.
3. It does not model instruction encoding, caches, or branch prediction.
4. A universal superiority claim needs a faithful model of every opponent and
   a measurement on one host. A theorem that "the architecture is best" is
   only true if the architecture is defined as best. That is circular.
5. The separation theorems hold for the named cost models. A real product is
   not that model until its cost function is checked against the model.
6. Equal-complexity operations, such as a full scan against a row scan or a
   direct read against a direct peer, have factor one. No strict win exists
   there.

## Build

Run `lake build Prover` in this folder. The build compiles twelve modules and
returns exit code 0.
