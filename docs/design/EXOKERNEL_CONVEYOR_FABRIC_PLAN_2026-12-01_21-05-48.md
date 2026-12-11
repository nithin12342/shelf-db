# Exokernel Conveyor Fabric Implementation Plan

**Timestamp:** 2026-12-01_21-05-48 +05:30
**Remote:** origin https://github.com/nithin12342/shelf-db.git
**Branch:** combined-stack-feature-improvement
**Top commit at writing:** 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
**Plan state:** planning only. This document changes no production code.

---

## 1. Answer

This plan turns the proposed distributed conveyor fabric into 31 nodes in 8 phases. The plan has six bounded contexts. 26 nodes run on this host. 5 nodes need RDMA hardware and report `unsupported` here with a named cause. The optional accelerator tier has 4 nodes and stays behind an explicit scope decision.

The plan does not replace the existing distributed code. It extends it. The branch already has these parts:

- `crates/sheaf-runtime/src/replication/` with a TCP adapter, an RDMA port, and an honest `unsupported` adapter.
- `crates/sheaf-runtime/src/consensus/gluing.rs` with a deterministic boundary relaxation.
- `crates/sheaf-storage/src/bcsf/cover.rs` with a greedy cover.
- `native/rdma-c/src/rdma.c` with a verbs path behind `SHEAF_HAVE_LIBIBVERBS`.
- `crates/sheaf-runtime/src/pin.rs` and `affinity.rs` with pinning primitives.

The missing part is the fabric itself. No production path moves 4 KB micro-tiles between two real processes. No production path registers a 1 GB arena with a device. No production path runs gluing agreement over a network. This plan builds those paths.

### 1.1 Host baseline at plan time

These rows are environment facts. They are not measurements.

| Item | Value | Meaning for this plan |
|---|---|---|
| Processor | AMD Ryzen 3 7320U, 4 cores, 8 logical processors | Enough for two-process loopback tests |
| Memory | 5.7 GB | Enough for a 1 GB arena test, not for a cluster |
| Operating system | Windows, win32 | No `io_uring`, no eBPF, no `MAP_HUGETLB` |
| Graphics | AMD Radeon integrated, no NVIDIA device visible | No CUDA, no TMA, no HBM test |
| RDMA device | None known in this session | Every RDMA data-path node is hardware-gated |
| 1 GB huge pages | Not probed yet | CF-02 must record the real result |

CAUTION: Do not report a loopback result as an RDMA result. The wire is TCP. The numbers are TCP numbers.

---

## 2. Scope

### 2.1 In scope

1. Pillar 7 gaps F-29 to F-34 from `results/CONSOLIDATED_FEATURE_INVENTORY_2026-11-22.md`.
2. Dual-mode operation with an explicit capability gate.
3. A 4 KB micro-tile conveyor with credit-based flow control.
4. Open cover sharding and ghost stalks at boundary intersections.
5. Sheaf gluing agreement without a Raft vote loop.
6. Pinned memory and thread-per-core execution as the local substrate.
7. Optional accelerator intake and warp pipeline for database math only.

### 2.2 Out of scope

1. Raft or any majority-vote consensus.
2. Neural-network creation, training, model architecture, or training data.
3. A software encryption path that claims line-rate security.
4. A fabricated hardware number on a host without the hardware.
5. A silent fallback from Fabric mode to Standard mode.
6. Mojo installation by default. Node group 8 stays behind a user scope decision.

---

## 3. Requirements

Table 1 answers this question: which requirement does each phase close?

Rows are requirements. Columns are the identifier, the requirement text, and the closing nodes.

| ID | Requirement | Closing nodes |
|---|---|---|
| REQ-101 | Report every fabric capability with a named cause when absent | CF-01, CF-02, CF-03 |
| REQ-102 | Select Standard mode or Fabric mode at startup and refuse an impossible mode | CF-02, CF-25 |
| REQ-103 | Provide 1 GB aligned pinned arenas with platform backends | CF-04, CF-05 |
| REQ-104 | Register arena memory for device access and report the real result | CF-06 |
| REQ-105 | Run one non-preemptive worker loop per core with NUMA placement | CF-07 |
| REQ-106 | Place BCSF segments in the pinned arena | CF-08 |
| REQ-107 | Frame data as 4 KB micro-tiles with a 64-byte header | CF-09 |
| REQ-108 | Move tiles through a credit-based ring with a doorbell port | CF-10, CF-11 |
| REQ-109 | Expose received tiles without a host copy | CF-12 |
| REQ-110 | Apply deltas once in any order and survive drop, reorder, and partition | CF-13 |
| REQ-111 | Build a canonical open cover with minimum cut weight | CF-14 |
| REQ-112 | Assign every cell to a shard and never lose a cell | CF-15 |
| REQ-113 | Replicate only boundary intersection ghost stalks | CF-16 |
| REQ-114 | Reject a section that fails cross-shard gluing | CF-17 |
| REQ-115 | Move tiles between two real processes over TCP | CF-18 |
| REQ-116 | Use one-sided RDMA writes into a registered arena | CF-19, CF-20 |
| REQ-117 | Keep payloads confidential at line rate or refuse Fabric mode | CF-21 |
| REQ-118 | Exchange boundary cochains, not full partitions | CF-22 |
| REQ-119 | Reach delta s = 0 without a vote and emit a certificate | CF-23 |
| REQ-120 | Detect a non-zero obstruction and name the conflict cells | CF-24 |
| REQ-121 | Give the same query result in Standard mode and Fabric mode | CF-26 |
| REQ-122 | Measure tile latency, throughput, and convergence with provenance | CF-27 |
| REQ-123 | Intake tiles into an accelerator without a host DRAM ferry | CF-28, CF-30 |
| REQ-124 | Evaluate the factored Laplacian on streamed tiles | CF-29 |
| REQ-125 | Report `unsupported` for every missing hardware tier | All gates |

