#!/bin/sh
# sqlite_queries_2026-11-28_15-50-30.sh
# Timestamp: 2026-11-28_15-50-30 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: cb94292bf91cfbd51feb6442937fb17a99b696e1
set -eu
DB=/work/data/sqlite_pair.db
OUT=/work/results/benchmark_cycle_2026-11-28_15-50-30/01_SQLITE_TPCH
mkdir -p "$OUT"
run_query() {
  id="$1"
  sql="$2"
  batch=200
  i=1
  while [ "$i" -le 10 ]; do
    start=$(date +%s)
    j=1
    while [ "$j" -le "$batch" ]; do
      sqlite3 "$DB" "$sql" > "$OUT/${id}_last.txt"
      j=$((j + 1))
    done
    end=$(date +%s)
    elapsed_ms=$(( (end - start) * 1000 ))
    echo "$id,$i,$elapsed_ms,$batch" >> "$OUT/timing_batch.csv"
    i=$((i + 1))
  done
}
run_query Q01 "SELECT c_name FROM customer WHERE c_id = 42"
run_query Q05 "SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5"
run_query Q06 "SELECT SUM(l_price) FROM lineitem"
run_query Q09 "SELECT l_return, SUM(l_price) FROM lineitem GROUP BY l_return"
run_query Q14 "SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20"
run_query Q10 "SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000"
