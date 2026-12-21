# Consolidated architecture 2026-12-21_12-16-43

Timestamp: 2026-12-21 12:16:43 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 2424156fc85f999c4e5d78f71349e72470372d1c.
Source of truth: `SKELETON.md`.
Reading index: `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json`.
Chronology: `docs/reports/MARKDOWN_CHRONOLOGY_2026-12-21_12-02-02/MARKDOWN_CHRONOLOGY_2026-12-21_12-02-02.md`.

Result: The mental model and the implemented architecture share the same spine. The system is a cellular sheaf database with a metadata layer, a binary segment format, fiber bundles, tier placement, and sharding. The gaps are direct kernel bypass, physical cache placement, multi-host execution, and the full stage pipeline. This file names what exists and what is missing.

## 1. Mental model in one diagram

```text
[Binary cellular sheaf format]
        |
        v
[Universal sheaf and categorical operators]
        |
        v
[Architectural improvement rounds and Lean proofs]
        |
        v
[Metadata layer: offsets, boundaries, partitions, ghosts, shards]
        |
        v
[Sequential memory layout across tiers]
        |
        v
[Fast retrieval by metadata resolve and direct offset]
        |
        v
[Operations and users]
```

The mental model states six claims. The next table tests each claim against the current code.

Table 1 answers this question: which mental model claims hold in the current code? Rows are claims. Columns are the claim, the current state, and the status.

| Claim | Current state | Status |
|---|---|---|
| The database starts from a binary cellular sheaf format | Binary cellular sheaf format owns segments, offsets, indices, boundaries, and stalks | Present |
| The design evolves into a universal sheaf | Topological Query Language defines cells, hypercells, morphisms, and topological operators | Present |
| Improvement rounds and Lean proofs make the design stronger | Lean builds 44 jobs with zero warnings. AOT contract gate passes six cases. Proofs cover query, fiber, storage, sharding, and tier contracts | Present in part |
| A metadata layer divides data for storage and retrieval | Shard manifest, ghost sidecar, partition sidecar, tier placement, and sequential metadata exist | Present |
| A Kafka like structure gives fast sequential access | The write ahead log, bounded rings, and process transport give an offset based log structure. Apache Kafka is not used | Present in part |
| A custom database file controls memory layers | Tier placement, tile budget, and the new sequential byte arena control logical placement. Physical cache placement is unavailable | Present in part |

## 2. Evolution of the architecture

1. The binary cellular sheaf format came first. It stored cells, boundaries, stalks, offsets, and indices in flat arrays.

2. The universal sheaf layer added cells, hypercells, morphisms, restrictions, and harmonic relaxation. Topological Query Language became the declarative surface.

3. Architectural improvement rounds measured the waste. The performance waste report and the theoretical best plan derived floors from hardware measurements. Four accumulator fusion and pre-folded fiber bundles closed the scan gap.

4. Lean proofs then checked axioms, rules, and production contracts. The ahead of time contract gate rejects unproved rules.

5. The metadata layer grew from segment offsets into partition sidecars, shard manifests, ghost stalks, and tier placement reports. This layer resolves where data is before the read.

6. The write path added a write ahead log, framed records, sharded replication, and loopback transport. The process transport uses bounded rings. This is the Kafka like shape in the mental model.

7. The newest layer is the custom sequential byte arena. It holds real payload bytes in one contiguous buffer. Metadata stays sorted by key. A resolve step finds a placement. A direct offset slice returns the bytes.

8. Hot key promotion gives a real contiguous copy in the faster logical tier. The measured random to sequential cost ratio was 17.730 on this host.

## 3. Current architecture by layer

Table 2 answers this question: what owns each architecture layer? Rows are layers. Columns are the layer, the owner, the invariant, and the status.

| Layer | Owner | Invariant | Status |
|---|---|---|---|
| Topology | TopologyCore | Incidence stays down closed and delta squared is zero | Present |
| Payload and morphism | StalkMorphism | Discrete and continuous dimensions match morphism signatures | Present |
| Binary segment | StorageEngine | Offsets and indices stay sorted and boundaries round trip | Present |
| Native math | SheafKernel | Kernel results match the dense oracle through a declared backend | Present with fallback gate |
| Query language | TQLCompiler | Production parser and executor accept both production schemas | Present |
| Execution and placement | EngineRuntime | Placed rows equal unpartitioned rows and tiles fit the probed budget | Present |
| Distributed behavior | DistributedEngine | Four shards equal unsharded output and conflicts stay empty | Present in part |
| Hardware tiers | HardwareChain | Each tier returns measured bytes or a named blocked cause | Present in part |
| Sequential layout | SequentialTierLayout | Payload bytes stay contiguous and metadata stays ordered by key | Present |

The data flow order in the source of truth is TopologyCore, StalkMorphism, StorageEngine, SheafKernel, Topological Query Language compiler, EngineRuntime, and DistributedEngine. Checklist work adds HardwareChain, DistributedGate, ApachePaths, OperationCorpus, and SequentialTierLayout.

