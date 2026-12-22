#!/usr/bin/env bash
set -euo pipefail
ROOT=/mnt/c/Users/thela/OneDrive/Desktop/folder/shelf-db
ZIP="$ROOT/datasets_parquet/unconverted_assets/tpch-kit-master.zip"
WORK=/tmp/tpch_kit_full
DEST="$ROOT/bench_deps/tpch_sf1_full/lineitem.tbl"
LOG="$ROOT/docs/conversations/full-6m-tql-run_2026-12-22_15-59-46/GENERATE_TPCH_LOG_2026-12-22_15-59-46.txt"
{
  echo START
  rm -rf "$WORK"
  mkdir -p "$WORK"
  unzip -q "$ZIP" -d "$WORK"
  cd "$WORK/tpch-kit-master/dbgen"
  make -f Makefile dbgen
  ./dbgen -s 1 -f
  LINES=$(wc -l < lineitem.tbl)
  BYTES=$(stat -c %s lineitem.tbl)
  echo "GENERATED_LINES=$LINES"
  echo "GENERATED_BYTES=$BYTES"
  if [ "$LINES" != "6001215" ]; then
    echo "ROW_COUNT_MISMATCH=$LINES"
    exit 9
  fi
  mkdir -p "$(dirname "$DEST")"
  cp lineitem.tbl "$DEST"
  echo "DEST=$DEST"
  echo "DEST_BYTES=$(stat -c %s "$DEST")"
  echo "DEST_SHA256=$(sha256sum "$DEST" | cut -d' ' -f1)"
  echo DONE
} > "$LOG" 2>&1
