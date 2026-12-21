# Plan 02: distributed correctness

Timestamp: 2026-12-21 13:00:42 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 9a74c164825694bf3caa64580d227626054b9745.
Bounded context: DistributedEngine.
Dependency: Plan 01.

Result: This plan closes the distributed database requirements that sharding, partitioning, and replication do not solve. It uses in process tests first. Cluster dependent cases stay BLOCKED until Plan 05 runs on GCP or AWS.

Table 1 answers this question: what is the implementation order? Rows are nodes. Columns are the node, the responsibility, and the local test gate.

| Node | Responsibility | Local test gate |
|---|---|---|
| COORD-01 | Local gluing consensus and certificate | Existing direct gluing agreement passes |
| COORD-02 | Leader term and lease token | Expired lease returns a named cause |
| COORD-03 | Quorum configuration R plus W greater than N | Quorum arithmetic rejects unsafe settings |
| COORD-04 | Gossip and failure detector model | Dead node detection on three in process peers |
| CONS-01 | Linearizable local log | Sequence order equals commit order |
| TX-01 | Two phase commit across two local shards | Abort after prepare leaves no partial write |
| TX-02 | Snapshot isolation over version store | Snapshot read excludes later writes |
| TIME-01 | Hybrid logical clock | Monotonic order across synthetic skew events |
| TIME-02 | Last write wins conflict resolution | Higher clock wins and tie breaks by node id |
| ROUTE-01 | Consistent hash with virtual nodes | Adding a node moves the predicted key range |
| ROUTE-02 | Hot shard split and rebalance | Hot shard splits by declared threshold |
| QUERY-01 | Filter and aggregate pushdown to shard | Shard result equals central execution |
| QUERY-02 | Broadcast and hash repartition join | Join rows equal local oracle |
| QUERY-03 | Two phase aggregation | Partial shard sums merge to the total |
| RES-01 | Checkpoint after N write ahead log records | Replay from checkpoint equals full replay |
| RES-02 | Merkle tree anti entropy check | One flipped byte returns a named mismatch |
| RES-03 | Bounded ring backpressure | Full ring blocks without dropping work |
| RES-04 | Request id deduplication | Replayed id applies once |

1. Add one production module per node. Keep each file below five hundred lines.
2. Call `change(operation:"impact")` before each indexed source edit.
3. After each edit, run `cargo check` and `cargo test` with the GNU fallback command.
4. Record compiler and runtime evidence in a result CSV.
5. Multi host cases return BLOCKED with `no multi-host cluster configured` until Plan 05 supplies peers.

Table 2 answers this question: which cases stay BLOCKED locally? Rows are cases. Columns are the case and the cause.

| Case | Cause |
|---|---|
| Multi host consensus | no multi-host cluster configured |
| Multi host leader election | no multi-host cluster configured |
| Network partition split brain test | no second host and no cluster configuration |
| Quorum over real nodes | no multi-host cluster configured |
| Cross shard transaction on real nodes | no second host and no cluster configuration |
| Anti entropy between real replicas | no multi-host cluster configured |

WARNING: An in process simulation proves local logic only. It does not prove network failure correctness. Plan 05 must run the cluster cases.

NOTE: This plan does not replace gluing consensus with Raft. It uses gluing agreement for local agreement and names the missing cluster gate.
