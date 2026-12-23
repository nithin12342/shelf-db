# Lean Architecture Prover

Timestamp: 2026-12-23 14:15:00 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit at writing: 77a1a6063a654033deff2203ceb5c22ce6a65578.
Toolchain: `leanprover/lean4:v4.37.0-rc1`.
Build command: `lake build Prover`.
Build result: 51 jobs, exit code 0, zero errors, zero warnings.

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
| `ArchitectureSpine.lean` | 197 | Segment, stalk, and incidence invariants | Pass |
| `ArchitectureMetadata.lean` | 171 | Direct index and explicit sparse fallback | Pass |
| `ArchitectureSequential.lean` | 160 | Contiguous arena and slice preservation | Pass |
| `ArchitectureSharding.lean` | 208 | Gluing, uniqueness, and four-shard fanout | Pass |
| `ArchitectureReplication.lean` | 144 | WAL replay and replica durability | Pass |
| `ArchitectureInvestigation.lean` | 130 | Master structure and cost theorem | Pass |
| `ArchitectureCostModels.lean` | 213 | Exact `TimeM`, `IOM`, and `SpaceM` counters | Pass |
| `ArchitectureSpaceAccounting.lean` | 234 | Four-bucket space model and two-copy counterexample | Pass |
| `ArchitecturePointLookup.lean` | 291 | Parameterized point-lookup time, I/O, and space bounds | Pass |
| `ArchitectureProofPacket.lean` | 106 | Master proof-packet conjunction | Pass |
| `ArchitectureMetadataOptimality.lean` | 253 | Pure metadata optimality (no hardware model) | Pass |
| `ArchitectureDistributedMetadata.lean` | 244 | Distributed metadata redesign, routing, gluing, separations | Pass |

No source file exceeds 500 lines. Total Lean lines: 4228.

## Architecture investigation formalization

Table 4 answers this question: which architecture investigation layer is proved
by which Lean theorem? Rows are architecture layers. Columns are the layer,
the invariant, the theorem, and the status.

| Layer | Invariant | Theorem | Status |
|---|---|---|---|
| Segment offsets and index | Sorted offsets and index match the cells | `SegmentWellFormed`, `sampleSegment_wellFormed` | Pass |
| Incidence | Every boundary id is at most the cell id | `IncidenceDownClosed`, `sampleSegment_downClosed` | Pass |
| Direct metadata | A filled dense slot resolves to its entry | `resolve_direct_of_slot`, `sample_direct_resolve` | Pass |
| Sparse metadata | A key above the bound reports a sparse fallback | `sparse_fallback_is_explicit`, `sparse_fallback_not_missing` | Pass |
| Sequential arena | Existing slices survive a byte append | `arena_append_bytes_slice` | Pass |
| Contiguous layout | Appending at the layout end keeps contiguity | `contiguousFrom_append` | Pass |
| Ordered metadata | Appending a larger key keeps key order | `arena_append_entry_keysOrdered` | Pass |
| Shard gluing | Pairwise overlap agreement gives a global section | `gluing_exists` | Pass |
| Gluing uniqueness | Every global section agrees on covered cells | `gluing_unique` | Pass |
| Conflict freedom | Pairwise agreement leaves no conflict | `no_conflicts_of_pairwise` | Pass |
| Four-shard fanout | Four shards equal the unsharded filter result | `four_shard_fanout` | Pass |
| WAL replay | Replay distributes over log concatenation | `replay_append` | Pass |
| Torn tail | An invalid tail leaves the last valid state | `replayValid_ignores_invalid_tail` | Pass |
| Replica durability | More replicas than faults leaves one live copy | `survivors_positive` | Pass |
| Master structure | All layer invariants hold together | `architecture_structure_master` | Pass |
| Master cost | All reference separations hold together | `architecture_cost_master` | Pass |
| Investigation master | Structure and cost hold as one theorem | `architecture_investigation_master` | Pass |
| Concrete witness | A sample architecture satisfies every layer | `sampleArchitecture_proved` | Pass |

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