---

## 4. Bounded contexts

Table 2 answers this question: what does each context own, and what must stay true?

Rows are contexts. Columns are the name, the reason it is separate, the aggregate invariant, and the ports.

| Context | Reason separate | Aggregate invariant | Ports |
|---|---|---|---|
| FabricCapability | Owns host truth, never moves data | A capability result always names `available` or `unsupported` with a cause | in: host probes. out: mode decision |
| FabricMemory | Owns physical memory, never evaluates topology | Every pinned byte belongs to exactly one arena and one registration epoch | in: size, alignment. out: arena views, registration handles |
| ShardCover | Owns partition math, never touches the wire | Every cell belongs to at least one shard, and no hyperedge interior is split | in: cells, boundaries, cut weights. out: shard map, ghost links |
| ConveyorTransport | Owns tile movement, never interprets a stalk | A tile is delivered once, or the receiver reports the exact gap | in: delta or tile. out: received tile views, acks, credits |
| GluingAgreement | Owns cross-shard agreement, never owns storage | A committed global section has zero boundary coboundary within tolerance | in: boundary cochains. out: certificate or conflict set |
| AcceleratorPipeline | Owns device intake, never changes database semantics | The device result matches the CPU reference within the stated tolerance | in: tile views. out: Laplacian partials |

### 4.1 Data flow order

```
FabricCapability
      |
      v
FabricMemory
      |
      v
ShardCover
      |
      v
ConveyorTransport
      |
      v
GluingAgreement
      |
      v
AcceleratorPipeline
      |
      v
EngineRuntime integration (CF-25, CF-26)
```

The order has no cycle. ShardCover reads topology and storage state. It does not read the wire. ConveyorTransport reads shard output. GluingAgreement reads ghost cochains. AcceleratorPipeline reads delivered tiles.

---

## 5. Phase plan

Table 3 answers this question: what is the order of work, and what gate stops a phase?

Rows are phases. Columns are the phase, the nodes, the exit gate, and the host status.

| Phase | Nodes | Exit gate | Host status |
|---|---|---|---|
| P0 Truth | CF-01 to CF-03 | A probe artifact names every capability and every missing cause | Runnable now |
| P1 Memory substrate | CF-04 to CF-08 | A 1 GB arena is aligned, registered or refused, and serves a BCSF segment | Partly runnable. Large pages need the probe result |
| P2 Conveyor core | CF-09 to CF-13 | Two in-process ends move 10,000 tiles with zero loss under a hostile network model | Runnable now |
| P3 Sharding | CF-14 to CF-17 | A 1,000-cell complex splits into four shards with exact ghost counts and a glue check | Runnable now |
| P4 Wire | CF-18 to CF-21 | Two real processes move tiles over TCP. RDMA and crypto report truth | TCP runnable. RDMA and crypto gated |
| P5 Agreement | CF-22 to CF-24 | Three processes reach the same global section without a vote | Runnable now over loopback |
| P6 Integration | CF-25 to CF-27 | Standard and Fabric modes return equal results. Evidence names remote, branch, and commit | Runnable now |
| P7 Accelerator | CF-28 to CF-31 | Device result equals the CPU reference, or the tier reports `unsupported` | Gated. No NVIDIA device on this host |

---

## 6. Node specification

Every node below carries the node schema from the Intention Engineering method. The machine-readable copy is in `docs/design/EXOKERNEL_CONVEYOR_FABRIC_NODES_2026-12-01_21-05-48.yaml`.

Common rules for every node:

1. The node starts at `status: stub`.
2. The node passes only after a clean compile and a real run.
3. The evidence file holds the command, the captured output, the timestamps with the offset, and the top commit.
4. A missing platform returns `unsupported` with the named cause. It never returns a fake pass.
5. One node is one commit. One file creation is one commit.

### Phase 0: Capability truth

#### CF-01 Capability model and probe

- **Context:** FabricCapability. **Priority:** critical. **Risk:** low. **Complexity:** moderate.
- **Dependencies:** none.
- **Work:** Define `Capability`, `CapabilitySet`, and `HostFacts`. Probe the processor count, the NUMA layout, the large-page support, the RDMA device list, the GPU list, and the `io_uring` presence. Each probe returns a value or a named cause.
- **Acceptance:** On this host the artifact states the processor count, the large-page result, the RDMA result, and the GPU result. No field is empty. No absent device returns `available`.
- **Test:** `cargo test -p sheaf-runtime --test fabric_capability`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf01/result.json`

#### CF-02 Mode selector

- **Context:** FabricCapability. **Priority:** critical. **Risk:** medium. **Complexity:** simple.
- **Dependencies:** CF-01.
- **Work:** Define `EngineMode::{Standard, Fabric}` and `ModeDecision`. Fabric mode lists its required capabilities. One missing capability returns `ModeRefused { missing }`. There is no silent downgrade.
- **Acceptance:** A host without RDMA and without a crypto device refuses Fabric mode and names both facts. Standard mode always starts.
- **Test:** `cargo test -p sheaf-runtime --test fabric_mode`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf02/result.json`

