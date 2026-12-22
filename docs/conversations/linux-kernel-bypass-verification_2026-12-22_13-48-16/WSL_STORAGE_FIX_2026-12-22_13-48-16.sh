#!/usr/bin/env bash
source "$HOME/.cargo/env"
cd /mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/sheaf-db || exit 9
export PATH="/opt/zig-0.17.1:/tmp/wslbin:$PATH"
export SHEAF_KERNEL_CXX=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/wsl_cxx_wrapper.sh
export SHEAF_WAL_CC=gcc
export RUSTFLAGS="-l stdc++"
export ZIG_LOCAL_CACHE_DIR=/tmp/zig-local-cache
export ZIG_GLOBAL_CACHE_DIR=/tmp/zig-global-cache
{
  echo START
  cargo clean -p sheaf-native
  cargo build --release --bin shelfdb_all
  echo "BUILD_EXIT=$?"
  echo IO_URING
  ./target/release/shelfdb_all io_uring
  echo NATIVE
  ./target/release/shelfdb_all native
} > /mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db/wsl_verify.log 2>&1
