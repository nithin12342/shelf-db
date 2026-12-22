# Architecture investigation consolidated 2026-12-22_21-15-04

Timestamp: 2026-12-22 21:15:04 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit at writing: e772f650076c9879bf1c9a4f1e13967011d9729f.
Source investigation file: `CONSOLIDATED_ARCHITECTURE_2026-12-21_12-16-43.md`.
Formal model: `Lean Architecture Prover/ArchitectureInvestigation.lean`.
Build command: `lake build Prover` from `Lean Architecture Prover`.
Build result: 39 jobs, exit code 0, zero errors, zero warnings.

## Result

The consolidated architecture model is formalized in Lean. The proofs cover the
segment layout, incidence, direct metadata, sparse fallback, sequential arena,
sharding gluing, four-shard fanout, write-ahead log replay, replica durability,
and the benchmark cost separations. The Rust-to-Lean verification Lean files
under `sheaf-db/proofs/after-code-lean-verification` are not changed.

## 1. Architecture spine

```text
[Binary cellular sheaf segment]
        |
        v
[Metadata layer: direct index and ordered metadata]
        |
        v
[Sequential byte arena]
        |
        v
[Shard cover and local sections]
        |
        v
[Global section and four-shard fanout]
        |
        v
[Write-ahead log and replicas]
        |
        v
[Cost and space bounds]
```

## 2. Investigation claims and formal status

Table 1 answers this question: which consolidated architecture claim is proved
in Lean? Rows are architecture claims. Columns are the claim, the Lean
theorem, and the status.

| Claim | Lean theorem | Status |
|---|---|---|
| Segment offsets are sorted and match the cell count | `SegmentWellFormed`, `sampleSegment_wellFormed` | Proven |
| Segment index is sorted and matches the cell count | `SegmentWellFormed`, `sampleSegment_wellFormed` | Proven |
| Incidence stays down closed | `IncidenceDownClosed`, `sampleSegment_downClosed` | Proven |
| Direct metadata resolves a dense key from one slot | `resolve_direct_of_slot`, `sample_direct_resolve` | Proven |
| A key above the dense bound reports a sparse fallback | `sparse_fallback_is_explicit`, `sparse_fallback_not_missing` | Proven |
| Existing arena slices survive a byte append | `arena_append_bytes_slice` | Proven |
| Appending at the layout end keeps contiguity | `contiguousFrom_append` | Proven |
| Metadata keys stay ordered after a larger key append | `arena_append_entry_keysOrdered` | Proven |
| Pairwise overlap agreement gives a global section | `gluing_exists` | Proven |
| The global section is unique on covered cells | `gluing_unique` | Proven |
| Pairwise agreement leaves no conflict | `no_conflicts_of_pairwise` | Proven |
| Four shards equal the unsharded filter result | `four_shard_fanout` | Proven |
| WAL replay distributes over log concatenation | `replay_append` | Proven |
| An invalid tail leaves the last valid state | `replayValid_ignores_invalid_tail` | Proven |
| More replicas than faults leaves one live copy | `survivors_positive` | Proven |
| All layer invariants hold together | `architecture_structure_master` | Proven |
| All benchmark cost separations hold together | `architecture_cost_master` | Proven |
| Structure and cost hold as one theorem | `architecture_investigation_master` | Proven |
| A concrete sample architecture satisfies every layer | `sampleArchitecture_proved` | Proven |
| Direct kernel bypass exists on this host | Not in the model | Unsupported |
| Physical cache placement exists in this runtime | Not in the model | Unsupported |
| Multi-host execution exists in this runtime | Not in the model | Unsupported |
| Full stage pipeline is wired in production | Not in the model | Missing |

## 3. Layer invariants

Table 2 answers this question: what does each architecture layer own? Rows are
layers. Columns are the layer, the owner, the invariant, and the Lean status.

| Layer | Owner | Invariant | Lean status |
|---|---|---|---|
| Topology | `TopologyCore` | Incidence stays down closed | Proven in model |
| Payload and morphism | `StalkMorphism` | Discrete and continuous dimensions match | Proven in model |
| Binary segment | `StorageEngine` | Offsets and index stay sorted and match cells | Proven in model |
| Metadata | `DenseMetadataIndex` | Dense key resolves, sparse key reports fallback | Proven in model |
| Sequential layout | `SequentialTierLayout` | Payload stays contiguous, keys stay ordered | Proven in model |
| Sharding | `DistributedEngine` | Overlap agreement gives a unique global section | Proven in model |
| Replication | `WalBackend` | Replay is sequential and a torn tail is ignored | Proven in model |
| Cost and space | `Lean Architecture Prover` | Bounds and reference separations hold | Proven in model |

## 4. Module inventory

Table 3 answers this question: which Lean module proves which part? Rows are
modules. Columns are the module, the lines, the main result, and the status.

| Module | Lines (count) | Main result | Status |
|---|---:|---|---|
| `ArchitectureSpine.lean` | 197 | Segment, stalk, and incidence invariants | Pass |
| `ArchitectureMetadata.lean` | 171 | Direct index and explicit sparse fallback | Pass |
| `ArchitectureSequential.lean` | 160 | Contiguous arena and slice preservation | Pass |
| `ArchitectureSharding.lean` | 208 | Gluing, uniqueness, and four-shard fanout | Pass |
| `ArchitectureReplication.lean` | 144 | WAL replay and replica durability | Pass |
| `ArchitectureInvestigation.lean` | 130 | Master structure and cost theorem | Pass |

1. No Lean file in the prover folder exceeds 500 lines.
2. The prover folder has 18 Lean modules and 2442 Lean lines.
3. The build uses `leanprover/lean4:v4.37.0-rc1`.
4. The new modules have no `sorry`, no `axiom`, no `admit`, and no `native_decide`.
5. `#print axioms` for the master theorems lists only `propext`, `Classical.choice`, and `Quot.sound`.

## 5. What the model proves

1. A segment has sorted offsets and a sorted index with one entry per cell.
2. Every boundary identifier is at most its cell identifier.
3. A dense metadata key resolves from its direct slot in one step.
4. A key at or above the dense bound returns a named sparse fallback.
5. A byte append leaves every existing payload slice unchanged.
6. An entry at the layout end keeps the arena contiguous.
7. Pairwise overlap agreement gives one global section and zero conflicts.
8. Four shards return the same filtered rows as the unsharded table.
9. WAL replay of a concatenated log equals sequential replay of both parts.
10. An invalid log tail leaves the last valid state unchanged.
11. More replicas than faults leaves at least one live copy.
12. The benchmark reference separations hold at the named model sizes.

## 6. What the model does not prove

1. The model does not prove measured wall-clock time on this host.
2. The model does not prove that ShelfDB beats every database on every metric.
3. The model does not prove that missing distributed features exist in code.
4. The model does not prove that a real product matches a named cost model.
5. The model does not model instruction encoding, caches, or branch prediction.

```text
[Architecture investigation file] --> [Formal model in Lean]
        |
        +--> [Structure master theorem]
        +--> [Cost master theorem]
        +--> [Investigation master theorem]
        +--> [Concrete sample architecture witness]
        |
[Build gate] --> lake build Prover --> 39 jobs, exit code 0
```

WARNING: Do not treat the model proofs as measured performance evidence. The proofs hold for the named Lean model.

NOTE: The protected archive stayed excluded from all scans, reads, and edits.

NOTE: The Rust-to-Lean verification Lean files under `sheaf-db/proofs/after-code-lean-verification` stayed unchanged.