#### CF-03 Probe command and baseline record

- **Context:** FabricCapability. **Priority:** high. **Risk:** low. **Complexity:** simple.
- **Dependencies:** CF-01, CF-02.
- **Work:** Add `fabric_probe`. It writes the capability set, the mode decision, and the host identity to a JSON file.
- **Acceptance:** The command writes a file that names the remote, the branch, the commit, and the timestamp with the offset.
- **Test:** `cargo run -p sheaf-engine --bin fabric_probe -- --out sheaf-db/tests/e2e/conveyor_fabric/cf03/capability.json`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf03/`

### Phase 1: Memory substrate

#### CF-04 Pinned arena

- **Context:** FabricMemory. **Priority:** critical. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-01.
- **Work:** Add `PinnedArena`. It reserves a size, aligns the base to the requested boundary, and returns a stable view. It records the backing kind.
- **Acceptance:** A 1 GB reservation either returns a base aligned to the request or returns `Unsupported` with the cause. The arena address does not change across 1,000 views.
- **Test:** `cargo test -p sheaf-runtime --test fabric_arena`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf04/result.json`

#### CF-05 Large-page backends

- **Context:** FabricMemory. **Priority:** high. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-04.
- **Work:** Add three backends. Linux uses `mmap` with `MAP_HUGETLB` and `MAP_HUGE_1GB`. Windows uses `VirtualAlloc2` with `MEM_LARGE_PAGES`. The third backend reports `Unsupported`. A runtime selection picks one backend and records it.
- **Acceptance:** On this host the selected backend is recorded. If large pages are absent, the result is `Unsupported { reason }`, not a silent 4 KB allocation.
- **Test:** `cargo test -p sheaf-runtime --test fabric_large_pages`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf05/result.json`

#### CF-06 Device memory registration

- **Context:** FabricMemory. **Priority:** critical. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-04, CF-05.
- **Work:** Define `MemoryRegistration` and `RegistrationPort`. The verbs backend calls `ibv_reg_mr`. The host backend records that no device exists. The registration returns a key and an epoch.
- **Acceptance:** A registration on this host returns `unsupported` with the cause "no RDMA verbs device". A second registration of the same range with a stale epoch returns `StaleEpoch`.
- **Test:** `cargo test -p sheaf-runtime --test fabric_registration`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf06/result.json`

#### CF-07 Thread-per-core executor

- **Context:** FabricMemory. **Priority:** high. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-01.
- **Work:** Add one non-preemptive worker loop per logical processor. Each worker owns its queue and its arena slice. The loop has no `await`, no timer, and no work stealing.
- **Acceptance:** With four workers and 10,000 queued tasks, every task runs on its declared logical processor. The artifact reports zero migrations.
- **Test:** `cargo test -p sheaf-runtime --test fabric_executor`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf07/result.json`

#### CF-08 BCSF pinned segment path

- **Context:** FabricMemory. **Priority:** high. **Risk:** medium. **Complexity:** moderate.
- **Dependencies:** CF-04, CF-06.
- **Work:** Place one BCSF segment in a pinned arena and serve the existing reader from that view. Keep the old path for Standard mode.
- **Acceptance:** The same segment bytes produce the same cell slices from the pinned view and the file view. The check compares the bytes, not a hash of one side.
- **Test:** `cargo test -p sheaf-storage --test bcsf_pinned`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf08/result.json`

### Phase 2: Conveyor core

#### CF-09 4 KB micro-tile framer

- **Context:** ConveyorTransport. **Priority:** critical. **Risk:** low. **Complexity:** moderate.
- **Dependencies:** CF-01.
- **Work:** Define a 4,096-byte tile with a 64-byte header. The header holds the magic, the version, the sequence, the cell identifier, the payload length, the flags, the epoch, the BLAKE3 checksum, and the header checksum. The payload is 4,032 bytes.
- **Acceptance:** A size of 4,097 bytes is rejected. A flipped payload bit returns `HashMismatch`. A valid tile returns the same sequence and cell identifier after a decode and encode round trip.
- **Test:** `cargo test -p sheaf-runtime --test fabric_tile`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf09/result.json`

#### CF-10 Credit ring

- **Context:** ConveyorTransport. **Priority:** critical. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-09.
- **Work:** Add a single-producer single-consumer ring with 64-byte aligned slots. A slot has a state, a sequence, and a payload window. The producer needs one credit per slot. The consumer returns the credit after it releases the view.
- **Acceptance:** With 64 slots and 100,000 tiles, the ring loses no tile. A full ring returns `NoCredit` and does not overwrite. A released slot is reusable exactly once.
- **Test:** `cargo test -p sheaf-runtime --test fabric_ring`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf10/result.json`

#### CF-11 Doorbell port