Table 5 answers this question: which reference model separations are proven?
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
12. Under the named reference cost models, the direct read, cached count, hash join, pre-aggregation, boundary protocol, CSR graph walk, comparison search, and equal-shard split reach the factors in Table 5.
13. Under the deployment model, total work is conserved across equal shards and local cells need zero cross-shard coordination steps.
14. Segment offsets and index lists stay sorted and match the cell count.
15. Direct metadata resolves dense keys from one slot, and keys above the bound report an explicit sparse fallback.
16. A sequential byte append leaves every existing slice unchanged, and appending at the layout end keeps the layout contiguous.
17. Pairwise overlap agreement gives a unique global section, leaves no conflict, and makes four shards equal the unsharded filter result.
18. WAL replay distributes over log concatenation, an invalid tail leaves the last valid state, and more replicas than faults leaves one live copy.
19. The three cost monads count Word-RAM steps, external-memory blocks, and peak RAM plus serialized bits exactly.
20. The parameterized dense point lookup separates from the named B-tree lower bound in time and I/O, and the update separates in I/O.
21. The four-bucket space model separates for one metadata copy and fails to separate for two metadata copies on the small payload.
22. The Rust scaling harness measured near-zero `N` slopes and near-one `d` and `v_max` slopes on the real safe Rust types.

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
7. The structural proofs cover the model in `ArchitectureInvestigation.lean`.
   They do not prove that every missing distributed feature exists in code.
8. The scaling harness measures the safe Rust fallback core. It does not
   measure the native C++23, Zig, or C11 tiers.
9. The framing and slack buckets in the measured JSON are zero because the
   in-memory `SequentialArena` holds no schema, boundary copies, or page slack.
10. The serialized disk byte value is a packed-size estimate, not an operating
    system disk I/O measurement.

## Parameterized cost-model proof packet

Table 6 answers this question: which cost-model result does each new module
prove? Rows are modules. Columns are the module, the result, and the status.

| Module | Result | Status |
|---|---|---|
| `ArchitectureCostModels.lean` | `TimeM`, `IOM`, and `SpaceM` bind laws and exact counters | Pass |
| `ArchitectureSpaceAccounting.lean` | Payload, framing, slack, and auxiliary RAM buckets | Pass |
| `ArchitecturePointLookup.lean` | Dense point lookup beats the named B-tree lower bound | Pass |
| `ArchitectureProofPacket.lean` | Three-model, 27-family, and space results hold together | Pass |

Table 7 answers this question: which parameters does the dense point-lookup
theorem expose? Rows are parameters. Columns are the parameter, the meaning,
and the use in the theorem.

| Parameter | Meaning | Use in the theorem |
|---|---|---|
| `n` | Key count | B-tree capacity bound `n ≤ capacity ^ height` |
| `k` | Output size | Operation-class family list and coverage count |
| `B` | Block size | External-memory payload block count |
| `M` | RAM budget | Direct index fit condition |
| `d` | Stalk dimension | Payload bytes per cell |
| `v_max` | Maximum cell size | Hidden sheaf blowup term in the space model |
| `D` | Nerve degree | Boundary-copy term in the framing bucket |
| `wordBytes` | Word size | Word-RAM payload word count |
| `capacity` | B-tree node capacity | Named B-tree baseline model |
| `height` | B-tree height | Baseline lower bound |

The dense point lookup proves three separate statements under the named model:
`point_lookup_time_gap` for Word-RAM steps, `point_lookup_io_gap` for block
reads, and `point_update_io_gap` for block writes. The space theorem
`space_one_copy_wins` holds for one metadata copy. The adversarial theorem
`space_two_copies_no_win` shows that two metadata copies remove the space win
for the small 16-byte payload.

## Scaling harness result

The Rust scaling harness is
`sheaf-db/crates/sheaf-app/tests/t_architecture_scaling_proof.rs`. It uses the
real safe Rust `SequentialArena` and `DenseMetadataIndex` types. It writes the
measured JSON report
`sheaf-db/results/ARCHITECTURE_SCALING_PROOF_2026-12-22_21-40-21.json`.

Table 8 answers this question: what log-log slope did each sweep measure?
Rows are sweeps. Columns are the sweep, the measured slope, the proven
exponent, and the status.

| Sweep | Measured slope | Proven exponent | Status |
|---|---:|---:|---|
| `N` direct resolve wall time | -0.014 | 0 | Pass |
| `N` direct read wall time | -0.003 | 0 | Pass |
| `N` binary resolve wall time | 0.078 | logarithmic | Pass |
| `d` direct read wall time | 0.848 | 1 | Pass |
| `d` direct resolve wall time | -0.018 | 0 | Pass |
| `v_max` direct read wall time | 0.919 | 1 | Pass |
| `v_max` payload bits | 1.000 | 1 | Pass |

The harness ran with `SHEAF_NATIVE_DISABLE=1` and the GNU Rust toolchain. The
fallback was observed and the named cause is the missing MSVC linker and the
GNU native link failure. The measured path is the safe Rust fallback core.

## Build

Run `lake build Prover` in this folder. The build compiles twenty-four modules
and returns exit code 0.
