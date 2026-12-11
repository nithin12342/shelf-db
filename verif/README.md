# Post-code verification harness

Timestamp: 2026-12-11_19-53-30 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `2d70a0887206790bdf1de5b0b0a87c9b6942fea5`.

## 1. Tool state

| Tool | State | Cause or version |
|---|---|---|
| Lean and Lake | present | Lean 4.37.0-rc1 |
| Rust cargo and rustc | present | on PATH |
| Zig | present | 0.17.0 |
| GNU C and C++ | present | 16.2.0 MinGW-W64 |
| clang and clang++ | absent | no Windows binary on PATH |
| opam | absent | no Windows binary on PATH |
| cmake and ninja | present | MinGW-W64 |
| z3 | absent | not installed |
| cbmc | absent | not installed |
| make | absent | no Windows binary on PATH |
| Charon | absent | requires OCaml and a Linux build |
| Aeneas | absent | requires OCaml and a Linux build |
| Alive2 | absent | requires clang and LLVM |
| apt-get | absent | no native Ubuntu host |

WSL2 is present. The Ubuntu 22.04 package installed, but the distribution did not register before this run. The Linux-only tools are therefore unavailable.

## 2. Commands that ran

| Command | Result |
|---|---|
| `lake +leanprover/lean4:v4.37.0-rc1 build` in `after-code-lean-verification` | exit 0, 13 jobs |
| `lake +leanprover/lean4:v4.37.0-rc1 env lean AfterCodeVerification.lean` | exit 0 |
| `lake +leanprover/lean4:v4.37.0-rc1 build` in `universal-sheaf` | exit 0 |
| `cargo test --workspace` | 0 failed |
| `zig build test` in `sheaf-db/zig` | exit 0 |

## 3. Commands reported as unsupported

| Command | Result | Cause |
|---|---|---|
| `charon cargo --preset=aeneas --dest ...` | unsupported | Charon is not installed |
| `aeneas -backend lean ...` | unsupported | Aeneas is not installed |
| `cbmc verif/cbmc/verify_c_abi.c ...` | unsupported | CBMC is not installed |
| `clang++ -O2 -S -emit-llvm ...` | unsupported | clang is not installed |
| `alive-tv ...` | unsupported | Alive2 is not installed |

No result is invented for an unsupported command.

## 4. Files in this folder

| File | Role |
|---|---|
| `cbmc/verify_c_abi.c` | CBMC harness for the 64-byte ABI and slab bounds |
| `README.md` | Tool state and exact commands |

## 5. Notes

- The Aeneas role is filled by direct Lean 4 models in `after-code-lean-verification`. These are manual proofs, not Aeneas-generated modules. The report states that difference.
- No benchmark ran. No Docker or external database service started.
- No `.html`, `target/`, `.lake/`, or `verif-tools/` file is staged.
