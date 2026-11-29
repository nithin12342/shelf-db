#!/bin/sh
# mongo_queries_2026-11-29_09-33-38.sh
# Timestamp: 2026-11-29_09-33-38 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 72377a2bb234dfa52ac117adf6466b39f7de5d31
set -eu
OUT=/work/results/benchmark_cycle_2026-11-29_09-33-38/01_MONGODB_TPCH
run_query() {
  id="$1"
  js="$2"
  batch=10
  i=1
  while [ "$i" -le 10 ]; do
    start=$(date +%s)
    j=1
    while [ "$j" -le "$batch" ]; do
      mongosh --quiet shelf --eval "$js" > "$OUT/${id}_last.txt"
      j=$((j + 1))
    done
    end=$(date +%s)
    echo "$id,$i,$(( (end - start) * 1000 )),$batch" >> "$OUT/timing_batch_ms.csv"
    i=$((i + 1))
  done
}
run_query Q01 "db.customer.findOne({c_id:42},{c_name:1,_id:0})"
run_query Q05 "db.lineitem.countDocuments({l_quantity:{\$lt:5}})"
run_query Q14 "db.orders.find({},{o_id:1,o_total:1,_id:0}).sort({o_total:-1}).limit(20).toArray()"
run_query Q10 "db.orders.aggregate([{\$match:{o_total:{\$gt:250000}}},{\$lookup:{from:'customer',localField:'o_customer',foreignField:'c_id',as:'c'}},{\$project:{o_id:1,'c.c_name':1,_id:0}}]).toArray()"