- **Context:** ConveyorTransport. **Priority:** high. **Risk:** low. **Complexity:** simple.
- **Dependencies:** CF-10.
- **Work:** Define `Doorbell` with `ring()` and `wait()`. Add a host implementation for tests and an RDMA implementation boundary. The host implementation is a declared test backend. The artifact records the backend name.
- **Acceptance:** The host backend reports `backend: host`. The RDMA backend reports `unsupported` on this host. A caller cannot mistake one for the other.
- **Test:** `cargo test -p sheaf-runtime --test fabric_doorbell`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf11/result.json`

#### CF-12 Zero-copy tile view

- **Context:** ConveyorTransport. **Priority:** high. **Risk:** medium. **Complexity:** moderate.
- **Dependencies:** CF-09, CF-10.
- **Work:** Return a `TileView` that borrows the ring slot. The view exposes the header and the payload. No `Vec` copy exists on the receive path. A counter records the copy count.
- **Acceptance:** For 10,000 tiles the receive path records zero payload copies. The view lifetime ends before the credit returns.
- **Test:** `cargo test -p sheaf-runtime --test fabric_zero_copy`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf12/result.json`

#### CF-13 Order-tolerant apply and hostile network model

- **Context:** ConveyorTransport. **Priority:** critical. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-09, CF-10.
- **Work:** Extend `SectionState` to consume `TileView` deltas. Add a deterministic network model with drop, duplicate, reorder, and partition. The model reports every event.
- **Acceptance:** The final fingerprint is equal for the ordered run and the hostile run. A dropped tile leaves an exact gap list. A duplicated tile applies once.
- **Test:** `cargo test -p sheaf-runtime --test fabric_order`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf13/result.json`

### Phase 3: Shard cover

#### CF-14 Canonical open cover

- **Context:** ShardCover. **Priority:** critical. **Risk:** high. **Complexity:** complex.
- **Dependencies:** TopologyCore, StorageEngine.
- **Work:** Build the cover from star neighborhoods. Choose the members to minimize the incidence cut weight. Record the cut weight and the cover size. Reuse the greedy cover where the new rule does not apply.
- **Acceptance:** For a 1,000-cell complex with four shards, every cell is covered. The cut weight is less than or equal to the greedy baseline. The result is deterministic across runs.
- **Test:** `cargo test -p sheaf-vcs --test sharding_cover`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf14/result.json`

#### CF-15 Shard assignment

- **Context:** ShardCover. **Priority:** critical. **Risk:** medium. **Complexity:** moderate.
- **Dependencies:** CF-14.
- **Work:** Assign each cell to one or more shards by cover membership. A hyperedge interior stays in one shard. A border cell gets one ghost link per extra shard.
- **Acceptance:** The union of the shard cells equals the input cells. No hyperedge interior is split. The assignment is stable for the same input.
- **Test:** `cargo test -p sheaf-vcs --test sharding_assignment`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf15/result.json`

#### CF-16 Ghost stalk registry

- **Context:** ShardCover. **Priority:** high. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-15.
- **Work:** Record each boundary cell with its shard pair, its version, and its byte length. Reject a ghost whose two copies differ without a version increase.
- **Acceptance:** The ghost count equals the boundary count for the test complex. A byte difference at the same version returns `GhostDiverged` with the cell identifier.
- **Test:** `cargo test -p sheaf-vcs --test sharding_ghost`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf16/result.json`

#### CF-17 Cross-shard glue check

- **Context:** ShardCover. **Priority:** critical. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-16.
- **Work:** Restrict each local section to the shared boundary and compare the results. Return `GlueConflict` with the exact cells when the residual is above tolerance.
- **Acceptance:** A section that is global on each shard is accepted. A section that differs at one ghost cell returns `GlueConflict` with that cell only.
- **Test:** `cargo test -p sheaf-vcs --test sharding_glue`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf17/result.json`

### Phase 4: Wire

#### CF-18 TCP conveyor for two real processes

- **Context:** ConveyorTransport. **Priority:** critical. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-09, CF-10, CF-13.
- **Work:** Add a TCP conveyor frame that carries 4 KB tiles. Add a sender process and a receiver process. The receiver feeds the ring. The sender waits for credits.
- **Acceptance:** Two separate processes move 10,000 tiles. Every tile arrives once. The received fingerprint equals the sent fingerprint. The artifact names the two process identifiers and the port.
- **Test:** `cargo run -p sheaf-engine --bin fabric_cluster -- --role receiver --tiles 10000` and `cargo run -p sheaf-engine --bin fabric_cluster -- --role sender --tiles 10000`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf18/`

#### CF-19 RDMA verbs conveyor

- **Context:** ConveyorTransport. **Priority:** high. **Risk:** high. **Complexity:** complex. **Platform:** Linux with a RoCEv2 device.
- **Dependencies:** CF-06, CF-18.
- **Work:** Extend `native/rdma-c/src/rdma.c` with queue pair setup, memory region registration, and one-sided writes into the peer arena. Expose the path through the Rust RDMA port.
- **Acceptance:** On a host with a device, 10,000 tiles arrive with the same fingerprint and a named device. On this host the path returns `unsupported` with the cause "no RDMA verbs device".
- **Test:** `cargo test -p sheaf-runtime --test fabric_rdma`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf19/result.json`

#### CF-20 Remote credit return

- **Context:** ConveyorTransport. **Priority:** high. **Risk:** high. **Complexity:** complex. **Platform:** RDMA device plus accelerator.
- **Dependencies:** CF-11, CF-19.
- **Work:** Return credits from the receiver to the sender after the view releases. Use a one-sided write for the credit update. Do not post a send for each credit.
- **Acceptance:** With a full ring the sender stalls. After the receiver releases, the sender resumes. The credit count returns to the slot count. The artifact reports the stall count.
- **Test:** `cargo test -p sheaf-runtime --features rdma --test fabric_credit_remote`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf20/result.json`

