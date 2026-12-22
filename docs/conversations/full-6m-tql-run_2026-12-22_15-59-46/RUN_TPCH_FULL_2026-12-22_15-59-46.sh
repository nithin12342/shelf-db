#!/usr/bin/env bash
set -u
source "$HOME/.cargo/env"
ROOT=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db
WS="$ROOT/sheaf-db"
CONV="$ROOT/docs/conversations/full-6m-tql-run_2026-12-22_15-59-46"
export PATH="/opt/zig-0.17.1:/tmp/wslbin:$PATH"
export SHEAF_KERNEL_CXX="$ROOT/docs/conversations/linux-kernel-bypass-verification_2026-12-22_13-48-16/WSL_CXX_WRAPPER_2026-12-22_13-48-16.sh"
export SHEAF_WAL_CC=gcc
export RUSTFLAGS="-l stdc++"
export ZIG_LOCAL_CACHE_DIR=/tmp/zig-local-cache
export ZIG_GLOBAL_CACHE_DIR=/tmp/zig-global-cache
{
  echo START
  cd "$WS" || exit 9
  cargo build --release --bin shelfdb_all
  echo "BUILD_EXIT=$?"
  echo NATIVE
  ./target/release/shelfdb_all native
  echo FULL_TPCH
  ./target/release/shelfdb_all tpch-full --lineitem "$ROOT/bench_deps/tpch_sf1_full/lineitem.tbl"
  echo "RUN_EXIT=$?"
  echo DONE
} > "$CONV/FULL_TPCH_RESULT_2026-12-22_15-59-46.txt" 2>&1
