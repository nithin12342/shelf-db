---
name: gortex-e2e-realtime-bench-3-dirs
description: "Work in the e2e/realtime_bench +3 dirs area — 118 symbols across 24 files (92% cohesion)"
---

# e2e/realtime_bench +3 dirs

118 symbols | 24 files | 92% cohesion

## When to Use

Use this skill when working on files in:
- ``
- `external-call::dep:cassandra.cluster.Cluster`
- `external-call::dep:cassandra.query.BatchStatement`
- `external-call::dep:pymongo.MongoClient`
- `external-call::stdlib:duckdb`
- `external-call::stdlib:psycopg`
- `external-call::stdlib:pymysql`
- `external-call::stdlib:redis`
- `run_continuous_streaming_benchmark.py`
- `sheaf-db/results/benchmark_cycle_2026-11-29_09-59-00/kdb_timeseries_evidence_2026-11-29_09-59-00.py`
- `sheaf-db/results/benchmark_cycle_2026-11-29_09-59-00/shelfb_timeseries_evidence_2026-11-29_09-59-00.py`
- `sheaf-db/results/benchmark_cycle_2026-11-29_10-10-00/kdb_join_evidence_2026-11-29_10-10-00.py`
- `sheaf-db/tests/e2e/realtime_bench/duckdb_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/duckdb_real.py`
- `sheaf-db/tests/e2e/realtime_bench/imdb_complex_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/imdb_multi_engine_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/imdb_pg_load.py`
- `sheaf-db/tests/e2e/realtime_bench/imdb_scylla_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/imdb_setup_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/mongo_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/redis_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/scylla_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/sql_bench.py`
- `sheaf-db/tests/e2e/realtime_bench/sqlite_bench.py`

## Key Files

| File | Symbols |
|------|---------|
| `` | keys, join, values, append, rstrip, ... |
| `external-call::dep:cassandra.cluster.Cluster` | cassandra.cluster.Cluster |
| `external-call::dep:cassandra.query.BatchStatement` | cassandra.query.BatchStatement |
| `external-call::dep:pymongo.MongoClient` | pymongo.MongoClient |
| `external-call::stdlib:duckdb` | duckdb |
| `external-call::stdlib:psycopg` | psycopg |
| `external-call::stdlib:pymysql` | pymysql |
| `external-call::stdlib:redis` | redis |
| `run_continuous_streaming_benchmark.py` | duck_writer, sqlite_writer, duck_reader, sqlite_reader |
| `sheaf-db/results/benchmark_cycle_2026-11-29_09-59-00/kdb_timeseries_evidence_2026-11-29_09-59-00.py` | fmt, bucket_base, rows, v, obj, ... |
| `sheaf-db/results/benchmark_cycle_2026-11-29_09-59-00/shelfb_timeseries_evidence_2026-11-29_09-59-00.py` | rows, v, rows, sha, fmt, ... |
| `sheaf-db/results/benchmark_cycle_2026-11-29_10-10-00/kdb_join_evidence_2026-11-29_10-10-00.py` | rows, sha, rows, canon_sh, canon_q, ... |
| `sheaf-db/tests/e2e/realtime_bench/duckdb_bench.py` | p, main, pct, times |
| `sheaf-db/tests/e2e/realtime_bench/duckdb_real.py` | pct, p, main, times |
| `sheaf-db/tests/e2e/realtime_bench/imdb_complex_bench.py` | main, rows, h, norm, rows |
| `sheaf-db/tests/e2e/realtime_bench/imdb_multi_engine_bench.py` | rat, gate, titles, joined, rat, ... |
| `sheaf-db/tests/e2e/realtime_bench/imdb_pg_load.py` | main |
| `sheaf-db/tests/e2e/realtime_bench/imdb_scylla_bench.py` | read_rows, main |
| `sheaf-db/tests/e2e/realtime_bench/imdb_setup_bench.py` | run_duckdb |
| `sheaf-db/tests/e2e/realtime_bench/mongo_bench.py` | times, main, pct, p, seed, ... |
| `sheaf-db/tests/e2e/realtime_bench/redis_bench.py` | main, p, times, pct |
| `sheaf-db/tests/e2e/realtime_bench/scylla_bench.py` | main, times, pct, p, flood |
| `sheaf-db/tests/e2e/realtime_bench/sql_bench.py` | connect, times, main, pct, p, ... |
| `sheaf-db/tests/e2e/realtime_bench/sqlite_bench.py` | main, load_table, pct, con, table, ... |

## Connected Communities

- **e2e/realtime_bench +1 dirs · engines** (10 cross-edges)
- **e2e/realtime_bench +2 dirs** (8 cross-edges)
- **. +1 dirs · num** (2 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-239")
explore(operation:"context", task:"understand e2e/realtime_bench +3 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
