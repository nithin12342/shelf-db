#!/bin/sh
# redis_pair_2026-11-28_20-10-29.sh
# Timestamp: 2026-11-28_20-10-29 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 9a31e61ae62f4b54a14acbe7b264be7c3eda91f5
set -eu
OUT=/work/results/benchmark_cycle_2026-11-28_20-10-29/01_REDIS_KV
mkdir -p "$OUT"
for i in 1 2 3; do
  start=$(date +%s)
  redis-benchmark -h 127.0.0.1 -p 6379 -n 10000 -c 1 -t set,get > "$OUT/run${i}.txt"
  end=$(date +%s)
  echo "$i,$(( (end - start) * 1000 ))" >> "$OUT/timing_batch_ms.csv"
done
