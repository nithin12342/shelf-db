# PostgreSQL pair runner
# Timestamp: 2026-11-28_19-41-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 25ef11e12c12bf32e1bc65e7c97ed22db8a24fc9
set -eu
DBHOST=127.0.0.1
export PGPASSWORD=shelfbench
OUT=/work/results/benchmark_cycle_2026-11-28_19-41-00/01_POSTGRES_TPCH
mkdir -p "$OUT"
psql -h "$DBHOST" -U shelf -d shelf -v ON_ERROR_STOP=1 -f /work/results/benchmark_cycle_2026-11-28_19-41-00/schema_postgres.sql > "$OUT/load.txt"
psql -h "$DBHOST" -U shelf -d shelf -f /work/data/synthetic_sf001/load_customer.sql >> "$OUT/load.txt"
psql -h "$DBHOST" -U shelf -d shelf -f /work/data/synthetic_sf001/load_orders.sql >> "$OUT/load.txt"
psql -h "$DBHOST" -U shelf -d shelf -f /work/data/synthetic_sf001/load_lineitem.sql >> "$OUT/load.txt"
psql -h "$DBHOST" -U shelf -d shelf -c "SELECT COUNT(*) FROM customer;" > "$OUT/customer_count.txt"
psql -h "$DBHOST" -U shelf -d shelf -c "SELECT COUNT(*) FROM orders;" > "$OUT/orders_count.txt"
psql -h "$DBHOST" -U shelf -d shelf -c "SELECT COUNT(*) FROM lineitem;" > "$OUT/lineitem_count.txt"
run_query() {
  id="$1"
  sql="$2"
  batch=20
  i=1
  while [ "$i" -le 10 ]; do
    start=$(date +%s)
    j=1
    while [ "$j" -le "$batch" ]; do
      psql -q -t -A -h "$DBHOST" -U shelf -d shelf -c "$sql" > "$OUT/${id}_last.txt"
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
