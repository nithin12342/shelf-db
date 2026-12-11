# Production ABI hardening and trilateral benchmark preparation plan

Timestamp: 2026-11-29_11-21-47, local time 11:21:47 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `c24b9595c01d845b4c77b8646f714b18b5fd76b5`.

## 1. Result

This plan lists the code work that closes the ABI gaps and brings the code to production scale. It also lists the preparation for a trilateral run. The run places the original Rust ShelfDB, the multi-stack ShelfDB, and the external databases in one controlled harness. Benchmark execution itself stays outside this plan. This document is planning only. No code was changed and no command was executed for this plan except read and discovery.

## 2. Scope and exclusions

1. In scope. ABI version gates, layout assertions, unsafe boundary work, fuzz gates, sanitizer gates, hardware path reporting, source reporting, production error handling, test and debug method, benchmark preparation.
2. Out of scope. Benchmark execution, neural-network work, new language tiers, result ranking across eras.
3. The two eras use different workloads. This plan keeps their identity. It does not merge their numbers.
4. The protected archive stays excluded from every scan and every read.

## 3. Part A: ABI and production hardening nodes

The order follows the existing hardening plan. Each node names the files that the change touches. Each node names its gate.

### H-01, native ABI version gate

Goal. Reject a native library whose ABI version does not match the Rust mirror.

Current state. `native/include/sheaf_kernel.h` declares `sheaf_kernel_abi_version`. `native/kernel-cpp/src/cpu_features.cpp` returns version `1`. `crates/sheaf-native/src/abi.rs` declares the extern. No code calls the function during adapter setup. The storage and WAL headers have no version symbol.

Changes.

1. Add `#define SHEAF_ABI_VERSION 1u` to `native/include/sheaf_kernel.h`, `native/include/sheaf_storage.h`, and `native/include/sheaf_wal.h`.
2. Add `sheaf_storage_abi_version` and `sheaf_wal_abi_version` to those headers.
3. Implement both symbols in `native/storage-zig/src/exports.zig` and `native/wal-c/src/wal_slab.c` or a new small version source file.
4. Add both extern declarations in `crates/sheaf-native/src/storage/ffi.rs` and `crates/sheaf-native/src/wal/ffi.rs`.
5. Add a `verify_abi()` function in `crates/sheaf-native/src/backends.rs`. It calls all three version functions before any adapter is returned.
6. On mismatch, return a named error. Do not fall back silently. Report the expected version, the observed version, and the tier name.

Gate. Native and fallback builds pass. A test fixture that returns a wrong version is rejected with the named error.

### H-02, Rust layout assertions

Goal. Make layout drift a compile error.

Current state. `abi.rs` holds `SheafComplexDesc` and `OpaqueHandle`. `storage/ffi.rs` holds `SheafSpineSoA`, `SheafArena`, and `SheafBcsfBlockHeader`. `wal/ffi.rs` holds the WAL record structures. No compile-time size or alignment assertions exist.

Changes.

1. Add `const _: () = assert!(size_of::<T>() == EXPECTED)` and `assert!(align_of::<T>() == EXPECTED)` for every `#[repr(C)]` struct in the three files.
2. Derive each expected value from the matching C header. Do not guess a number.
3. Add a test fixture crate that defines a wrong size and assert that the build fails.

Gate. A wrong size breaks the build in the fixture. Normal builds stay clean.

### H-03, replace byte-to-struct copies

Goal. Remove `transmute_copy` from the storage adapter.

Current state. `crates/sheaf-native/src/storage/native.rs` uses `transmute_copy` at line 64 for the spine and at line 132 for the BCSF header. This relies on layout and endianness assumptions.

Changes.

1. Replace each copy with explicit field reads into a caller-sized byte buffer. Use little-endian encoding for integers and floats.
2. Keep the existing `SPINE_BYTES` and `BCSF_HEADER_BYTES` constants as capacity checks.
3. Return `InvalidArgument` when capacity does not match. Do not truncate.
4. Keep the native and fallback formats byte compatible.

Gate. Storage parity tests pass on the native path and the fallback path. No `transmute_copy` remains in the crate.

