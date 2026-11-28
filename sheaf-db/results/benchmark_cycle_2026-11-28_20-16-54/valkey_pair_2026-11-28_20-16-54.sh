#!/bin/sh
# valkey_pair_2026-11-28_20-16-54.sh
# Timestamp: 2026-11-28_20-16-54 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 7396feef02efb83ac16cb8305d872631501d8870
set -eu
OUT=/work/results/benchmark_cycle_2026-11-28_20-16-54/01_VALKEY_KV
mkdir -p "$OUT"
for i in 1 2 3; do
  start=$(date +%s)
  valkey-benchmark -h 127.0.0.1 -p 6379 -n 10000 -c 1 -t set,get > "$OUT/run${i}.txt"
  end=$(date +%s)
  echo "$i,$(( (end - start) * 1000 ))" >> "$OUT/timing_batch_ms.csv"
done
