#!/bin/sh
# neo4j_queries_2026-11-28_20-42-31.sh
# Timestamp: 2026-11-28_20-42-31 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: b407410c414c8bbdc010fcfab77adca2a179c405
set -eu
OUT=/var/lib/neo4j/import
run_query() {
  id="$1"
  cypher="$2"
  batch=20
  i=1
  while [ "$i" -le 10 ]; do
    start=$(date +%s)
    j=1
    while [ "$j" -le "$batch" ]; do
      cypher-shell -u neo4j -p shelfbench --format plain "$cypher" > "$OUT/${id}_last.txt"
      j=$((j + 1))
    done
    end=$(date +%s)
    echo "$id,$i,$(( (end - start) * 1000 )),$batch" >> "$OUT/timing_batch_ms.csv"
    i=$((i + 1))
  done
}
run_query Q01 "MATCH (c:Customer {c_id: 42}) RETURN c.c_name AS c_name;"
run_query Q05 "MATCH (l:LineItem) WHERE l.l_quantity < 5 RETURN count(l) AS n;"
run_query Q14 "MATCH (o:Order) RETURN o.o_id AS o_id, o.o_total AS o_total ORDER BY o.o_total DESC LIMIT 20;"
run_query Q10 "MATCH (o:Order)-[:PLACED_BY]->(c:Customer) WHERE o.o_total > 250000 RETURN o.o_id AS o_id, c.c_name AS c_name;"
