# Architecture Proof Packet

Timestamp: 2026-12-22_21-40-21 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit at writing: 67bb9c3301c1a1a5c946b9a48af120d914177b20.

Result: The proof packet proves parameterized bounds in three cost models and checks them with real safe Rust scaling sweeps.

## 1. Cost models and Lean modules

Table 1 answers this question: which Lean module proves which cost-model result?
Rows are modules. Columns are the module, the cost model, the exact result, and the status.

| Module | Cost model | Exact result | Status |
|---|---|---|---|
| `ArchitectureCostModels.lean` | Word-RAM, external-memory I/O, total space | `TimeM`, `IOM`, and `SpaceM` bind laws and exact counters | Pass |
| `ArchitectureSpaceAccounting.lean` | Total bit space | Four buckets and the two-copy counterexample | Pass |
| `ArchitecturePointLookup.lean` | All three models | Dense point-lookup time, I/O, and update bounds | Pass |
| `ArchitectureProofPacket.lean` | All three models | Master conjunction with 27-family coverage | Pass |

## 2. Parameters exposed by the theorem

Table 2 answers this question: which parameters are explicit in the proof?
Rows are parameters. Columns are the parameter, the meaning, and the use.

| Parameter | Meaning | Use |
|---|---|---|
| `n` | Key count | B-tree capacity bound `n ≤ capacity ^ height` |
| `k` | Output size | Family coverage and query output size |
| `B` | Block size | Payload block count in `IOM` |
| `M` | RAM budget | Direct index fit condition |
| `d` | Stalk dimension | Payload bytes per cell |
| `v_max` | Maximum cell size | Hidden sheaf blowup term |
| `D` | Nerve degree | Boundary-copy framing term |
| `wordBytes` | Word size | Word-RAM payload word count |
| `capacity` | B-tree node capacity | Named B-tree baseline model |
| `height` | B-tree height | Named B-tree lower bound |

## 3. Lean build result

Table 3 answers this question: did the full Lean build pass?
Rows are build checks. Columns are the check, the measured value, and the status.

| Check | Measured value | Status |
|---|---:|---|
| Lean modules compiled | 22 | Pass |
| Total Lean lines | 3731 | Pass |
| Build jobs | 47 | Pass |
| Exit code | 0 | Pass |
| Largest file lines | 291 | Pass |

The build command was `lake build Prover` in `Lean Architecture Prover`.

## 4. Scaling harness data

The harness used `SequentialArena` and `DenseMetadataIndex` on real payload
bytes. The block size was 4096 bytes. The word size was 8 bytes. The measured
`Placement` size was 32 bytes and the measured `Option<Placement>` slot size
was 32 bytes. The Lean space model uses `spacePlacementBytes = 32` to match the
measured Rust type. The JSON result file is
`sheaf-db/results/ARCHITECTURE_SCALING_PROOF_2026-12-22_21-40-21.json`.

Table 4 answers this question: how does lookup cost change with key count `N`?
Rows are key counts. Columns are the key count, the direct resolve wall time,
the direct read wall time, the binary resolve wall time, block reads per
lookup, RAM bytes, total space bits, and the status. The payload size was 64
bytes and `v_max` was 1.

| `N` (count) | Direct resolve (ns/lookup) | Direct read (ns/lookup) | Binary resolve (ns/lookup) | Block reads (count/lookup) | RAM (bytes) | Total bits (bits) | Status |
|---:|---:|---:|---:|---:|---:|---:|---|
| 1000 | 28.265 | 397.992 | 236.450 | 1 | 128032 | 1024256 | Pass |
| 10000 | 27.351 | 405.886 | 279.993 | 1 | 1280032 | 10240256 | Pass |
| 100000 | 31.004 | 411.573 | 370.576 | 1 | 12800032 | 102400256 | Pass |
| 1000000 | 24.370 | 386.516 | 392.073 | 1 | 128000032 | 1024000256 | Pass |

Table 5 answers this question: how does lookup cost change with payload size
`d`? Rows are payload sizes. Columns are the payload size, the direct resolve
wall time, the direct read wall time, block reads per lookup, RAM bytes, total
space bits, and the status. The key count was 100000 and `v_max` was 1.

| Payload `d` (bytes) | Direct resolve (ns/lookup) | Direct read (ns/lookup) | Block reads (count/lookup) | RAM (bytes) | Total bits (bits) | Status |
|---:|---:|---:|---:|---:|---:|---|
| 8 | 24.611 | 99.137 | 1 | 7200032 | 57600256 | Pass |
| 16 | 31.523 | 130.365 | 1 | 8000032 | 64000256 | Pass |
| 32 | 29.881 | 222.102 | 1 | 9600032 | 76800256 | Pass |
| 64 | 27.646 | 377.025 | 1 | 12800032 | 102400256 | Pass |
| 128 | 25.878 | 702.716 | 1 | 19200032 | 153600256 | Pass |
| 256 | 30.229 | 1397.584 | 1 | 32000032 | 256000256 | Pass |
| 512 | 25.543 | 2741.062 | 1 | 57600032 | 460800256 | Pass |
| 1024 | 24.710 | 5404.301 | 1 | 108800032 | 870400256 | Pass |