### H-04, pointer lifetime contracts

Goal. Make every borrowed slice contract explicit and enforce lengths.

Current state. `crates/sheaf-native/src/kernel/native.rs` builds `SheafComplexDesc` from `ComplexSpec` slices. The descriptor borrows those slices and must not escape the call. Comments state the rule. The type system does not enforce it.

Changes.

1. Introduce a lifetime-bound wrapper around `SheafComplexDesc` in `abi.rs` or `kernel/native.rs`.
2. Make the wrapper carry the lifetime of the source slices.
3. Add length validation at the boundary for every pointer argument. Reject null where null is not allowed.
4. Keep the existing `// SAFETY` comments and expand them with the enforced length rule.

Gate. Clippy passes. Malformed length tests return named errors. No test crashes.

### H-05, ABI fuzz gate

Goal. Cover malformed input at the ABI boundary.

Changes.

1. Create `crates/sheaf-native/tests/abi_fuzz.rs`.
2. Add deterministic cases. Use null pointers, zero counts, oversized counts, small buffers, odd alignments, truncated headers, and bad magic values.
3. Assert a named error for every case. Assert no panic and no crash.

Gate. All cases pass on native and fallback builds.

### H-06, sanitizer gate

Goal. Run AddressSanitizer and UndefinedBehaviorSanitizer when a Linux host exists.

Changes.

1. Create a Linux script under `sheaf-db/scripts/`. Include the ASan and UBSan build and run commands for the native tests.
2. Run it in a Linux container from this Windows host.
3. On this host without a Linux runner, write `unsupported` with the named cause. Do not write a fake zero-error result.

Gate. Zero reported errors, or `unsupported` with the cause recorded.

### H-07, thread sanitizer gate

Goal. Check epoch and replication code for races.

Changes.

1. Add a ThreadSanitizer command to the same script for epoch and replication tests.
2. Apply the same `unsupported` rule when the runner is absent.

Gate. No race reported, or `unsupported` with the cause recorded.

### H-08, hardware path reporting

Goal. Keep hardware gaps explicit.

Current files. `crates/sheaf-native/src/ebpf/loader_unsupported.rs`, `native/wal-c/src/platform_uring.c`, `native/include/sheaf_rdma.h`, `crates/sheaf-native/src/wal/registered.rs`.

Changes.

1. Keep `unsupported` for `io_uring`, RDMA, and eBPF load on this host.
2. Record the target host requirements for each path. Name the kernel feature, the device, and the permission needed.
3. Write the result to `results/production_hardening_<timestamp>/H08_target_hosts.txt`.

Gate. Each target host check passes or reports the named cause.

### H-09, backend source in query output

Goal. Make the native or fallback source visible on every path.

Current state. `crates/sheaf-native/src/storage/page_scan.rs` has a `source()` function. `crates/sheaf-app` reports `backends` from `database.rs`. Other adapters do not expose a uniform source value.

Changes.

1. Add `fn source(&self) -> &'static str` to the kernel, storage, WAL, and ingress traits.
2. Return one of `cpp23`, `zig`, `c11`, or `rust-fallback`.
3. Add a `source` field to the query result in `crates/sheaf-app/src/api/result.rs`.
4. Keep the existing `backends` array for compatibility. Add the new field beside it.
5. Add a test that asserts each source value on a forced path.

Gate. Every adapter reports a source. The test asserts the four values.

## 4. Part B: production-scale code improvements

These items are separate from the nine ABI nodes. They bring the code to production scale.

### P-01, one error taxonomy

Define one named error enum for the native boundary. Replace string-only errors at the ABI edge. Keep the existing error variants where they already have names. Add context for tier, expected value, and observed value. Files: `sheaf-native/src/lib.rs`, `sheaf-kernel/src/lib.rs`, `sheaf-app/src/api/result.rs`.

### P-02, request bounds

The app already bounds requests at 65536 bytes. Add bounds for each field inside a request. Validate length prefixes before allocation. Apply this to `server.rs`, `pgwire.rs`, and the ingress framed transport. Return a named error on violation.

