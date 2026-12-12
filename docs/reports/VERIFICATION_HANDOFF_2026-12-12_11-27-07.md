# Verification handoff: formal tool installation and completion

Timestamp: 2026-12-12_11-27-07 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `bb423b393fbec2e389e41fe158d7fa87c48a585c`.
Pushed remote commit: `f57660c4fdbd735c1bc931bddcceebf7fa7817df`. The local commit `bb423b3` is not pushed.

## 1. Objective

Finish the post-code formal verification pipeline. Do not run benchmarks. Do not start Docker or external databases. Commit all evidence, then push once.

## 2. Current state

| Component | State |
|---|---|
| Ubuntu WSL 22.04 | installed, root user works |
| Rust in WSL | installed at `/root/.cargo/bin/cargo` |
| Main Charon | built at `/root/verif-tools/charon/bin/charon` |
| Aeneas | not built. Missing OCaml libraries. |
| Aeneas pinned Charon | cloned at `/root/verif-tools/aeneas/charon`, commit `f981ec142c425fd41aa6b1087112af0cb55c9409` |
| Alive2 | configured with LLVM 14, build failed. Rebuild with LLVM 17. |
| CBMC | 5.12, works |
| clang | 14, works. LLVM 17 must be added. |
| Alive2 `alive-tv` | absent |

`charon --version` reports an unexpected argument. Use `charon --help | head` to confirm Charon is present.

## 3. Table 1, Windows paths

Each row is one path. The last column gives its role.

| Path | Role |
|---|---|
| `C:\Users\thela\OneDrive\Desktop\folder\shelf-db` | repository root |
| `...\tools_work\install_verif_tools_ubuntu.sh` | tool installer script |
| `...\tools_work\run_blocked_verification_ubuntu.sh` | blocked verification runner |
| `...\tools_work\check_verif_tools.sh` | tool-state check |
| `...\tools_work\check_verif_builds.sh` | build-state check |
| `...\verif\cbmc\verify_c_abi.c` | CBMC ABI harness |
| `...\sheaf-db\proofs\after-code-lean-verification` | post-code Lean project |
| `...\sheaf-db\crates\sheaf-verif-extract` | pure Rust extraction crate |

## 4. Table 2, WSL paths

Each row is one path. The last column gives its role.

| Path | Role |
|---|---|
| `/root/verif-tools/charon` | latest Charon clone. Keep. |
| `/root/verif-tools/charon/charon/target` | Cargo build cache. Delete only if Charon rebuild fails. |
| `/root/verif-tools/charon/bin/charon` | built Charon binary. Keep. |
| `/root/verif-tools/aeneas` | Aeneas source. Keep. |
| `/root/verif-tools/aeneas/charon` | pinned Charon for Aeneas. Keep. Do not replace with latest. |
| `/root/verif-tools/aeneas/charon/crates/minirust` | pinned Charon submodule. Keep. |
| `/root/verif-tools/aeneas/charon/bin/charon` | pinned Charon binary Aeneas needs. Must be built. |
| `/root/verif-tools/aeneas/_build` | Dune output. Safe to delete and rebuild. |
| `/root/verif-tools/alive2` | Alive2 source. Keep. |
| `/root/verif-tools/alive2/build` | CMake build directory configured with LLVM 14. Delete and recreate. |
| `/root/.cargo/bin/cargo` | Rust tool. Keep. |
| `/root/.rustup/toolchains/nightly-2026-11-25-x86_64-unknown-linux-gnu` | Charon pinned nightly. Do not delete. |
| `/root/.opam` | OCaml switch `aeneas-env`. Keep. |
| `/usr/lib/llvm-14` | system LLVM 14. Do not delete. |
| `/usr/lib/llvm-17` | LLVM 17 to install. Required by current Alive2. |
| `/usr/bin/cbmc`, `/usr/bin/re2c`, `/usr/bin/z3` | verification tools. Keep. |
| `/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db` | Windows repo mount inside WSL. |

## 5. Table 3, redundant or failed artifacts

Each row is one artifact. The last column gives the action.

| Artifact | Action |
|---|---|
| `/root/verif-tools/alive2/build` | delete and rebuild with LLVM 17 |
| `/root/verif-tools/charon/charon/target` | delete only after a failed Charon build |
| `/root/verif-tools/aeneas/charon/target` | delete only after a failed pinned Charon build |
| `/root/verif-tools/aeneas/_build` | delete only after a stale Dune error |
| `/usr/lib/llvm-14` | keep. Ubuntu uses it. |
| `/root/verif-tools/charon` | keep. Main Charon is built here. |
| `/root/verif-tools/aeneas/charon` | keep. Aeneas needs this pinned clone. |
| Windows `C:\Users\thela\AppData\Local\Temp\opencode\sheaf_abi_verify_*` | ephemeral. Safe to ignore or delete. |

