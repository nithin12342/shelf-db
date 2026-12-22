#!/usr/bin/env bash
source "$HOME/.cargo/env"
cd /mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/sheaf-db || exit 9
export PATH="/opt/zig-0.17.1:/tmp/wslbin:$PATH"
export SHEAF_KERNEL_CXX=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/docs/conversations/linux-kernel-bypass-verification_2026-12-22_13-48-16/WSL_CXX_WRAPPER_2026-12-22_13-48-16.sh
export SHEAF_WAL_CC=gcc
export RUSTFLAGS="-l stdc++"
export ZIG_LOCAL_CACHE_DIR=/tmp/zig-local-cache
export ZIG_GLOBAL_CACHE_DIR=/tmp/zig-global-cache
{
  echo START
  cargo build --release --bin shelfdb_all
  echo "BUILD_EXIT=$?"
  ./target/release/shelfdb_all native
  ./target/release/shelfdb_all --help
} > /mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/docs/conversations/wsl-benchmark-tql-only_2026-12-22_15-09-53/WSL_BUILD_LOG_2026-12-22_15-09-53.txt 2>&1
