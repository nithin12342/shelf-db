# Full Redis versus ShelfDB key-value pair evidence

Timestamp: 2026-12-20_17-03-32, local time 17:03:32 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `39e816deba2849d2e99ccc0a470c22a3882ce472`.
Observed start: 2026-12-20T16:57:13+05:30.
Observed end: 2026-12-20T17:03:32+05:30.

## 1. Result

Both workloads measured on both engines. Redis used 5,000,000 operations per
case. ShelfDB used one set program and 100 get programs. Do not compare the
totals directly. Redis was faster per operation in both workloads.

## 2. Resources and structure

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 GB of memory. One
container ran at a time using youki, 2 CPUs, and 4 GB. ShelfDB used the
lowercase string `KeySpace` and `KeyValue` TQL structure with one MATCH per
program. Both engine paths were native. No fallback occurred.

## 3. Measured times

Table 1 answers this question: what each engine measured per operation. Rows
are workloads. Columns are the ShelfDB operations, the ShelfDB time, the Redis
operations, the Redis throughput, the Redis time, and the status. Time unit is
microseconds per operation.

| Workload | ShelfDB operations (count) | ShelfDB time (microseconds/op) | Redis operations (count) | Redis throughput (requests/second) | Redis time (microseconds/op) | Status |
|---|---:|---:|---:|---:|---:|---|
| set | 1 | 6,894.00 | 5,000,000 | 25,846.61 | 38.69 | Measured |
| get | 100 | 5,184.56 | 5,000,000 | 27,998.97 | 35.72 | Measured |

## 4. Notes

1. Java and Maven are absent, so YCSB cannot build. `redis-benchmark` supplied
   the workload.
2. The first parser read only the initial zero rate because redis-benchmark 7.4
   writes progress with carriage returns. The parser now splits on carriage
   returns and line feeds. The first result file stays as the failed attempt.
3. The evidence JSON names the remote, branch, commit, times, hardware,
   resource limits, and native source.

## 5. Evidence file

`sheaf-db/results/full_redis_final_2026-12-20_16-57-12/FULL_REDIS_SHELFB_PAIR_2026-12-20_17-03-32.json`

## 6. Warnings and cautions

- **CAUTION:** The operation counts differ by design. Do not compare totals.
- **CAUTION:** ShelfDB time rebuilds a program with 100 inserts and one MATCH.
  Redis time is a network benchmark loop. The scopes differ.
- **NOTE:** This is not the full YCSB workload. The YCSB toolchain gate stays
  open.
