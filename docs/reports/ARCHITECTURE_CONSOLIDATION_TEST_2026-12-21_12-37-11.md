# Architecture consolidation test 2026-12-21_12-37-11

Timestamp: 2026-12-21 12:37:11 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base commit: 37fd71dcd748883b1ce84910758cac80b5d9d677.
Consolidated architecture: `CONSOLIDATED_ARCHITECTURE_2026-12-21_12-16-43.md`.
Complexity file: `docs/design/COMPLEXITY_ANALYSIS.md`.

Result: The consolidated architecture was tested against the distributed database requirements. The core three data placement features are present. Coordination, correctness under failure, distributed transactions, logical time, anti entropy, and the full query pipeline are missing. The new direct address metadata index resolves a dense key in constant time and beat binary search by 7.393 times on real frozen customer keys.

Table 1 answers this question: which distributed database requirements are present? Rows are requirements from the supplied model. Columns are the requirement, the current state, and the status.

| Requirement | Current state | Status |
|---|---|---|
| Partitioning | Range, hash, and time helpers pass on frozen rows. No Topological Query Language partition clause case | Present in part |
| Sharding | Four shard cover, manifest, ghost sidecar, and fan out pass | Present |
| Replication | Write ahead log replay recovers the baseline over loopback transport | Present |
| Consensus protocols | Local boundary agreement is Agreed. No Raft, Paxos, or view stamped replication | Missing |
| Leader election and leases | No leader or lease implementation | Missing |
| Gossip and failure detection | No cluster membership or SWIM style detector | Missing |
| Quorums | No read or write quorum path | Missing |
| Consistency models | Local agreement only. No cross node linearizability case | Present in part |
| Distributed transactions and atomic commit | No two phase commit, Percolator, or Calvin path | Missing |
| Isolation levels | No cross shard snapshot or serializable case | Missing |
| Time and ordering | Write ahead log sequence exists. No Lamport, vector, hybrid logical, or TrueTime clock | Present in part |
| Conflict resolution | Cohomological obstruction detection exists. No last write wins or conflict free replicated data type | Present in part |
| Consistent hashing and virtual nodes | Hash partition route exists. No virtual node migration | Present in part |
| Dynamic splitting and rebalancing | No hot shard split or migration | Missing |
| Request routing and metadata plane | Partition route and shard manifest work in process. No external placement service | Present in part |
| Query pushdown | Query executes on the local engine. No shard side filter pushdown case | Missing |
| Data shuffling and distributed joins | Pullback join is local. No broadcast or repartition join | Missing |
| Two phase aggregation | Shard outputs merge at the coordinator. No partial aggregate pushdown | Present in part |
| Write ahead logging and checkpointing | Write ahead log exists. Checkpointing is absent | Present in part |
| Anti entropy and read repair | No Merkle tree or background scrubbing | Missing |
| Backpressure and rate limiting | Bounded ring design exists. Production stage pipeline is not wired | Present in part |
| Idempotency and deduplication | Sequence numbers exist. No retry deduplication gate | Present in part |

Table 2 answers this question: what does the direct metadata index change in complexity terms? Rows are structures. Columns are the structure, the resolve complexity, and the evidence.

| Structure | Resolve complexity | Evidence |
|---|---|---|
| Direct address metadata index, dense keys | Constant time | One slot lookup by key in `DenseMetadataIndex::resolve` |
| Ordered metadata binary search | Logarithmic time | Binary search over `SequentialArena::metadata` |
| B tree style index | Logarithmic time | Baseline class named in `docs/design/COMPLEXITY_ANALYSIS.md` |
| Direct index sparse fallback | Hash lookup with a reported cause | `fallback_used` and `fallback_reason` return the named cause |
| Sequential scan over payloads | Linear time | `scan_sequential` walks metadata once |

1. The real key test used one hundred customer rows. The direct index had 101 slots.
2. Binary search took 1484389600 nanoseconds over 100000 loops. Direct address lookup took 200779300 nanoseconds over the same loops.
3. The measured ratio was 7.393. This is a host measurement, not an asymptotic proof.
4. The sparse fallback test inserted a key above the declared bound. The index reported the named cause. No silent fallback occurred.

Table 3 answers this question: which commands verified the architecture? Rows are commands. Columns are the command and the observed result.

| Command | Observed result |
|---|---|
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_import_paths_p4_p5` | 2 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test direct_gluing_agreement` | 1 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_distributed` | 1 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_sequential_layout` | 1 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_direct_metadata -- --nocapture` | 2 passed, 0 failed. Ratio 7.393 |

Raw logs are under `sheaf-db/results/checklist_closure_2026-12-21_11-07-34/logs/` with the prefix `arch_`.

WARNING: The direct address index beats binary search for dense keys. It does not prove ShelfDB beats every database on every operation. The complexity file records mixed verdicts and one asymptotic loss.

NOTE: The bounded ring and leaderless coordination pieces remain design or missing work. Do not count them as present.
