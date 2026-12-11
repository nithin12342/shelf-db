# Production hardening plan

**Timestamp:** 2026-11-28_15-41-28, local time 15:41:28 +05:30 (Asia/Kolkata).
**Remote:** `origin https://github.com/nithin12342/shelf-db.git`.
**Branch:** `combined-stack-feature-improvement`.
**Top commit at writing:** `ae098c85722e43401b8662edd5a54f3df158e76a`.

## 1. Goal

This plan fixes the production gaps in the repository and in the C application binary interface (ABI). It excludes benchmark execution. The benchmark plans in `BENCHMARK_PLANS_2026-11-28_14-38-34/` own that work.

## 2. Node table

Table 1 answers this question: which hardening node fixes each gap. Rows are nodes. Columns are the node, the gap, the change, and the gate.

| Node | Gap | Change | Gate |
|---|---|---|---|
| H-01 | No native ABI version gate | Add ABI version constants to all three native headers. Call the version function during adapter setup and reject a mismatch. | Native and fallback builds pass. A forced wrong version is rejected. |
| H-02 | No Rust layout assertions | Add compile-time size and alignment checks for every `#[repr(C)]` struct in `sheaf-native`. | A wrong size breaks the build in a test fixture. |
| H-03 | `transmute_copy` in storage | Replace byte-to-struct copies with checked parsing or explicit field reads. | Storage parity tests pass on native and fallback paths. |
| H-04 | Raw pointer lifetime contracts | Add adapter comments and wrapper types that keep borrowed slices alive for one call. Add tests for length rejection. | Clippy passes. Malformed length tests pass. |
| H-05 | No ABI fuzz gate | Add fuzz-style deterministic tests for descriptors, null pointers, bad lengths, and small buffers. | All cases return named errors. No test crashes. |
| H-06 | No sanitizer gate | Add Linux commands for AddressSanitizer and UndefinedBehaviorSanitizer. Run them when a Linux host is available. | Sanitizer run reports zero errors, or reports `unsupported` with a named cause. |
| H-07 | No concurrency sanitizer gate | Add a Linux ThreadSanitizer command for epoch and replication tests. | ThreadSanitizer reports no race, or reports `unsupported`. |
| H-08 | Hardware paths not complete on this host | Keep `unsupported` reports for `io_uring`, RDMA, and eBPF load. Add target-host evidence requirements. | Each target host check passes or reports the named cause. |
| H-09 | Native fallback source not visible in all paths | Make every adapter expose `source()` in query output or diagnostics. | A test asserts `cpp23`, `zig`, `c11`, or `rust-fallback`. |

## 3. Execution order

1. H-01 and H-02 first. They stop silent ABI drift.
2. H-03 and H-04 next. They make the unsafe boundary explicit.
3. H-05 next. It adds malformed input coverage.
4. H-06 and H-07 next. They need Linux and may report `unsupported` on Windows.
5. H-08 next. It records target host gates.
6. H-09 last. It makes fallback visible to benchmark runs.

## 4. Benchmark and debugging cycle

The benchmark plans own database runs. Run one database pair at a time. Use one central processing unit and 2 gigabytes of memory.

For each run:

1. Record the observed start time and end time with the UTC offset.
2. Record the native or fallback source for every ShelfDB path.
3. Record the measured time for the opponent and for ShelfDB.
4. Mark a fallback with `fallback observed` and the named cause.
5. If a fallback occurs, stop the benchmark cycle for that pair.
6. Investigate that fallback. Fix its root cause.
7. Re-run the same pair only after the fix gate passes.

This cycle is now an instruction in both the global instruction file and the project instruction file.

## 5. Evidence layout

```text
results/production_hardening_<timestamp>/
  H01_version_gate.txt
  H02_layout_assertions.txt
  H03_storage_parse.txt
  H04_pointer_bounds.txt
  H05_abi_fuzz.txt
  H06_sanitizers.txt
  H07_thread_sanitizer.txt
  H08_target_hosts.txt
  H09_source_reporting.txt
  summary.md
```

Every evidence file must name the remote, branch, and top commit.

## 6. Acceptance gate

A hardening node is done only when all of the following hold:

1. The compiler passes.
2. A production path test passes with real input.
3. The test output is recorded in the evidence file.
4. A fallback reports its cause.
5. Structurally adjacent native and fallback paths still pass.
6. One file change gets one commit.

## Warnings

- **CAUTION:** Do not start H-06 or H-07 on this Windows host. Use a Linux container or a Linux target.
- **NOTE:** This plan fixes engineering gaps. It does not execute database benchmarks.
