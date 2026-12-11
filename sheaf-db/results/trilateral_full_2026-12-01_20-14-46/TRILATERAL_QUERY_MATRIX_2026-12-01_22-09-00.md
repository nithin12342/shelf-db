# Trilateral Query Matrix

Timestamp: 2026-12-01 22:09:00 +05:30
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit at writing: eee8d1c87ed08dde8226ebf0ed33e0b42fb65e59
Data set: 100,000 rows in every engine. See `KDDL_TQL_DEFINITION_2026-12-01_22-09-00.md`.

This document gives the measured time of each query on each engine. All times are milliseconds.

Scope note written 2026-12-05: the repository removed the Structured Query Language (SQL) compatibility path after this measurement. Read the compatibility column as historical. The current engine is the Topological Query Language (TQL) hypercell path only.

## 1. Query time per engine

Table 1 answers this question: how long did each engine take on each query? Each row is one query. Each engine column gives a query time. The Compatibility ShelfDB, kdb+, TimescaleDB, QuestDB, and MongoDB columns are the median of five timed passes after one warm-up pass. The Rust ShelfDB columns are one pass each, because that path builds and parses its own program per query. The `Rows` column is the output row count. The `Check` column states the value check result.

The Rust ShelfDB column named `execute` holds the query phase only. The column named `full path` holds the parse of the TQL program, the load of the 100,001 cells, and the query phase. Section 3 gives the split. The other engine columns hold query execution only.

| Query | Rust ShelfDB execute (ms) | Rust ShelfDB full path (ms) | Compatibility ShelfDB (ms) | kdb+ (ms) | TimescaleDB (ms) | QuestDB (ms) | MongoDB (ms) | Rows | Check |
|---|---|---|---|---|---|---|---|---|---|
| window | 671.727 | 1490.453 | 580.497 | 1.603 | 40.644 | 14.450 | 196 | 1667 | pass |
| slice | 437.688 | 1268.354 | 26.105 | 0.308 | 11.077 | 3.043 | 86 | 1 | pass |
| point | 298.606 | 1087.386 | 0.878 | 0.008 | 9.766 | 1.640 | 72 | 1 | pass |
| scan | 244.485 | 1071.537 | 209.501 | 0.023 | 10.144 | 1.808 | 146 | 1 | pass |
| single-groupby-1-1-1 | 364.746 | 1214.590 | 22.347 | 0.417 | 11.973 | 4.183 | 90 | 60 | pass |
| lastpoint | 539.648 | 1339.324 | 479.509 | 0.059 | 14.039 | 3.153 | 87 | 1 | pass |

Reading of Table 1:

1. kdb+ is the fastest engine on all six queries.
2. The Rust ShelfDB full path is the slowest column on all six queries.
3. The compatibility ShelfDB path is faster than the Rust ShelfDB execute phase on all six queries.
4. QuestDB and TimescaleDB sit between kdb+ and both ShelfDB paths on every query.
5. MongoDB is faster than the compatibility path on `window` and `lastpoint`. MongoDB is slower than the compatibility path on `slice`, `point`, and `single-groupby-1-1-1`.

## 2. The ShelfDB native and fallback paths

Table 2 answers this question: does the Rust fallback change the ShelfDB time? Each row is one query. Each cell is a median in milliseconds. `native` is the C++23 kernel and the Zig storage. `fallback` is the pure Rust adapter.

| Query | Rust native (ms) | Rust fallback (ms) | Compatibility native (ms) | Compatibility fallback (ms) |
|---|---|---|---|---|
| window | 671.727 | 534.844 | 580.497 | 504.320 |
| slice | 437.688 | 399.912 | 26.105 | 32.629 |
| point | 298.606 | 239.776 | 0.878 | 1.039 |
| scan | 244.485 | 319.722 | 209.501 | 244.078 |
| single-groupby-1-1-1 | 364.746 | 433.289 | 22.347 | 27.732 |
| lastpoint | 539.648 | 549.653 | 479.509 | 502.344 |

The two paths do not separate in a stable way. The Rust fallback is faster on three queries and slower on three. The difference is smaller than the run-to-run spread of the large queries. The compatibility fallback is faster on `window` and slower on the other five queries.

## 3. The Rust ShelfDB phase split

Table 3 answers this question: where does the Rust ShelfDB full path spend its time? Each row is one query. Each cell is a time in milliseconds. `Parse` reads the TQL program text, `Load` builds the 100,001 cells, `Execute` runs the query, and `Total` is the sum.