#### CF-21 Crypto offload boundary

- **Context:** ConveyorTransport. **Priority:** high. **Risk:** high. **Complexity:** complex. **Platform:** DPU or SmartNIC.
- **Dependencies:** CF-19.
- **Work:** Add a crypto capability record for PSP or IPsec offload. Fabric mode over an untrusted link requires this capability. The host backend reports `unsupported`.
- **Acceptance:** Fabric mode on this host refuses an untrusted link and names the missing crypto capability. A software TLS path is not used as a hidden substitute.
- **Test:** `cargo test -p sheaf-runtime --test fabric_crypto`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf21/result.json`

### Phase 5: Agreement

#### CF-22 Boundary cochain exchange

- **Context:** GluingAgreement. **Priority:** critical. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-16, CF-18.
- **Work:** Send only ghost cell values with versions. A receiver applies a value only when the version is newer. The exchange carries no interior cell.
- **Acceptance:** The byte count of one exchange equals the ghost payload size plus the header. The count does not grow with the interior cell count.
- **Test:** `cargo test -p sheaf-runtime --test fabric_exchange`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf22/result.json`

#### CF-23 Gluing driver and certificate

- **Context:** GluingAgreement. **Priority:** critical. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-22, CF-13.
- **Work:** Extend `GluingCluster` to consume exchanged boundary values. Run a bounded relaxation. Emit a certificate with the residual, the iteration count, the tolerance, and the participating nodes.
- **Acceptance:** Two nodes with a one-cell difference reach a zero residual within 32 iterations. The certificate names both node identifiers and the final residual.
- **Test:** `cargo test -p sheaf-runtime --test gluing_fabric`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf23/result.json`

#### CF-24 Partition recovery without a vote

- **Context:** GluingAgreement. **Priority:** critical. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-23.
- **Work:** Add a three-process run. Drop the link between two nodes. Continue local work. Heal the link. Compare the boundary sections. Return `GlueConflict` when the obstruction is non-zero.
- **Acceptance:** After the heal, the three processes hold one global section. A conflicting case returns the exact conflict cells and does not commit a merged section.
- **Test:** `cargo run -p sheaf-engine --bin fabric_cluster -- --mode glue --nodes 3`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf24/`

### Phase 6: Integration and evidence

#### CF-25 Mode-aware engine wiring

- **Context:** FabricCapability and EngineRuntime. **Priority:** critical. **Risk:** medium. **Complexity:** complex.
- **Dependencies:** CF-02, CF-18, CF-21.
- **Work:** Add the mode choice to the engine start path. Standard mode uses the POSIX or `io_uring` path and the TCP adapter. Fabric mode requires the listed capabilities. The start path writes the selected mode and the backend set to the log.
- **Acceptance:** Standard mode starts on this host. Fabric mode refuses on this host and names each missing capability. No process starts in Fabric mode with a hidden TCP substitute.
- **Test:** `cargo test -p sheaf-app --test fabric_mode_start`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf25/result.json`

#### CF-26 End-to-end parity

- **Context:** EngineRuntime. **Priority:** critical. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-08, CF-17, CF-18, CF-23, CF-25.
- **Work:** Run one SQL query in Standard mode. Run the same query in Fabric mode over two processes on loopback. Compare the row sets.
- **Acceptance:** The two row sets are equal row by row. The TQL text and the native equivalent appear in the evidence file. The timings are labeled TCP, not RDMA.
- **Test:** `cargo test -p sheaf-app --test fabric_parity`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf26/result.json`

#### CF-27 Fabric benchmark record

- **Context:** FabricCapability. **Priority:** high. **Risk:** medium. **Complexity:** moderate.
- **Dependencies:** CF-26.
- **Work:** Add `fabric_bench`. Measure tile latency, tile throughput, ring stall count, and gluing convergence. Record the start and end time with the offset. Record the source as `native` or `fallback`.
- **Acceptance:** The record holds every measurement with a unit and a provenance line. A fallback stops the run and names the cause. No RDMA latency number appears on this host.
- **Test:** `cargo run -p sheaf-engine --bin fabric_bench -- --tiles 100000 --out sheaf-db/tests/e2e/conveyor_fabric/cf27/result.json`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf27/`

### Phase 7: Accelerator tier (scope-gated)

#### CF-28 TMA-style tile intake contract

- **Context:** AcceleratorPipeline. **Priority:** normal. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-12, CF-18.
- **Work:** Define a tile intake port with a copy backend and a device backend. The copy backend reports `backend: host-copy`. The device backend reports `unsupported` without a device.
- **Acceptance:** The contract moves one tile from a ring slot to a destination window. The artifact names the backend. A device claim without a device is impossible.
- **Test:** `cargo test -p sheaf-native --test fabric_intake`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf28/result.json`

#### CF-29 Warp-specialized Laplacian kernel