### P-03, resource limits

Make row limits and result byte limits explicit. The baseline nested-loop plan already exceeded 100000 candidates on query Q11. Return a named limit error instead of a partial result. Add configuration for the limit with a safe default.

### P-04, durability verification

Add recovery tests that inject torn tails, flipped bytes, and stale epochs. Exercise both A and B epoch slots. Keep the BLAKE3 frame mode and the CRC32C frame mode distinct in the report. Files: `wal-c/src/frame_blake3.c`, `wal-c/src/epoch_header.c`, `sheaf-native/src/wal/fallback.rs`.

### P-05, concurrency stress

Add a stress test for epoch guards and shared adapters. Keep the rule that no unsafe `Send` implementation is added. Record the assertion that the database owner stays serial.

### P-06, observability

Emit structured diagnostics for every query. Include backend source, plan steps, row counts, page skip counts, energy certificate, and epoch. Keep the fields stable so the benchmark runner can read them.

### P-07, configuration

Create one configuration structure. Replace scattered environment reads. Validate values at startup. Report the active configuration in the diagnostics.

### P-08, build reproducibility

Keep `build.rs` toolchain probing for kernel, storage, and WAL. Record which tier linked. Make the fallback explicit and reported through H-09. A build with no toolchain must stay buildable and testable.

### P-09, file size rule

Keep every code file under 500 lines. Add new features as new files. Do not grow an existing file to hold a new feature.

### P-10, proof drift gate

Keep `sheaf-proofs/tests/lean_drift.rs` green. Check the generated rules against the Lean statements before each accepted node. Report drift as a failure.

## 5. Part C, test and debug method

1. Use the phase order. Planning, architecture, file design, code skeleton, implementation, compilation, execution, verification, accepted, next node.
2. Do not write implementation logic before `SKELETON.md` holds the bounded contexts, aggregates, and invariants.
3. Compile a stubbed skeleton clean before filling bodies.
4. Write a test for each feature. Call the production path with real input. Compare the output with a stated expected result.
5. Do not hard-code an expected result in the feature code or in the test.
6. Do not add a silent fallback. A declared fallback must report its use and return an explicit result.
7. A platform-gated feature reports `unsupported` with a clear error. It does not return a fake result.
8. For each correction, state the goal, trace the implicated files by responsibility, apply the minimum diff, then run `git diff --name-only`. Verify adjacent sibling paths before closing the correction.
9. Record the test command and the test output in the evidence file.
10. A feature with no passing test is not complete.

## 6. Part D, trilateral benchmark preparation

This part prepares a run. It does not run a benchmark.

### D-01, three entities

1. Original Rust ShelfDB. The pure Rust build of the perfected era. Native query path is TQL with DQL as its query layer. SQL is a translation layer into that DQL.
2. Multi-stack ShelfDB. The `combined-stack-feature-improvement` build with Zig storage, C11 WAL, and C++23 kernel. Report the source for each path.
3. External databases. SQLite, DuckDB, PostgreSQL, MariaDB, Redis, Valkey, ScyllaDB, Neo4j, MongoDB, Kdb+, TimescaleDB, InfluxDB, QuestDB.

### D-02, two era query sets

Keep the sets separate. Do not rank across them.

Era A, the original Rust era. Use the five workloads from `docs/reports/BENCHMARK_RESULTS_50_TEST_CASES_2026-10-28.md`. Use durable single-row write, six million row join, six million row scan, IMDb cold ingest, and the one-dimensional tick slice. Add the 12 SQL statements from `docs/reports/SQL_TQL_CORPUS_2026-11-22_11-53-08.md` with their rendered TQL.

Era B, the current multi-stack era. Use the four TPC-H-like queries Q01, Q05, Q14, Q10. Use the four Kdb+ tick queries. Use the five-row fraud join. Use the TSBS query types `single-groupby-1-1-1` and `lastpoint`.

### D-03, a pure Rust build switch

Add a build feature named `pure-rust` that forces the fallback adapters. Keep the native build as the default. Both builds must report their sources through H-09. This gives the runner two ShelfDB binaries from one code base.

