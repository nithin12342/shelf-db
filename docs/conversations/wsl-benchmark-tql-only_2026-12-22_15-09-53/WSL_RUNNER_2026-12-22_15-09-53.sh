#!/usr/bin/env bash
set -u
ROOT=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db
BIN="$ROOT/sheaf-db/target/release/shelfdb_all"
LOG="$ROOT/docs/conversations/wsl-benchmark-tql-only_2026-12-22_15-09-53/WSL_BENCHMARK_LOG_2026-12-22_15-09-53.txt"
: > "$LOG"
run_case() {
  local name="$1"
  local path="$2"
  {
    echo "CASE $name"
    echo "PATH $path"
    "$BIN" tql-file "$path"
    echo "EXIT $?"
  } >> "$LOG"
}
run_case "redis_kv_set_0" "$ROOT/sheaf-db/results/full_redis_final_2026-12-20_16-57-12/kv_set_0.tql"
run_case "redis_kv_get_0" "$ROOT/sheaf-db/results/full_redis_final_2026-12-20_16-57-12/kv_get_0.tql"
run_case "scylla_wide_point" "$ROOT/sheaf-db/results/scylla_widecolumn_full_2026-12-20_17-32-56/wide_point_173335833663300.tql"
run_case "scylla_wide_range" "$ROOT/sheaf-db/results/scylla_widecolumn_full_2026-12-20_17-32-56/wide_range_173335987533200.tql"
if [ -f "$ROOT/sheaf-db/results/wsl_benchmark_tql_2026-12-22_15-09-53/tick_window.tql" ]; then
  run_case "kdb_tick_window" "$ROOT/sheaf-db/results/wsl_benchmark_tql_2026-12-22_15-09-53/tick_window.tql"
else
  echo "CASE kdb_tick_window" >> "$LOG"
  echo "GENERATED_TQL_MISSING" >> "$LOG"
fi