## 4. Metadata layer and fast retrieval

The metadata layer resolves location before any payload read.

```text
[key] -> [ordered metadata] -> [placement: tier, offset, length]
                                      |
                                      v
                              [direct byte slice]
```

1. Segment metadata records cell dimension, boundary list, discrete fields, and stalk bytes.
2. Partition sidecars record generation, fingerprint, domains, and byte ranges.
3. Shard manifests record the cover, ghost count, and checksum.
4. Tier placement records the domain and core for a partition.
5. The sequential arena records tier, offset, length, and priority. Keys stay in ascending order.
6. A corrupt sidecar or manifest returns an explicit checksum error. No silent fallback exists.

## 5. Partition, sharding, replication, and distributed behavior

Table 3 answers this question: which distributed features exist? Rows are features. Columns are the feature, the observed result, and the status.

| Feature | Observed result | Status |
|---|---|---|
| Declarative partition | Range, hash, and time routes pass on frozen rows. No Topological Query Language partition clause case exists | Direct only |
| Four shard cover | One thousand vertices and nine hundred ninety nine edges form four shards | PASS |
| Ghost sidecar | Ghost count and checksum round trip. Corrupt sidecar returns a named error | PASS |
| Sharded fan out | Four shards return the same rows as the unsharded query with empty conflicts | PASS |
| Boundary gluing | Local agreement is Agreed with zero conflicts | PASS |
| Multi host agreement | No cluster is configured | BLOCKED with named cause |
| Write ahead log replication | Twelve deltas replay to the baseline over loopback transport | PASS as loopback proof |
| Remote direct memory access replication | No remote direct memory access device exists | BLOCKED with named cause |
| Distributed lock | No cluster is configured | BLOCKED with named cause |

Loopback transport is not remote direct memory access. One process is not a multi host test.

## 6. Horizontal slicing and vertical slicing

Horizontal slicing means splitting one stage of work into several parallel pieces. In this repository it means splitting the query pipeline into parse, build, match, solve, and emit stages. Each stage owns one thread and communicates through a bounded ring.

Vertical slicing means splitting one system into layers by responsibility. In this repository it means the bounded contexts in `SKELETON.md` and the file split rules that keep routing files free of business logic.

Table 4 answers this question: what is the state of each slicing form? Rows are slicing forms. Columns are the form, the intended benefit, the current state, and the status.

| Slicing form | Intended benefit | Current state | Status |
|---|---|---|---|
| Horizontal query pipeline | Overlap parse, build, match, solve, and emit across queries | Plan exists. Bounded ring and work item designs exist. Pipeline files are not wired into production | Missing |
| Horizontal data parallelism | Split one scan over several workers | Morton, fused multiply add, and parallel scan are wired into the production scan path | Present |
| Horizontal shard fan out | Run one query over four shards | Four shard fan out passes with empty conflicts | Present |
| Vertical layer split | Keep topology, payload, storage, kernel, query, runtime, and distributed logic separate | Seven bounded contexts exist in the source of truth | Present |
| Vertical component split | Keep routing files free of logic and split large components into service, types, validator, and utility files | The rule is active. No source file exceeds five hundred lines | Present |
| Bare metal tier split | Put math in C++23, storage in Zig, WAL in C11, orchestration in Rust, and proofs in Lean | Tier source files exist. Native kernel is not linked in this fallback host | Present in part |

## 7. Comparison with other database categories

The repository compared ShelfDB with relational, key value, document, wide column, graph, time series, and columnar engines. The results are mixed. Some scans and pre-folded joins win. Durable scalar writes and cold ingest lose to the strongest opponents.

The claim that ShelfDB beats every category is not supported by the committed results. The architecture has a path to the theoretical floors, but not every floor is reached.

1. Fused analytical scans reached or beat the measured scan floor.
2. Pre-folded joins beat raw relational joins when the bundle exists.
3. Durable single row writes remain slower than SQLite.
4. Cold ingest remains much slower than the disk floor.
5. Pure one dimensional slice filters remain slower than Kdb plus on one timer basis.
6. The optimizer to fiber execution bridge is wired now. Optimizer cost stays an estimate. It is not reported as measured execution time.

## 8. What is missing

Table 5 answers this question: what must be closed next? Rows are gaps. Columns are the gap, the named cause, and the next action.

