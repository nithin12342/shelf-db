#!/bin/sh
# sqlite_pair_2026-11-28_15-50-30.sh
# Timestamp: 2026-11-28_15-50-30 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: cb94292bf91cfbd51feb6442937fb17a99b696e1
# One container, one CPU, 2 GB memory. No other database runs during this pair.
set -eu
DB=/work/data/sqlite_pair.db
OUT=/work/results/benchmark_cycle_2026-11-28_15-50-30/01_SQLITE_TPCH
mkdir -p "$OUT"
rm -f "$DB"
sqlite3 "$DB" < /work/data/synthetic_sf001/schema.sql
sqlite3 "$DB" < /work/data/synthetic_sf001/load_customer.sql
sqlite3 "$DB" < /work/data/synthetic_sf001/load_orders.sql
sqlite3 "$DB" < /work/data/synthetic_sf001/load_lineitem.sql
sqlite3 "$DB" "SELECT COUNT(*) FROM customer;" > "$OUT/customer_count.txt"
sqlite3 "$DB" "SELECT COUNT(*) FROM orders;" > "$OUT/orders_count.txt"
sqlite3 "$DB" "SELECT COUNT(*) FROM lineitem;" > "$OUT/lineitem_count.txt"
