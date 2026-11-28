#!/bin/bash
# mariadb_pair_2026-11-28_19-52-05.sh
# Timestamp: 2026-11-28_19-52-05 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 9b9ff85495043772a1d6958fb8496aea5bb4e258
set -eu
HOST=127.0.0.1
OUT=/work/results/benchmark_cycle_2026-11-28_19-52-05/01_MARIADB_TPCH
mkdir -p "$OUT"
mariadb -h "$HOST" -u shelf -pshelfbench shelf < /work/results/benchmark_cycle_2026-11-28_19-52-05/schema_mariadb.sql > "$OUT/load.txt"
mariadb -h "$HOST" -u shelf -pshelfbench shelf < /work/data/synthetic_sf001/load_customer.sql >> "$OUT/load.txt"
mariadb -h "$HOST" -u shelf -pshelfbench shelf < /work/data/synthetic_sf001/load_orders.sql >> "$OUT/load.txt"
mariadb -h "$HOST" -u shelf -pshelfbench shelf < /work/data/synthetic_sf001/load_lineitem.sql >> "$OUT/load.txt"
mariadb -h "$HOST" -u shelf -pshelfbench shelf -N -B -e "SELECT COUNT(*) FROM customer;" > "$OUT/customer_count.txt"
mariadb -h "$HOST" -u shelf -pshelfbench shelf -N -B -e "SELECT COUNT(*) FROM orders;" > "$OUT/orders_count.txt"
mariadb -h "$HOST" -u shelf -pshelfbench shelf -N -B -e "SELECT COUNT(*) FROM lineitem;" > "$OUT/lineitem_count.txt"
run_query() {
  id="$1"
  sql="$2"
  batch=20
  i=1
  while [ "$i" -le 10 ]; do
    start=$(date +%s)
    j=1
    while [ "$j" -le "$batch" ]; do
      mariadb -h "$HOST" -u shelf -pshelfbench -N -B shelf -e "$sql" > "$OUT/${id}_last.txt"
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
