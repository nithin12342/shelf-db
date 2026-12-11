# Lean proof bundle execution results

Timestamp: 2026-12-11_14-19-04 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `8e1eeaacc2158705ed230999873c2cb545bd5539`.
Source archive: `d_complete_2026-12-10_155403.zip` at the repository root.

## 1. Answer

Everything in the ZIP ran successfully. All 18 Lean 4 projects built with exit code 0. All 433 Lean files in those projects checked with exit code 0. All 7 Fortran sources compiled and ran with exit code 0. No built proof contains `sorry`, `admit`, or `axiom`.

## 2. Table 1, Lean 4 projects

Each row is one lake project. The columns give the build exit code, the number of checked files, and the check result.

| Project | Build exit | Files checked | Files passed | Result |
|---|---:|---:|---:|---|
| operation, sheafdb-lean4-formal-model | 0 | 6 | 6 | pass |
| production, theory-verification | 0 | 3 | 3 | pass |
| production, overhaul-plan-verification | 0 | 7 | 7 | pass |
| production, autonomous B01 | 0 | 6 | 6 | pass |
| production, autonomous B02 | 0 | 8 | 8 | pass |
| production, autonomous B03 | 0 | 11 | 11 | pass |
| production, autonomous B04 | 0 | 11 | 11 | pass |
| production, autonomous B05 | 0 | 11 | 11 | pass |
| production, autonomous B06 | 0 | 6 | 6 | pass |
| production, autonomous B07 | 0 | 6 | 6 | pass |
| production, unified-migration-proof | 0 | 7 | 7 | pass |
| production, graph-agent-loop | 0 | 302 | 302 | pass |
| production, three-doc-efficiency-proof | 0 | 4 | 4 | pass |
| production, full-architecture-operation-proof | 0 | 22 | 22 | pass |
| production, comprehensive-overhaul-proof | 0 | 11 | 11 | pass |
| production, arrow-osbypass-complexity | 0 | 4 | 4 | pass |
| production, complexity-txt-lean-proof | 0 | 4 | 4 | pass |
| production, architecture-win-improvements | 0 | 4 | 4 | pass |
| Total | 0 fails | 433 | 433 | pass |

The toolchain is Lean 4.37.0-rc1 with Lake 5.0.0. The run started at 2026-12-11T08:36:11Z and ended at 2026-12-11T08:48:42Z. Local time is UTC+05:30.

## 3. Table 2, Fortran checks

Each row is one compiled Fortran source. The columns give the compile exit code, the run exit code, and the printed verdict.

| Source | Compile exit | Run exit | Verdict |
|---|---:|---:|---|
| cayley_stride.f90, operation | 0 | 0 | PASS, four rotations orthogonal |
| verify_theory.f90, theory-verification | 0 | 0 | PASS, all theoretical checks hold |
| cayley_stride.f90, overhaul-plan | 0 | 0 | PASS, four rotations orthogonal |
| heat_diffusion.f90, overhaul-plan | 0 | 0 | pass, energy decreases each step |
| verify_theory.f90, overhaul-plan | 0 | 0 | PASS, all theoretical checks hold |
| migration_parity.f90, unified-migration | 0 | 0 | PASS, old and new paths agree |
| access_bench.f90, arrow-osbypass | 0 | 0 | PASS, sequential access is faster |

The Cayley check prints a maximum deviation of `0.11921E-06` on cases 3 and 4 and zero on cases 1 and 2. The theory check prints `delta = 2.0000`, `energy = 4.0000`, and `x.Lx = 4.0000`. The conjugate-gradient check prints 2 iterations and a relative residual of `0.14575E-14`.

## 4. Method and evidence

1. I copied the ZIP to `tools_work/d_complete_2026-12-10_155403_extracted_2026-12-11_13-33-00/` and listed 5,699 entries.
2. I copied the `prof/` tree to the shorter path `tools_work/lp/` because long Windows paths blocked some Lake object files.
3. The runner `tools_work/run_lean_bundle_2026-12-11_13-33-00.ps1` loops over every `lakefile.toml`. It runs `lake +leanprover/lean4:v4.37.0-rc1 build`, then `lake env lean` on every Lean file in the project.
4. The runner compiles every `.f90` source with GNU Fortran 16.2.0 and runs the executable with the MinGW runtime directory on `PATH`.
5. Evidence files: `tools_work/lp_results/SUMMARY.json`, `tools_work/lp_results/P01` to `P18`, and `tools_work/lp_results/fortran/F01.txt` to `F07.txt`.

## 5. End-to-end proof output

The first project prints the fixture result recorded in its own verification summary:

```text
[(1, 10), (3, 14)]
[(1, 10), (3, 14)]
8
```

Line 1 is the relational join. Line 2 is the bit-sieve pullback. The two lines match. Line 3 is the next fiber offset.

## 6. Warnings and notes

- **CAUTION:** Four files under `03_code-skeleton/` still contain `sorry`. They are stub templates and are not part of any lake project. No compiled project file contains a placeholder.
- **NOTE:** The ZIP also holds an old snapshot of the repository with the pre-reorganization layout. I did not restore or apply that snapshot.
- **NOTE:** The extracted bundle and all evidence live under the Git-ignored `tools_work/` folder. No proof source was added to the repository.
- **NOTE:** The first two runner attempts had script defects and produced partial evidence. This report uses the third, corrected run only.
- **NOTE:** I did not push. The user did not ask for a push in this task.