### D-04, frozen corpus

Create one corpus folder with the exact text for each query. Store SQL, rendered TQL or DQL, q text, and TSBS query files. Store the dataset manifest with row count and checksum beside each entry. Freeze the corpus before the run. Do not edit it during the run.

### D-05, one central runner

Build one runner that reads a manifest. Each manifest entry names the entity, the era, the workload, the query file, the warm-up count, the measured pass count, and the expected checksum. The runner writes one result row per entry.

### D-06, isolation and windows

Run one database at a time. Use one central processing unit and 2 gigabytes of memory for each container. Use one worker. Record the observed start time and end time with the UTC offset. Stop the container before the next entry.

### D-07, measurement parity

Separate the timing columns. Use one column for in-process time. Use one column for process wall time. Use one column for client round trip. Never merge them. State the scope beside every number.

### D-08, workload classification

Classify each task as in-structure or out-of-structure. In-structure tasks use topological selection, boundary restriction, harmonic solve, section emission, or fiber joins. Key-value `SET` and `GET` are out of structure for ShelfDB. Record a named cause instead of a win or a loss. Do not count out-of-structure work as unfinished database functionality.

### D-09, lifecycle cost

For pre-folded tasks, record build time and query time as one lifecycle row. Keep the two numbers visible. Do not hide the build cost and do not ignore the query gain.

### D-10, gates for the run

1. Row checksum must match the expected value.
2. Native or fallback source must be recorded for every ShelfDB row.
3. A fallback must be marked with its cause and must not be reported as a win.
4. An unavailable benchmark must record `unsupported` with the named cause.
5. No cross-era ratio may be written.
6. Every evidence file must name the remote, branch, top commit, and observed time window.

## 7. Part E, Odin and Nim assessment

### Odin

Odin is not useful for the production goal now. The math tier is C++23, the storage tier is Zig, and the hardware tier is C11. Odin would add a sixth language and a sixth ABI boundary without filling a gap. Its ecosystem is small and its toolchain guarantees are weaker than the current tiers.

A narrow future use is possible. If the C++23 runtime dispatch proves limiting for one SIMD kernel, Odin can prototype that single kernel. The prototype stays out of the production ABI until it passes parity tests. Give it no production credit now.

### Nim

Nim is not useful for the production goal now. Its memory model overlaps Rust orchestration. Its C backend would add a second glue layer beside the existing native adapters. The benchmark harness already uses Python, so Nim adds no needed tooling.

A narrow future use is possible. Nim can write offline tooling or a manifest validator. It must not enter the hot path or the ABI boundary. Give it no production credit now.

### Decision

Keep the five-language stack. Revisit Odin or Nim only after H-01 through H-09 pass and a named gap remains that the current languages cannot fill.

## 8. Execution order

1. H-01 and H-02. Stop silent ABI drift and layout drift.
2. H-03 and H-04. Make the unsafe boundary explicit.
3. H-05. Add malformed input coverage.
4. P-01 through P-03. Make errors, bounds, and limits production grade.
5. H-06 and H-07. Add sanitizer gates with `unsupported` reporting.
6. H-08. Record hardware target gates.
7. H-09 and P-06. Make source and diagnostics visible to the runner.
8. P-04, P-05, P-07 through P-10. Finish durability, concurrency, configuration, build evidence, file size, and proof gates.
9. D-01 through D-10. Prepare the trilateral harness. Do not execute the run.
10. Commit each file change separately. Push once after all changes pass their gates.

## 9. Warnings and notes

- **CAUTION:** Do not merge the two benchmark eras into one ranking. The workloads differ.
- **CAUTION:** Do not report a fallback or an `unsupported` result as a performance win.
- **NOTE:** DQL is the query layer of TQL. SQL reaches it through a translation layer. Evaluate the native DQL path first.
- **NOTE:** This is a plan only. No code file was created or changed for this task.
- **NOTE:** No commit or push was executed for this task. The user restricted commands to read and discovery.
- **NOTE:** The protected archive remains excluded.
