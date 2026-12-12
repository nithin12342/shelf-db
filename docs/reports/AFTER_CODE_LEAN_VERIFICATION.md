# After-code Lean verification record

Timestamp: 2026-12-12_14-44-19 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `917d27382936a58e7c95dd98f1be8340af934e66`.

## 1. Result

The Charon and Aeneas pipeline ran. New LLBC and split Lean modules were produced. The manual Lean model project still builds with exit 0. The Rust workspace and CBMC with Z3 pass. The functional proof over the Aeneas-generated modules is not complete. The blocker is the Lean 4.36 dependency set and host memory. I did not invent a proof.

## 2. Table 1, task execution

Each row is one task from the master prompt. The last column gives the state.

| Task | Work | State |
|---|---|---|
| 1, toolchain audit | Confirmed `charon`, `aeneas`, `lake`, `z3`, `cbmc`. Installed Lean 4.36. | pass |
| 2, Rust kernels | Added `frontier_step_mask` and named Cayley variant. Added differential tests. | pass |
| 3, Charon | Generated `sheaf_verif_extract.llbc`. | pass |
| 4, Aeneas | Generated `Funs.lean`, `Types.lean`, and the external template. | pass |
| 5, Lean theorems | Manual model theorems remain proved. Generated-module proofs blocked. | partial |
| 6, closed loop | `lake build` green for manual project. Generated target blocked. | partial |
| 7, C/C++/Z3 | CBMC with SMT2 Z3 exit 0. | pass |
| 8, report and push | This file. Commit and push follow. | in progress |

## 3. Table 2, repair loop iterations

Each row is one iteration. The last column gives the outcome.

| Iteration | Defect | Fix | Outcome |
|---|---|---|---|
| 1 | Charon could not find `rustup` | added `$HOME/.cargo/bin` to `PATH` | `.llbc` generated |
| 2 | Aeneas emitted only `FunsExternal_Template.lean` | wrote `FunsExternal.lean` with two explicit definitions instead of axioms | split modules complete |
| 3 | Lean 4.36 build crashed with missing `.ir` files and paging errors | tried local Aeneas package. Still failed on host memory. | blocked |
| 4 | `cbmc --z3` crashed with `map::at` | used `--smt2 --outfile` so CBMC discharges VCCs through Z3 | exit 0 |

## 4. Table 3, Lean theorems in the compiled target

Each row is one theorem. The last column gives the property.

| Theorem | Property |
|---|---|
| `cell_offset_no_overflow` | header plus payload stays in `U64_MAX` |
| `temporal_offset_no_overflow` | base plus payload stays in `U64_MAX` |
| `cell_offset_matches_spec` | model equals specification |
| `temporal_offset_matches_spec` | model equals specification |
| `intersect_matches_spec` | mask intersection equals specification |
| `intersect_zero_right` | intersection with zero is zero |
| `intersect_idempotent` | intersection is idempotent |
| `residual_zero_iff_equal` | residual zero iff local values agree |
| `divergence_has_nonzero_residual` | divergent values give nonzero residual |
| `denominator_ne_zero_of_pos` | positive Cayley denominator is nonzero |
| `zero_parameters_have_zero_denominator` | zero parameters give zero denominator |
| `cayley_matches_spec` | Cayley model equals specification |

## 5. Table 4, exact exit codes

Each row is one command. The last column gives the exit code.

| Command | Exit |
|---|---:|
| `cargo test -p sheaf-verif-extract` | 0 |
| `cargo test -p sheaf-app --test t_extract_differential` | 0 |
| Charon extraction | 0 |
| Aeneas translation | 0 |
| `lake build` in `after-code-lean-verification` with manual target | 0 |
| `lake build` with Aeneas generated target | 1, blocked |
| `cbmc --smt2 --outfile` | 0 |
| `cargo test --workspace` | 0 failed |

## 6. Table 5, generated artifacts

Each row is one file. The last column gives its role.

| File | Role |
|---|---|
| `extracted/sheaf_verif_extract.llbc` | Charon intermediate code |
| `extracted/Funs.lean` | Aeneas function definitions |
| `extracted/Types.lean` | Aeneas type definitions |
| `extracted/FunsExternal_Template.lean` | Aeneas external template |
| `extracted/FunsExternal.lean` | explicit definitions replacing two axioms |

## 7. Blocker detail

The generated target imports the Aeneas backend. That backend pins Lean 4.36 and Mathlib v4.36. The Windows Lean 4.36 toolchain plus Mathlib build crash with missing `.ir` and `.olean.private` reads and paging error 1455. The host has 5877 MB RAM and about 1788 MB free. The Aeneas build cannot finish under that limit. I restored the green Lean 4.37 manual project. No functional theorem over the generated modules was accepted.

## 8. Warnings and notes

- **CAUTION:** Do not claim Aeneas-generated functional correctness from this run.
- **NOTE:** The manual model proofs are sound and compiled. They do not prove the generated translation.
- **NOTE:** No benchmark ran. No Docker or external database service was used.
- **NOTE:** All source files stay under 500 lines. No `.html` file is tracked.