| Gap | Named cause | Next action |
|---|---|---|
| Horizontal query pipeline | Stage files are planned but not wired | Implement the stage pipeline with the 64 byte work item and bounded rings. Verify output against the single threaded baseline |
| Direct kernel bypass | Linux io_uring interface is absent on this Windows host | Keep the named gate. Run on Linux with io_uring to earn PASS |
| Registered buffers | The C WAL library is not linked in this build | Link the native write ahead log library and rerun the registered buffer gate |
| Multi host execution | No second host and no cluster configuration | Configure peers and rerun the agreement gate |
| Remote direct memory access replication | No device exists | Run on a host with a remote direct memory access adapter |
| Physical cache placement | No direct processor cache placement interface exists in this runtime | Add a native tier interface or keep the named blocked cause |
| Solid state drive tier | No separate solid state drive tier is reported | Add a tier probe that distinguishes the solid state drive from nonvolatile memory express |
| Hard drive and magnetic tape | No hard drive and no tape device exist | Run on a host with those devices or keep the named blocked cause |
| Apache Kafka broker | No broker is configured | Configure a broker and rerun the sequential access probe |
| Full transformation closure | Forty eight gaps have direct function tests only | Add one Topological Query Language case and one oracle match per gap |
| SQLite equivalence oracle | No SQLite command program exists | Supply a real SQLite binary and rerun the nine equivalence cases |
| Native C++23 kernel | Fallback mode leaves the kernel unlinked | Build with the native kernel toolchain and rerun parity |

## 9. Decision rule for future work

1. Read `SKELETON.md` first. It is the source of truth.
2. Read `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json` before any historical report.
3. Treat a chronology copy as evidence, not as an editable source.
4. Do not count a mapping document, a module, or a compile only check as verification.
5. A row earns PASS only when a production function runs on real input and returns the frozen expected result.
6. Keep a declared fallback separate from a real native path. Report the cause.
7. Keep hardware use separate from the gate proof. Never label an absent device as PASS.
8. Update this file and `SKELETON.md` in the same change when the architecture changes.

WARNING: Do not claim that the system beats every database category. The committed results are mixed and some losses are architectural boundaries.

NOTE: The protected archive is excluded from every scan, read, search, and subagent task.

NOTE: This file is a consolidated mental model and gap map. It does not replace the source of truth or the verification reports.

## Test result 2026-12-21_12-37-11

1. The consolidated architecture was tested against the full distributed database model. The core three data placement features are present. Coordination, failure correctness, distributed transactions, logical time, anti entropy, and query pushdown are missing.
2. A direct address metadata index was added. Dense keys resolve in constant time. Sparse keys report a named fallback.
3. On one hundred real customer keys, direct lookup took 200779300 nanoseconds over 100000 loops. Binary search took 1484389600 nanoseconds. The measured ratio was 7.393.
4. Full evidence is in `docs/reports/ARCHITECTURE_CONSOLIDATION_TEST_2026-12-21_12-37-11.md`.

WARNING: Constant time metadata resolve does not prove universal superiority. Complexity verdicts remain mixed.

## Distributed requirement detail 2026-12-21_12-48-13

Table 8 answers this question: which distributed database requirements are present? Rows are requirements from the supplied model. Columns are the requirement and the status.

| Requirement | Status |
|---|---|
| Partitioning | Present in part |
| Sharding | Present |
| Replication | Present |
| Consensus protocols | Missing |
| Leader election and leases | Missing |
| Gossip and failure detection | Missing |
| Quorums | Missing |
| Consistency models | Present in part |
| Distributed transactions and atomic commit | Missing |
| Isolation levels | Missing |
| Time and ordering | Present in part |
| Conflict resolution | Present in part |
| Consistent hashing and virtual nodes | Present in part |
| Dynamic splitting and rebalancing | Missing |
| Request routing and metadata plane | Present in part |
| Query pushdown | Missing |
| Data shuffling and distributed joins | Missing |
| Two phase aggregation | Present in part |
| Write ahead logging and checkpointing | Present in part |
| Anti entropy and read repair | Missing |
| Backpressure and rate limiting | Present in part |
| Idempotency and deduplication | Present in part |

Table 9 answers this question: what did the metadata complexity test return? Rows are items. Columns are the item, the result, and the status.

| Item | Result | Status |
|---|---|---|
| Direct address slots for one hundred real keys | 101 | Measured |
| Binary search time over 100000 loops | 1484389600 nanoseconds | Measured |
| Direct address time over 100000 loops | 200779300 nanoseconds | Measured |
| Direct to binary speed ratio | 7.393 times | Derived |
| Sparse fallback key | 1000001 | Measured |
| Sparse fallback reason | Exceeds the declared direct address bound | PASS |

1. The direct address index resolves dense keys in constant time. Binary search over ordered metadata is logarithmic.
2. Sparse keys use an explicit hash fallback. The fallback reports its named cause. No silent fallback exists.
3. Five architecture tests passed on real data. The tests covered sharding, gluing, multi host gates, sequential layout, and direct metadata.
4. The complexity result was appended to `docs/design/COMPLEXITY_ANALYSIS.md`.
5. The full matrix is in `docs/reports/ARCHITECTURE_CONSOLIDATION_TEST_2026-12-21_12-37-11.md`.

NOTE: The table numbers continue the numbering in the earlier section of this file.
