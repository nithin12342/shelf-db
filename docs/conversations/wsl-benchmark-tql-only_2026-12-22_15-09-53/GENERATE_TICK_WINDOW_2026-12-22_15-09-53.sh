#!/usr/bin/env bash
set -e
ROOT=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db
CSV="$ROOT/results/full_kdb_pair_2026-12-20_16-43-39/tick.csv"
OUT="$ROOT/sheaf-db/results/wsl_benchmark_tql_2026-12-22_15-09-53/tick_window_awk.tql"
mkdir -p "$(dirname "$OUT")"
{
  printf 'DEFINE CELL TYPE Symbol (dim: 0, discrete: { sym_id: u64 }, continuous: Float32[2]);\n'
  printf 'DEFINE HYPERCELL TYPE Tick (dim: 2, discrete: { time: u64, bucket: u64, price: f64, size: u64 }, continuous: Float32[2]);\n'
  printf 'DEFINE MORPHISM SymToTick: Symbol -> Tick USING PROJECTION { sym_id -> bucket } AND MATRIX [[1.0, 0.0], [0.0, 1.0]];\n'
  printf 'INSERT CELL Symbol(1) DISCRETE { sym_id: 1 } CONTINUOUS [1.0, 0.0];\n'
  awk -F, 'NF>=3 && $1!="" { gsub(/\r/,"",$3); t=$1+0; b=int(t/60); printf "INSERT HYPERCELL Tick(%d) OVER BOUNDARY [Symbol(1)] DISCRETE { time: %d, bucket: %d, price: %s, size: %d } CONTINUOUS [1.0, 0.0];\n", 1000+NR, t, b, $2, $3 }' "$CSV"
  printf 'MATCH HYPERCELL t: Tick OVER (s: Symbol) GROUP BY t.bucket SOLVE HARMONIC (REGULARIZATION: 0.01, MAX_ITERATIONS: 8, ENERGY_THRESHOLD: 0.005) EMIT SECTION { t.bucket, AVG(t.price), SUM(t.size) };\n'
} > "$OUT"
wc -c "$OUT"
wc -l "$OUT"