## 6. Step 0, update all packages

Run as root in WSL:

```bash
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get full-upgrade -y
opam update
eval "$(opam env)"
opam upgrade -y
rustup update
```

## 7. Step 1, install LLVM 17

```bash
wget https://apt.llvm.org/llvm.sh -O /tmp/llvm.sh
chmod +x /tmp/llvm.sh
/tmp/llvm.sh 17
apt-get install -y llvm-17-dev clang-17 libclang-17-dev lld-17
ls -d /usr/lib/llvm-17
clang++-17 --version | head -1
```

## 8. Step 2, verify main Charon

```bash
export PATH="$HOME/.cargo/bin:$HOME/verif-tools/charon/bin:$PATH"
export CARGO_BUILD_JOBS=1
export CARGO_PROFILE_RELEASE_DEBUG=false
export RUSTFLAGS="-C debuginfo=0"
charon --help | head -5
```

If `charon` is missing, rebuild:

```bash
cd "$HOME/verif-tools/charon"
make build-charon-rust
```

## 9. Step 3, build Aeneas

```bash
eval "$(opam env)"
opam install -y logs menhir ppx_deriving_hash ppx_deriving_yojson

cd "$HOME/verif-tools/aeneas"
export CARGO_BUILD_JOBS=1
export CARGO_PROFILE_RELEASE_DEBUG=false
export RUSTFLAGS="-C debuginfo=0"
make setup-charon
eval "$(opam env)"
make -j1
find . -type f -name aeneas -perm -u+x | head
```

If the pinned Charon is wrong, reset it:

```bash
cd "$HOME/verif-tools/aeneas/charon"
git fetch --all
git checkout f981ec142c425fd41aa6b1087112af0cb55c9409
git submodule update --init --recursive
```

## 10. Step 4, build Alive2 with LLVM 17

```bash
cd "$HOME/verif-tools/alive2"
rm -rf build && mkdir build && cd build
cmake -GNinja -DCMAKE_BUILD_TYPE=Release -DBUILD_TV=ON \
  -DCMAKE_C_COMPILER=clang-17 \
  -DCMAKE_CXX_COMPILER=clang++-17 \
  -DLLVM_DIR=/usr/lib/llvm-17/lib/cmake/llvm \
  -DClang_DIR=/usr/lib/llvm-17/lib/cmake/clang ..
ninja -j1
find . -type f -name alive-tv -perm -u+x | head
```

## 11. Step 5, run verification

```bash
export PATH="$HOME/.cargo/bin:$HOME/verif-tools/charon/bin:$HOME/verif-tools/aeneas/bin:$HOME/verif-tools/alive2/build:$PATH"
cd /mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/tools_work
bash run_blocked_verification_ubuntu.sh
```

Expected results:

| Command | Expected output |
|---|---|
| `charon cargo` | `.llbc` file in `after-code-lean-verification/extracted` |
| `aeneas -backend lean` | generated Lean modules in `after-code-lean-verification/Extracted` |
| `cbmc` | `VERIFICATION SUCCESSFUL` |
| `clang++` | `simd_pullback.ll` exists |
| `alive-tv` | `Transformation seems to be correct!` |

## 12. Step 6, repository completion

1. Run `cargo test --workspace` in `sheaf-db`. Must report 0 failed.
2. Run both Lean builds. Both must exit 0.
3. Run `zig build test` in `sheaf-db/zig`. Must exit 0.
4. Check `git ls-files '*.html'` returns 0 paths.
5. Commit each new evidence file separately.
6. Push once: `git push origin combined-stack-feature-improvement`.
7. Stop immediately after the push.

## 13. Warnings and notes

- **CAUTION:** Keep Aeneas on the pinned Charon commit. Do not replace it with the latest Charon.
- **CAUTION:** Do not delete `/usr/lib/llvm-14`. Ubuntu depends on it.
- **NOTE:** No benchmark may run. Gate B1 stays skipped.
- **NOTE:** No Docker or external database service may start.
- **NOTE:** The local commit `bb423b3` is not pushed. The next agent must push it after verification.