- **Context:** AcceleratorPipeline. **Priority:** normal. **Risk:** high. **Complexity:** complex.
- **Dependencies:** CF-28.
- **Work:** Add a producer and consumer kernel for the factored Laplacian on 4 KB tiles. Start with the C++23 CPU reference. Add the device path behind the device backend.
- **Acceptance:** On one tile the kernel result matches the CPU reference within 1e-5 relative error. The result reports the backend.
- **Test:** `cargo test -p sheaf-native --test fabric_warp`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf29/result.json`

#### CF-30 Device doorbell and credit return

- **Context:** AcceleratorPipeline. **Priority:** low. **Risk:** high. **Complexity:** complex. **Platform:** GPU with NVSHMEM or an equivalent device write path.
- **Dependencies:** CF-11, CF-20, CF-29.
- **Work:** Post the doorbell from the device and return the credit to the sender. The host must not touch the payload.
- **Acceptance:** On a device host the credit returns without a host copy. On this host the node reports `unsupported`.
- **Test:** `cargo test -p sheaf-native --features cuda --test fabric_device_doorbell`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf30/result.json`

#### CF-31 Accelerator benchmark

- **Context:** AcceleratorPipeline. **Priority:** low. **Risk:** high. **Complexity:** moderate.
- **Dependencies:** CF-29, CF-30.
- **Work:** Compare the CPU reference and the device path on the same tiles. Record the device name, the driver version, the tile count, and the time.
- **Acceptance:** The record names the device or reports `unsupported` with the cause. No datasheet number enters the table.
- **Test:** `cargo run -p sheaf-engine --bin fabric_bench -- --accel --out sheaf-db/tests/e2e/conveyor_fabric/cf31/result.json`
- **Evidence:** `sheaf-db/tests/e2e/conveyor_fabric/cf31/`

---

## 7. File design

Table 4 answers this question: which file owns which responsibility?

Rows are files. Columns are the path, the identifier, the responsibility (seven words or fewer), and the rule the file must never break.

