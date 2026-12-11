# Master execution plan: universal cellular sheaf

Timestamp: 2026-12-11_17-00-40 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `e7d7915914fabaded4238696437cf34f020d8991`.

## 1. Objective

Close all 57 unsupported complexity rows with a universal sheaf model. Implement the verified architecture in C, C++, Zig, and Rust. Compile and test with zero errors. Commit per file and push once. Stop after the push.

## 2. Hard constraints

1. No benchmark runs. Gate B1 is skipped.
2. No credentials, Docker, or external database processes.
3. No `sorry` in any compiled Lean 4 project.
4. No `BackendUnavailable` stub in the final native path.
5. Each source file stays under 500 lines.
6. No `.html` file is staged or committed.
7. Push only after all commits. Stop immediately after the push.

## 3. Toolchain facts

| Tool | Version | Path state |
|---|---|---|
| Lean | 4.37.0-rc1 | available through `lake +leanprover/lean4:v4.37.0-rc1` |
| Zig | 0.17.0 | on PATH |
| GNU C | 16.2.0 MinGW-W64 | on PATH as `gcc` |
| GNU C++ | 16.2.0 MinGW-W64 | on PATH as `g++` |
| Rust | cargo and rustc | on PATH |

`cl` and `clang` are absent. The C and C++ layers use the GNU toolchain.

## 4. DAG

```text
STAGE 1
  Agent A  Lean universal model, close 57 rows
  Agent B  C ABI, C slab allocator, C++ SIMD kernels
     |
  GATE 1  Lean build exit 0 and C/C++ static library builds
     v
STAGE 2
  Agent C  Zig kernels, build.rs static linkage, remove BackendUnavailable
  Agent D  Procedural macros, descriptor consolidation, codec fusion, temporal slabs
  Agent E  TQL surface for all new operators
     |
  GATE 2  cargo build --workspace --all-targets and cargo test --workspace exit 0
     v
STAGE 3
  Lead  verification report, granular commits, one push, stop
```

## 5. File ownership

Each worker owns disjoint files. No worker edits another worker's files. The lead applies shared registrations after the workers finish.

| Worker | Owned paths |
|---|---|
| A | `tools_work/lp/prof/production/2026-12-11_17-00-40_universal-sheaf/01_lean/**` |
| B | `csrc/**`, `crates/sheaf-sys/**` |
| C | `zig/**`, `crates/sheaf-app/build.rs`, `crates/sheaf-runtime/build.rs`, native FFI files in `sheaf-app` and `sheaf-runtime` |
| D | `crates/sheaf-kernel-macros/**`, new descriptor and codec files in `sheaf-core`, `sheaf-codec`, `sheaf-storage`, `sheaf-runtime` |
| E | parser, AST, planner, evaluator, and TQL tests in `sheaf-query` and `sheaf-app` |

## 6. Gate commands

| Gate | Command | Pass condition |
|---|---|---|
| G1 Lean | `lake +leanprover/lean4:v4.37.0-rc1 build` | exit 0, no `sorry` |
| G1 native | `gcc -c` and `g++ -c`, then `ar rcs libsheaf_native.a` | archive exists |
| G2 build | `cargo build --workspace --all-targets` | exit 0 |
| G2 test | `cargo test --workspace` | 0 failed |
| G3 push | `git push origin combined-stack-feature-improvement` | remote updates |

## 7. Provenance rule

Every new source file carries timestamp `2026-12-11_17-00-40`, the remote, the branch, and the base commit in its header. Every report carries the same values and the real `git rev-parse HEAD` at writing.