Table 6 answers this question: how does lookup cost change with maximum cell
size `v_max`? Rows are `v_max` values. Columns are `v_max`, the payload size,
the direct read wall time, block reads per lookup, RAM bytes, total space bits,
and the status. The key count was 50000 and the base stalk size was 16 bytes.
The payload size was `16 * v_max`.

| `v_max` (count) | Payload (bytes) | Direct read (ns/lookup) | Block reads (count/lookup) | RAM (bytes) | Total bits (bits) | Status |
|---:|---:|---:|---:|---:|---:|---|
| 1 | 16 | 133.360 | 1 | 4000032 | 32000256 | Pass |
| 2 | 32 | 225.787 | 1 | 4800032 | 38400256 | Pass |
| 4 | 64 | 394.299 | 1 | 6400032 | 51200256 | Pass |
| 8 | 128 | 727.030 | 1 | 9600032 | 76800256 | Pass |
| 16 | 256 | 1408.049 | 1 | 16000032 | 128000256 | Pass |
| 32 | 512 | 3285.773 | 1 | 28800032 | 230400256 | Pass |
| 64 | 1024 | 5222.840 | 1 | 54400032 | 435200256 | Pass |
| 128 | 2048 | 10870.494 | 1 | 105600032 | 844800256 | Pass |

Table 7 answers this question: what are the four space buckets at `N` equal to
1000000 and `d` equal to 64 bytes? Rows are buckets. Columns are the bucket,
the bits, the share of total bits, and the status.

| Bucket | Bits (bits) | Share (%) | Status |
|---|---:|---:|---|
| Payload bits | 512000000 | 50.00 | Pass |
| Schema and framing bits | 0 | 0.00 | Pass |
| Slack, padding, and boundary duplicate bits | 0 | 0.00 | Pass |
| Auxiliary RAM index bits | 512000256 | 50.00 | Pass |
| Total bits | 1024000256 | 100.00 | Pass |

The framing and slack buckets are zero because the in-memory `SequentialArena`
holds no schema, boundary copies, or page slack. The auxiliary RAM bucket holds
one arena metadata copy and one direct index slot copy.

Table 8 answers this question: what log-log slope did each sweep measure?
Rows are sweeps. Columns are the sweep, the measured slope, the expected
exponent, and the status.

| Sweep | Measured slope | Expected exponent | Status |
|---|---:|---:|---|
| `N` direct resolve wall time | -0.013870 | 0 | Pass |
| `N` direct read wall time | -0.003208 | 0 | Pass |
| `N` binary resolve wall time | 0.078061 | logarithmic | Pass |
| `d` direct read wall time | 0.847732 | 1 | Pass |
| `d` direct resolve wall time | -0.018122 | 0 | Pass |
| `v_max` direct read wall time | 0.919427 | 1 | Pass |
| `v_max` payload bits | 1.000000 | 1 | Pass |

## 5. Test evidence

Table 9 answers this question: which command produced which result?
Rows are commands. Columns are the command, the result, and the status.

| Command | Result | Status |
|---|---|---|
| `lake build Prover` | 47 jobs, exit code 0 | Pass |
| `SHEAF_NATIVE_DISABLE=1 cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_sequential_layout --test t_checklist_direct_metadata -- --nocapture` | 3 tests passed, exit code 0 | Pass |
| `SHEAF_NATIVE_DISABLE=1 cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_architecture_scaling_proof -- --nocapture` | 2 tests passed, exit code 0, 19.81 seconds | Pass |

The fallback was observed. The named cause is the missing MSVC `link.exe` and
the GNU native link failure. The measured path is the safe Rust fallback core.

```text
[TimeM IOM SpaceM] --> [parameterized theorem] --> [proof_packet_master]
[SequentialArena] --> [DenseMetadataIndex] --> [scaling JSON] --> [log-log slopes]
[Lean model] <--> [Rust measured path]
```

## 6. Warnings and notes

WARNING: If you run the scaling harness with `SHEAF_NATIVE_DISABLE=1`, the risk is a false claim about native tier performance.

NOTE: The Lean theorem and the measured wall-clock evidence are separate results. The model bound does not prove wall-clock time.

NOTE: The protected archive `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` stayed excluded from every scan and read.
