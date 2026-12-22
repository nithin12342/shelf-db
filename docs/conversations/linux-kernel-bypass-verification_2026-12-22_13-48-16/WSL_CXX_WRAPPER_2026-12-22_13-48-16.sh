#!/usr/bin/env bash
args=()
for arg in "$@"; do
  if [ "$arg" = "-std=c++23" ]; then
    args+=("-std=c++2b")
  else
    args+=("$arg")
  fi
done
exec clang++ "${args[@]}"
