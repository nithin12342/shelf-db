# Aeneas multi-language verification record

Timestamp: 2026-12-11_19-53-30 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit at writing: `2e268c846cb15618713e4782b5122721f0305812`.

## 1. Result

The post-code verification project builds in Lean 4 with zero `sorry`, zero `admit`, and zero new axioms. The Rust workspace tests pass. The Zig runtime safety specification tests pass. Charon, Aeneas, CBMC, clang, and Alive2 are absent on this host, so those commands are reported as `unsupported` with named causes. No benchmark ran.

## 2. Table 1, installed tool versions

Each row is one tool. The last column gives the version or the named cause.

| Tool | State | Version or cause |
|---|---|---|
| Lean and Lake | present | 4.37.0-rc1, Lake 5.0.0 |
| Rust cargo and rustc | present | on PATH |
| Zig | present | 0.17.0 |
| GNU C and C++ | present | 16.2.0 MinGW-W64 |
| cmake and ninja | present | MinGW-W64 |
| clang and clang++ | absent | no binary on PATH |
| opam | absent | no binary on PATH |
| z3 | absent | not installed |
| cbmc | absent | not installed |
| make | absent | no binary on PATH |
| Charon | absent | requires OCaml and a Linux build |
| Aeneas | absent | requires OCaml and a Linux build |
| Alive2 | absent | requires clang and LLVM |
| apt-get | absent | no native Ubuntu host |

WSL2 is present. The Ubuntu 22.04 package installed, but the distribution did not register before this run. That is the cause of the Linux-only gaps.

## 3. Table 2, commands that passed

Each row is one command. The last column gives the observed result.

| Command | Result |
|---|---|
| `lake +leanprover/lean4:v4.37.0-rc1 build` in `after-code-lean-verification` | exit 0, 13 jobs |
| `lake +leanprover/lean4:v4.37.0-rc1 env lean AfterCodeVerification.lean` | exit 0 |
| `lake +leanprover/lean4:v4.37.0-rc1 build` in `universal-sheaf` | exit 0 |
| `cargo test --workspace` | 0 failed |
| `zig build test` in `sheaf-db/zig` | exit 0 |

## 4. Table 3, unsupported commands

Each row is one requested command. The last column names the cause.

| Command | Result | Named cause |
|---|---|---|
| `charon cargo --preset=aeneas --dest ...` | unsupported | Charon is not installed |
| `aeneas -backend lean ...` | unsupported | Aeneas is not installed |
| `cbmc verif/cbmc/verify_c_abi.c ...` | unsupported | CBMC is not installed |
| `clang++ -O2 -S -emit-llvm ...` | unsupported | clang is not installed |
| `alive-tv ...` | unsupported | Alive2 is not installed |
| `sudo apt-get update` | unsupported | no native Ubuntu host and no registered WSL distribution |

No result is invented for an unsupported command.

## 5. Table 4, Lean 4 theorems

Each row is one theorem in `after-code-lean-verification`. The last column gives the property proved.

| Theorem | Property |
|---|---|
| `cell_offset_no_overflow` | header plus payload stays within `U64_MAX` |
| `temporal_offset_no_overflow` | base plus payload stays within `U64_MAX` |
| `cell_offset_matches_spec` | model equals its declared specification |
| `temporal_offset_matches_spec` | model equals its declared specification |
| `intersect_matches_spec` | mask intersection equals its declared specification |
| `intersect_zero_right` | intersection with zero is zero |
| `intersect_idempotent` | intersection is idempotent on one mask |
| `residual_zero_iff_equal` | residual is zero exactly at equal values |
| `divergence_has_nonzero_residual` | divergent values give nonzero residual |
| `denominator_ne_zero_of_pos` | positive Cayley denominator is nonzero |
| `zero_parameters_have_zero_denominator` | zero parameters give zero denominator |
| `cayley_matches_spec` | Cayley model equals its declared specification |

These are direct Lean models. They are not Aeneas-generated modules. This difference is stated explicitly.

## 6. Table 5, Rust extraction functions

Each row is one pure function in `crates/sheaf-verif-extract`.

| Function | Model theorem |
|---|---|
| `cell_byte_offset` | `cell_offset_no_overflow` |
| `temporal_1cell_offset` | `temporal_offset_no_overflow` |
| `pullback_mask_intersect` | `intersect_matches_spec` |
| `gluing_cocycle_residual` | `residual_zero_iff_equal` |
| `cayley_so2_rational` | `denominator_ne_zero_of_pos` |

## 7. Repository hygiene

| Check | Result |
|---|---|
| Tracked `.html` files | 0 |
| Untracked `.html` files | 0 |
| `target/` staged | no |
| `.lake/` staged | no |
| `verif-tools/` staged | no |
| Benchmark commands run | 0 |
| External services started | 0 |

## 8. Warnings and notes

- **WARNING:** CBMC and Alive2 results are absent. Do not claim C or C++ formal verification from this run.
- **CAUTION:** The Aeneas path is blocked by missing OCaml tooling. The direct Lean models cover the same five functions at the model level.
- **NOTE:** The Ubuntu WSL install command is still running in the background. No result from it is used here.
- **NOTE:** Push happens once after this report is committed. Execution stops after the push.