| Query | Parse (ms) | Load (ms) | Execute (ms) | Total (ms) |
|---|---|---|---|---|
| window | 638.946 | 179.780 | 671.727 | 1490.453 |
| slice | 642.973 | 187.693 | 437.688 | 1268.354 |
| point | 606.239 | 182.541 | 298.606 | 1087.386 |
| scan | 630.039 | 197.013 | 244.485 | 1071.537 |
| single-groupby-1-1-1 | 674.031 | 175.813 | 364.746 | 1214.590 |
| lastpoint | 611.197 | 188.479 | 539.648 | 1339.324 |

The parse cost comes from the program size. The TQL program holds all 100,000 rows as INSERT statements. It is about 14.1 MB of text. Section 3 of the definition gives the program shape.

## 4. Row counts and value checks

Table 4 answers this question: did every engine return the same result? Each row is one query. `Rows` is the output row count. `Checksum` is the ShelfDB checksum from the rule in the definition. The last four columns state the value check result for kdb+, TimescaleDB, QuestDB, and MongoDB.

| Query | Rows | Checksum | kdb+ | TimescaleDB | QuestDB | MongoDB |
|---|---|---|---|---|---|---|
| window | 1667 | 5b1d7a4c53dd7bd6 | pass | pass | pass | pass |
| slice | 1 | 34e2f552eed47cc9 | pass | pass | pass | pass |
| point | 1 | 94f67c9532309138 | pass | pass | pass | pass |
| scan | 1 | ce58885e9204b290 | pass | pass | pass | pass |
| single-groupby-1-1-1 | 60 | 8de080c543b49519 | pass | pass | pass | pass |
| lastpoint | 1 | 9365b7cadac1e14f | pass | pass | pass | pass |

The check reads every value of every row, not only the count. `sheaf-verify` recomputed the six results from `data/quotes.csv` and compared them with each engine file. The run gave 48 checks and 0 failures.

## 5. Run windows and limits

Table 5 answers this question: when did each engine run, and what limits did it have? Each row is one engine run. The time is local time with the UTC offset.

| Engine | Start | Stop | Wall (s) | Limit |
|---|---|---|---|---|
| kdb+ | 2026-12-01 22:05:37 +05:30 | 2026-12-01 22:05:37 +05:30 | 0.5 | in-process, one worker |
| QuestDB | 2026-12-01 21:45:28 +05:30 | 2026-12-01 21:45:47 +05:30 | 19 | 1 CPU, 2 GB, 128 pids |
| MongoDB | 2026-12-01 21:49:16 +05:30 | 2026-12-01 21:49:46 +05:30 | 30 | 1 CPU, 2 GB, 128 pids |
| TimescaleDB | 2026-12-01 21:50:14 +05:30 | 2026-12-01 21:50:49 +05:30 | 35 | 1 CPU, 2 GB, 128 pids |
| Rust ShelfDB native | 2026-12-01 21:56:06 +05:30 | 2026-12-01 21:56:18 +05:30 | 11.7 | in-process, no container |
| Compatibility ShelfDB native | 2026-12-01 21:56:18 +05:30 | 2026-12-01 21:56:27 +05:30 | 9.0 | in-process, no container |
| Rust ShelfDB fallback | 2026-12-01 21:59:17 +05:30 | 2026-12-01 21:59:28 +05:30 | 11.2 | in-process, no container |
| Compatibility ShelfDB fallback | 2026-12-01 21:59:28 +05:30 | 2026-12-01 21:59:37 +05:30 | 9.0 | in-process, no container |

Only one container ran at a time. The wall time covers the process or container start, the data load, the warm-up pass, and the timed passes.

## 6. Notes on the comparison

1. The ShelfDB times are in-process. They exclude process start and client transfer. The kdb+ time is also in-process.
2. The TimescaleDB, QuestDB, and MongoDB times are server-reported execution times. They exclude the client round trip and result transfer.
3. The MongoDB timer has one-millisecond resolution. The values 196, 86, 72, 146, 90, and 87 are medians of five integer samples.
4. The containers had one CPU and 2 GB of memory. The in-process engines ran on the host with no container limit. ShelfDB and kdb+ did not use parallel query execution. These crates hold no `rayon` dependency, and the only thread spawn is the parser in `sql.rs`. This asymmetry favors the in-process engines.
5. The data set is synthetic and holds one series. The queries do not test multi-series routing or disk-resident data.
6. The compatibility and external columns come from five passes. The Rust columns come from one pass. This is a measurement and not a statistical study. The spread is largest on the small queries, where the timer floor and the engine state have more effect.