| Path | ID | Responsibility | Must never |
|---|---|---|---|
| `sheaf-db/crates/sheaf-runtime/src/fabric/mod.rs` | FILE-201 | wire fabric modules | hold logic |
| `sheaf-db/crates/sheaf-runtime/src/fabric/capability.rs` | FILE-202 | model host capabilities and causes | invent a device |
| `sheaf-db/crates/sheaf-runtime/src/fabric/probe.rs` | FILE-203 | probe host hardware facts | copy a datasheet |
| `sheaf-db/crates/sheaf-runtime/src/fabric/mode.rs` | FILE-204 | choose mode and refuse | fall back silently |
| `sheaf-db/crates/sheaf-engine/src/bin/fabric_probe.rs` | FILE-205 | write capability evidence | write a fake pass |
| `sheaf-db/crates/sheaf-runtime/src/fabric/memory/arena.rs` | FILE-206 | reserve aligned pinned arenas | move a base address |
| `sheaf-db/crates/sheaf-runtime/src/fabric/memory/large_page_linux.rs` | FILE-207 | map Linux huge pages | pretend on Windows |
| `sheaf-db/crates/sheaf-runtime/src/fabric/memory/large_page_windows.rs` | FILE-208 | reserve Windows large pages | claim Linux support |
| `sheaf-db/crates/sheaf-runtime/src/fabric/memory/large_page_unsupported.rs` | FILE-209 | report missing large pages | allocate silently |
| `sheaf-db/crates/sheaf-runtime/src/fabric/memory/registration.rs` | FILE-210 | register arena with device | reuse stale epoch |
| `sheaf-db/crates/sheaf-runtime/src/fabric/executor.rs` | FILE-211 | run one loop per core | steal work |
| `sheaf-db/crates/sheaf-storage/src/bcsf/pinned_arena.rs` | FILE-212 | serve segments from pinned memory | change segment bytes |
| `sheaf-db/native/rdma-c/src/memory_register.c` | FILE-213 | register verbs memory regions | write on failure |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/tile.rs` | FILE-214 | frame 4 KB micro-tiles | accept bad lengths |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/ring.rs` | FILE-215 | move tiles by credit | overwrite a slot |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/doorbell.rs` | FILE-216 | signal slot readiness | hide backend name |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/zero_copy.rs` | FILE-217 | lend received tile views | copy payload |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/tcp.rs` | FILE-218 | carry tiles over TCP | claim RDMA |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/rdma.rs` | FILE-219 | carry tiles over verbs | fake a device |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/crypto.rs` | FILE-220 | state crypto offload capability | use software TLS |
| `sheaf-db/native/rdma-c/src/conveyor.c` | FILE-221 | post one-sided tile writes | copy through host |
| `sheaf-db/native/include/sheaf_conveyor.h` | FILE-222 | declare conveyor ABI | change silently |
| `sheaf-db/crates/sheaf-vcs/src/sharding/cover.rs` | FILE-223 | build minimum-cut open cover | split hyperedge interior |
| `sheaf-db/crates/sheaf-vcs/src/sharding/assignment.rs` | FILE-224 | assign cells to shards | lose a cell |
| `sheaf-db/crates/sheaf-vcs/src/sharding/ghost.rs` | FILE-225 | register boundary ghost stalks | hide divergence |
| `sheaf-db/crates/sheaf-vcs/src/sharding/glue.rs` | FILE-226 | check cross-shard restrictions | accept a conflict |
| `sheaf-db/crates/sheaf-runtime/src/fabric/gluing/exchange.rs` | FILE-227 | exchange boundary cochains | send interiors |
| `sheaf-db/crates/sheaf-runtime/src/fabric/gluing/driver.rs` | FILE-228 | relax boundary to zero | vote for a leader |
| `sheaf-db/crates/sheaf-runtime/src/fabric/gluing/certificate.rs` | FILE-229 | record residual and nodes | omit the tolerance |
| `sheaf-db/native/kernel-cpp/src/tile_intake.cpp` | FILE-230 | move tiles to device | hide the backend |
| `sheaf-db/native/kernel-cpp/src/warp_laplacian.cpp` | FILE-231 | evaluate Laplacian on tiles | change semantics |
| `sheaf-db/crates/sheaf-native/src/fabric/mod.rs` | FILE-232 | bind accelerator contracts | fake a device |
| `sheaf-db/crates/sheaf-engine/src/bin/fabric_cluster.rs` | FILE-233 | run two or three fabric processes | hide a process |
| `sheaf-db/crates/sheaf-engine/src/bin/fabric_bench.rs` | FILE-234 | record fabric measurements | mix measured and derived |
| `sheaf-db/tests/e2e/conveyor_fabric/` | FILE-235 | hold fabric evidence | hold a fake result |
| `sheaf-db/crates/sheaf-runtime/src/fabric/conveyor/apply.rs` | FILE-236 | apply deltas once any order | apply a duplicate twice |
| `sheaf-db/crates/sheaf-app/src/fabric_start.rs` | FILE-237 | select mode at engine start | start an impossible mode |
| `sheaf-db/crates/sheaf-app/tests/fabric_parity.rs` | FILE-238 | compare Standard and Fabric rows | compare different queries |
| `sheaf-db/native/kernel-cpp/src/device_doorbell.cpp` | FILE-239 | ring doorbell from device | touch payload on host |

---

## 8. Proposal-to-node map

Table 5 answers this question: where does each part of the proposal land?

Rows are proposal parts. Columns are the proposal part, the node group, and the concrete file.

| Proposal part | Nodes | File |
|---|---|---|
| 4 KB micro-chunk pipelining | CF-09, CF-13 | `fabric/conveyor/tile.rs` |
| Hardware credit tokens | CF-10, CF-20 | `fabric/conveyor/ring.rs` |
| Direct-to-L2 tile streaming | CF-12, CF-28 | `fabric/conveyor/zero_copy.rs` |
| GPU doorbell over MMIO | CF-20, CF-30 | `fabric/conveyor/doorbell.rs` |
| Static 1 GB huge pages | CF-04, CF-05 | `fabric/memory/arena.rs` |
| IOMMU address space | CF-06 | `fabric/memory/registration.rs` |
| Thread-per-core NUMA loops | CF-07 | `fabric/executor.rs` |
| Zero-copy RoCEv2 | CF-19 | `native/rdma-c/src/conveyor.c` |
| PSP or IPsec offload | CF-21 | `fabric/conveyor/crypto.rs` |
| Open cover sharding | CF-14, CF-15 | `sheaf-vcs/src/sharding/cover.rs` |
| Ghost stalk replication | CF-16, CF-22 | `sheaf-vcs/src/sharding/ghost.rs` |
| Sheaf gluing consensus | CF-23, CF-24 | `fabric/gluing/driver.rs` |
| Dual-mode deployment | CF-02, CF-25 | `fabric/mode.rs` |

---

## 9. Audit closure map

Table 6 answers this question: which audit gap does each node close?

Rows are the Pillar 7 features. Columns are the feature, the state before this plan, and the closing nodes.

| Feature | State before | Closing nodes | Target state |
|---|---|---|---|
| F-29 open cover sharding | partial | CF-14, CF-15 | implemented on the production path |
| F-30 ghost stalks | absent | CF-16, CF-22 | implemented with byte checks |
| F-31 zero-copy RDMA | partial, loopback only | CF-19, CF-20 | implemented on hardware, `unsupported` here |
| F-32 XOR commutativity | partial, no network | CF-13, CF-18 | proven across two processes |
| F-33 gluing consensus | partial, in-process | CF-23, CF-24 | proven across three processes |
| F-34 multi-scale invariant | partial, L3 only | CF-09, CF-28 | explicit 4 KB L1 tiles |

---

## 10. Gates and evidence

### 10.1 Gate definitions

| Gate | Condition | Fail action |
|---|---|---|
| G0 Compile | Zero errors. Every warning is justified in one line | Return to implementation |
| G1 Real execution | The node runs against real input, not a mock | Return to implementation |
| G2 Expected match | The artifact matches the stated acceptance value | Return to implementation |
| G3 Consumer shape | The next node can read the artifact without a change | Return to file design |
| G4 Provenance | Remote, branch, commit, and timestamp are present | Reject the evidence |
| G5 Honesty | A missing platform reports `unsupported` with a cause | Reject the node |

### 10.2 Evidence file shape

Every `result.json` holds these keys:

```json
{
  "node": "CF-09",
  "timestamp_local": "2026-12-01T21:05:48+05:30",
  "remote": "origin https://github.com/nithin12342/shelf-db.git",
  "branch": "combined-stack-feature-improvement",
  "commit": "<40 character hash>",
  "command": "<exact command>",
  "backend": "host | linux-hugepage | windows-largepage | verbs | unsupported",
  "expected": "<stated value>",
  "observed": "<captured value>",
  "result": "pass | fail | unsupported",
  "cause": "<required when result is unsupported>"
}
```

CAUTION: A result file without the commit is not evidence. Do not count it as evidence.

---

## 11. Benchmark rules for this plan

1. Run one database pair at a time. Do not run two database containers at once.
2. Use one central processing unit and 2 GB of memory for each container.
3. Record the start time and the end time with the UTC offset.
4. Record the source as `native` or `fallback` for every ShelfDB path.
5. Record the measured time for the opponent and for ShelfDB.
6. Mark a fallback as `fallback observed` and name the cause.
7. Stop the pair on a fallback. Find the root cause. Fix it. Re-run only after the gate passes.
8. Do not report a fallback as a performance win.
9. Do not put a TCP loopback number in an RDMA row.
10. Do not put a datasheet number in a measured table.

For this plan the first benchmark is not an opponent comparison. It is a self-measurement of the conveyor. Opponent comparison starts only after CF-26 passes.

---

## 12. Estimates

Table 7 answers this question: how long does each phase take?

Rows are phases. Columns are the phase, the engineering days, the hardware need, and the confidence.

The basis is one developer, the current 4-core laptop, the existing modules listed in Section 1, and no parallel team. These are estimates, not measurements.

| Phase | Engineering days | Hardware need | Confidence |
|---|---|---|---|
| P0 Truth | 1.5 | None | High |
| P1 Memory | 4 | Linux for huge pages | Medium |
| P2 Conveyor core | 4 | None | High |
| P3 Sharding | 5 | None | Medium |
| P4 Wire | 6 | RDMA and DPU for CF-19 to CF-21 | Low for hardware rows |
| P5 Agreement | 5 | None | Medium |
| P6 Integration | 4 | None | Medium |
| P7 Accelerator | 9 | NVIDIA GPU and toolchain | Low |
| **Total** | **38.5** | | |

The local-testable core is P0, P1 (except large pages), P2, P3, P5, and P6. That core is about 20 engineering days. The hardware tier is the remainder.

CAUTION: Do not promise the hardware rows from this laptop. The device is absent.

---

## 13. Risks and controls

Table 8 answers this question: what can go wrong, and what stops it?

Rows are risks. Columns are the risk, the effect, the control, and the owner node.

| Risk | Effect | Control | Owner |
|---|---|---|---|
| Large pages are absent | No deterministic translation test | Report `unsupported` and keep the 4 KB path for Standard mode | CF-05 |
| RDMA device is absent | No wire-latency claim | Refuse Fabric mode and name the device gap | CF-19, CF-25 |
| TCP is called zero-copy | False performance claim | Label every loopback number as TCP | CF-18, CF-27 |
| Cover splits an interior | Wrong query result | Hard check on every hyperedge | CF-14, CF-15 |
| Gluing does not converge | Run hangs | Bounded iterations and a conflict certificate | CF-23 |
| Ghost versions diverge | Silent data loss | Byte check at the same version | CF-16 |
| Mode falls back silently | Hidden performance loss | Startup refusal with the missing list | CF-02, CF-25 |
| Device path changes math | Wrong result | CPU reference parity gate | CF-29 |
| Mojo scope conflict | Wasted work | Keep the tier behind an explicit decision | CF-29 |
| A correction spills into other files | Collateral damage | Correction Scoping Algorithm and `git diff --name-only` check | All |

---

## 14. Execution order and first two weeks

The dependency order is:

```
CF-01 -> CF-02 -> CF-03
CF-01 -> CF-04 -> CF-05 -> CF-06
CF-04 -> CF-08
CF-01 -> CF-07
CF-09 -> CF-10 -> CF-11 -> CF-12
CF-09 + CF-10 -> CF-13
CF-14 -> CF-15 -> CF-16 -> CF-17
CF-09 + CF-10 + CF-13 -> CF-18 -> CF-19 -> CF-20
CF-19 -> CF-21
CF-16 + CF-18 -> CF-22 -> CF-23 -> CF-24
CF-02 + CF-18 -> CF-25
CF-08 + CF-17 + CF-18 + CF-23 + CF-25 -> CF-26 -> CF-27
CF-12 + CF-18 -> CF-28 -> CF-29 -> CF-30 -> CF-31
```

The first ten working days use this order:

1. Day 1: CF-01, CF-02.
2. Day 2: CF-03, CF-04.
3. Day 3: CF-05, CF-07.
4. Day 4: CF-06, CF-08.
5. Day 5: CF-09, CF-10.
6. Day 6: CF-11, CF-12.
7. Day 7: CF-13, CF-14.
8. Day 8: CF-15, CF-16.
9. Day 9: CF-17, CF-18.
10. Day 10: CF-22, CF-23.

CF-19 to CF-21 start only when a Linux host with a RoCEv2 device is available. CF-28 to CF-31 start only after the user confirms the accelerator scope and a device host exists.

---

## 15. Definition of done

A node is done only when all of these conditions hold:

1. The production code path exists.
2. The compile is clean.
3. A test calls the production path with real input.
4. The output matches the stated expected value.
5. The evidence file names the remote, the branch, the commit, and the timestamp with the offset.
6. The commit holds one file creation or one file modification.
7. `SKELETON.md` is updated when the node changes a context, an invariant, or a port.

The plan is complete when CF-26 passes on this host and CF-19 reports the true hardware state.

---

## 16. Change record

| Time (+05:30) | Change |
|---|---|
| 2026-12-01_21-05-48 | Plan created from the user proposal and the branch audit |
