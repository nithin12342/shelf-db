# Plan 03A: horizontal scaling principles from the high performance application file

Timestamp: 2026-12-21 13:14:30 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: afe2d1bb77412f71741ed8c18f79a5196d486bbc.
Source file: `architecture for high performance application.md`.
Parent plan: `PLAN_03_SLICING_2026-12-21_13-00-42.md`.

Result: This addendum rewrites the horizontal scaling part of Plan 03 with the principles from the high performance application file. The core rule is a one way, single writer, lock free assembly line with cache line exact work items and static memory.

Table 1 answers this question: which principles govern horizontal scaling? Rows are principles. Columns are the principle, the rule, and the current state.

| Principle | Rule | Current state |
|---|---|---|
| Unidirectional assembly line | Requests move forward through stages. No stage calls backward | Planned. Plan 03 defines stages but not the one way rule |
| Single writer domain engine | One thread owns state mutation. No mutex, rwlock, or spinlock on the data path | Planned. Not wired |
| SPSC cache line rings | One producer and one consumer per ring. Each entry is exactly 64 bytes | Planned. Work item design exists |
| Static arenas and zero heap per request | Allocate pools at startup. No malloc or free during a request | Missing. Current query path allocates |
| Descending field alignment | Order fields from widest to narrowest. No padding | Partly present. Work item is 64 bytes |
| Stage loops below four kilobytes | Keep each stage loop inside the instruction cache | Planned. Not measured |
| Singleflight read barrier | Coalesce concurrent reads of the same cold key | Missing in production path |
| Global context fingerprint | Short circuit stale reads in the ingress stage with a 32 byte manifest | Missing |
| NACK only recovery | Receiver stays silent on success. Only 24 byte negative feedback returns | Missing. Needs kernel bypass |
| Kernel bypass ingress | AF_XDP and UMEM deliver frames directly to user space | BLOCKED. Host is Windows |
| Hardware hierarchy mapping | NVMe direct writes, static RAM, L3 SPSC rings, L1 and L2 exact 64 byte entries, register bit ops | Partly present. Physical placement is BLOCKED |

The assembly line has this shape.

```text
[NIC or socket ingress]
        |
        v
[Stage 0 ingress and manifest ledger]
        |
        v  SPSC 64 byte ring
[Stage 1 route and dispatch]
        |
        v  SPSC 64 byte ring
[Stage 2 single writer domain engine]
        |
        v  SPSC 64 byte ring
[Stage 3 write ahead log batcher]
        |
        v  SPSC 64 byte ring
[Stage 4 emit and egress pacer]
```

Table 2 answers this question: how do the source principles map to ShelfDB stages? Rows are stages. Columns are the source principle, the ShelfDB stage, and the gate.

| Source principle | ShelfDB stage | Gate |
|---|---|---|
| Hardware ingress demux and manifest router | Stage 0 request normalize and fingerprint check | Manifest fields validate and stale reads short circuit |
| Dual sided manifest ledger and dispatch router | Stage 1 partition route and shard dispatch | Route matches the shard manifest |
| Single writer domain engine | Stage 2 parse, build, match, and solve owner | Output equals the single threaded oracle |
| Async WAL batcher and NVMe committer | Stage 3 four kilobyte aligned batch commit | Replay from batch equals full replay |
| Wire egress pacer | Stage 4 emit and response write | Rendered rows equal the oracle |

1. Keep each ring single producer and single consumer. Do not add a shared queue.
2. Keep each work item at exactly 64 bytes. Order fields from widest to narrowest.
3. Build static arenas at startup. Track an allocation counter per request. The counter must stay zero on the hot path.
4. Pin stage threads to fixed cores. Record core id in the stage metrics.
5. Add a fingerprint manifest of 32 bytes. A fresh fingerprint short circuits the read before storage access.
6. Add a singleflight table for cold keys. One traversal serves all waiting requests.
7. Batch write ahead log records into 4096 byte blocks. Use 256 write chunks where native commit is available.
8. Keep the NACK only transport and AF_XDP under a named BLOCKED gate until the host provides Linux kernel bypass.
9. Use Kingman's queueing rule as the design reason. Single writer service variance falls toward 0.01. This is a design target, not a measured result.

Table 3 answers this question: what is the exit gate for Plan 03A? Rows are gates. Columns are the gate and the condition.

| Gate | Condition |
|---|---|
| Compile | Zero errors and justified warnings |
| Equivalence | Stage output equals single threaded output byte for byte |
| Ring | Every ring has one producer and one consumer with 64 byte entries |
| Allocation | Hot path allocation counter stays zero |
| Metrics | Stage time, queue depth, and core id are printed |
| Hardware gate | Kernel bypass paths report BLOCKED with named causes on Windows |

WARNING: Do not claim the million session capacity numbers from the source file. They are estimates on a different stack. ShelfDB needs real execution evidence on the target host.

NOTE: This addendum changes Plan 03 only. It does not change the cloud budget or the Lean complexity plan.
