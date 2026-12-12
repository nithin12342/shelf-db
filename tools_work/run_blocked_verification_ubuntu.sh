#!/bin/bash
# Timestamp: 2026-12-11_19-53-30 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Purpose: run the previously blocked verification commands with correct paths.

set -uo pipefail
export PATH="$HOME/.cargo/bin:$HOME/verif-tools/charon/bin:$HOME/verif-tools/aeneas/bin:$HOME/verif-tools/alive2/build:$PATH"
ROOT=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db
SHEAF=$ROOT/sheaf-db
DEST=$SHEAF/proofs/after-code-lean-verification
VERIF=$ROOT/verif
mkdir -p "$DEST/extracted" "$DEST/Extracted"

echo "== charon =="
cd "$SHEAF/crates/sheaf-verif-extract"
charon cargo --preset=aeneas --dest "$DEST/extracted" 2>&1 | tail -20
echo "charon_exit=${PIPESTATUS[0]}"

echo "== aeneas =="
LLBC=$(find "$DEST/extracted" -name '*.llbc' -print -quit)
if [ -n "$LLBC" ]; then
  aeneas -backend lean "$LLBC" -dest "$DEST/Extracted" 2>&1 | tail -20
  echo "aeneas_exit=${PIPESTATUS[0]}"
else
  echo "aeneas_exit=unsupported: no .llbc file"
fi

echo "== cbmc C ABI =="
cd "$ROOT"
cbmc "$VERIF/cbmc/verify_c_abi.c" "$SHEAF/csrc/src/slab_dma.c" \
  -I"$SHEAF/csrc/include" --bounds-check --pointer-check \
  --signed-overflow-check --unsigned-overflow-check \
  --unwind 16 --unwinding-assertions 2>&1 | tail -20
echo "cbmc_exit=${PIPESTATUS[0]}"

echo "== clang C++ IR =="
clang++-17 -O1 -fno-strict-aliasing -g0 -S -emit-llvm -std=c++20 -I"$SHEAF/csrc/include" \
  "$SHEAF/csrc/src/simd_pullback.cpp" -o "$DEST/extracted/simd_pullback.ll" 2>&1 | tail -10
echo "clang_exit=${PIPESTATUS[0]}"

echo "== alive2 =="
if command -v alive-tv >/dev/null 2>&1; then
  alive-tv "$DEST/extracted/simd_pullback.ll" "$DEST/extracted/simd_pullback.ll" 2>&1 | tail -10
  echo "alive_exit=${PIPESTATUS[0]}"
else
  echo "alive_exit=unsupported: alive-tv absent"
fi
