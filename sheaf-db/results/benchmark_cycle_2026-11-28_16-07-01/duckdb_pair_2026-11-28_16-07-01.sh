#!/bin/sh
# duckdb_pair_2026-11-28_16-07-01.sh
# Timestamp: 2026-11-28_16-07-01 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 4c835539213c024d489cf59934957d777c0235a5
set -eu
DB=/work/data/duckdb_pair.db
OUT=/work/results/benchmark_cycle_2026-11-28_16-07-01/01_DUCKDB_TPCH
mkdir -p "$OUT"
rm -f "$DB"
duckdb "$DB" < /work/data/synthetic_sf001/schema.sql >/dev/null
duckdb "$DB" < /work/data/synthetic_sf001/load_customer.sql >/dev/null
duckdb "$DB" < /work/data/synthetic_sf001/load_orders.sql >/dev/null
duckdb "$DB" < /work/data/synthetic_sf001/load_lineitem.sql >/dev/null
duckdb -csv "$DB" "SELECT COUNT(*) FROM customer;" > "$OUT/customer_count.txt"
duckdb -csv "$DB" "SELECT COUNT(*) FROM orders;" > "$OUT/orders_count.txt"
duckdb -csv "$DB" "SELECT COUNT(*) FROM lineitem;" > "$OUT/lineitem_count.txt"
run_query() {
  id="$1"
  sql="$2"
  batch=100
  i=1
  while [ "$i" -le 10 ]; do
    start=$(date +%s)
    j=1
    while [ "$j" -le "$batch" ]; do
      duckdb -csv "$DB" "$sql" > "$OUT/${id}_last.txt"
      j=$((j + 1))
    done
    end=$(date +%s)
    echo "$id,$i,$(( (end - start) * 1000 )),$batch" >> "$OUT/timing_batch.csv"
    i=$((i + 1))
  done
}
run_query Q01 "SELECT c_name FROM customer WHERE c_id = 42"
run_query Q05 "SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5"
run_query Q06 "SELECT SUM(l_price) FROM lineitem"
run_query Q09 "SELECT l_return, SUM(l_price) FROM lineitem GROUP BY l_return"
run_query Q14 "SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20"
run_query Q10 "SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000"
