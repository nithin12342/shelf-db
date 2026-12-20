# Redis versus ShelfDB key-value pair evidence

Timestamp: 2026-12-20_14-56-00, local time 14:56:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `99a0921cde4062e5570779ff2fa60145ef50cc42`.
Observed start: 2026-12-20T14:54:32+05:30.
Observed end: 2026-12-20T14:54:42+05:30.

## 1. Result

The structural block on Redis is removed. ShelfDB can now represent a key-value
pair as a hypercell. Both set and get workloads measured on both engines. No
fallback occurred. Redis was faster in both workloads. The work used a complete
generated key set of 100 keys, not a subset of a larger set. The full YCSB
workload remains gated on a Java toolchain, as stated in section 6.

## 2. The original problem

The TQL corpus at
`docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md`
marked Set C out of structure for ShelfDB. It gave C-GET and C-SET text that
the query layer rejects. Two causes were found.

1. The corpus used `String` with an initial capital letter. The parser accepts
   lowercase `string` only. A probe with `String` returned
   `unsupported discrete type String`.
2. The corpus used `INSERT HYPERCELL ... WITH k.key = ...`. The parser rejects
   a lone equals sign. It accepts a `DISCRETE { ... }` field list.

A third cause blocked the run, but not the data model. The ShelfDB program file
limit is 65,536 bytes. A program with 500 inserts and 500 match statements
exceeded it. The driver now runs one match statement per program.

## 3. The correction

ShelfDB now uses two cell types.

- A `KeySpace` 0-cell holds `keyspace_id` as a `u64`.
- A `KeyValue` hypercell holds `bucket` as `u64`, and `key` and `value` as
  lowercase `string`.
- A `SpaceToKeyValue` morphism maps `keyspace_id` to `bucket`.

`C-GET` becomes a match on `k.key == "user:<index>"`. `C-SET` becomes an insert
of a `KeyValue` hypercell. Both forms were tested against the production
`sheaf-app` before the pair ran.

## 4. Hardware and resources

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 gigabytes of
random access memory. One Redis container ran at a time. The container held one
CPU and 2048 megabytes of memory. The runtime was youki 0.8.0 through Podman
inside a systemd scope. Redis 7 Alpine was used from the local image cache.
Redis ran 10,000 operations per workload. ShelfDB ran 100 operations per
workload. Each ShelfDB operation rebuilt the program with 100 inserts and one
match statement.

## 5. Measured times

Table 1 answers this question: what each engine measured per operation. Rows
are workloads. Columns are the workload, the Redis throughput, the Redis time
per operation, the ShelfDB time per operation, the ShelfDB output rows, and the
gate.

| Workload | Redis throughput (operations per second) | Redis time (microseconds per operation) | ShelfDB time (microseconds per operation) | ShelfDB rows (count) | Gate |
|---|---:|---:|---:|---:|---|
| set | 26,636.7 | 37.5 | 4,928.0 | 100 | Measured |
| get | 22,908.4 | 43.7 | 3,793.7 | 100 | Measured |

## 6. Toolchain gate

Java and Maven are absent on the host. The YCSB 0.17.0 archive is present but
cannot build without them. The full YCSB workload is therefore not measured.
This pair uses a complete generated key set of 100 keys. It is not a YCSB row
subset. Do not report it as a full YCSB result. Install a Java toolchain and
build the local YCSB archive before the final full-data Redis pair.

## 7. Gates

1. One container ran at a time. PASS.
2. Container limits were one CPU and 2048 megabytes. PASS.
3. Both workloads measured on both engines. PASS.
4. The ShelfDB structure uses valid cell types. PASS.
5. The runtime was the Rust youki runtime. PASS.
6. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
7. The container was removed after the pair. PASS.
8. The full YCSB data set was not run. OPEN, gated on Java and Maven.

## 8. Evidence files

- `sheaf-db/results/matrix_redis_final_2026-12-20_14-56-00/REDIS_SHELFB_PAIR_2026-12-20_14-54-42.json`
- `sheaf-db/results/matrix_redis_2026-12-20_14-42-00/` first parser attempt
- `sheaf-db/results/matrix_redis_fixed_2026-12-20_14-52-00/` file size attempt
- `sheaf-db/results/matrix_redis_ready_2026-12-20_14-55-00/` aggregate syntax attempt

## 9. Warnings and cautions

- **CAUTION:** The Redis side reports per-operation latency from
  `redis-benchmark`. The ShelfDB side reports the time of one TQL program that
  rebuilds 100 inserts and one match. The scopes differ. Do not report the
  ratio as a like-for-like speed result.
- **NOTE:** `SECTION_ENERGY` has no Redis equivalent. This pair compares row
  count and operation time only.
- **NOTE:** The corpus still holds the rejected C-GET and C-SET text. Update it
  in a separate change so that one source holds one text.
