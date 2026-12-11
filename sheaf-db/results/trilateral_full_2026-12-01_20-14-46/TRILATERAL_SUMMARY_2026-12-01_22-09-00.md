# Trilateral Benchmark Summary

Timestamp: 2026-12-01 22:09:00 +05:30
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Top commit at writing: eee8d1c87ed08dde8226ebf0ed33e0b42fb65e59
Data set: 100,000 rows in every engine.

Scope note written 2026-12-05: the repository removed the Structured Query Language (SQL) compatibility path, the relational executor, and the PostgreSQL wire server after this measurement. This document is the measurement record. The current engine is the Topological Query Language (TQL) hypercell path only. Read the compatibility columns as historical.

kdb+ is the fastest engine on all six queries. The Rust ShelfDB full path is the slowest on all six. On the `window` query, kdb+ took 1.603 ms and the Rust ShelfDB full path took 1490.453 ms.

All six queries ran on all six engines. The value check passed 48 times with 0 failures.

## 1. What this run fixed

The earlier run stopped on the aggregate queries. The hypercell path had no `GROUP BY`, so it returned an unsupported-query error on `window`, `slice`, `scan`, `single-groupby-1-1-1`, and `lastpoint`.

The fix has four parts:

1. The TQL parser now reads `GROUP BY` and the aggregate functions `AVG`, `SUM`, `MIN`, `MAX`, `COUNT`, and `LAST`.
2. The validator checks each group key path and each aggregate field against the bound variables.
3. The executor now folds typed accumulators in scan order. `SUM` keeps an integer result while every input is an integer.
4. The executor has a bulk limit mode for trusted in-process work. The public path keeps the 512-cell limit and the 65,536-byte source limit.

The aggregate test file has six tests and all six pass. The workspace clippy run with `-D warnings` is clean for the changed crates.

Evidence:

1. `cargo test -p sheaf-app --test tick_aggregate` gave `6 passed, 0 failed`.
2. `cargo test -p sheaf-verify` gave `2 passed, 0 failed`.
3. `cargo clippy -p sheaf-verify -p sheaf-kdb -p sheaf-app -p sheaf-query --all-targets -- -D warnings` gave exit code 0.

## 2. The measured result

Table 1 answers this question: which engine was fastest on each query? Each row is one query. Each cell is a time in milliseconds. The Rust ShelfDB column is the full path. Table 1 of the matrix document gives every engine column.

| Query | Rust ShelfDB (ms) | Compatibility ShelfDB (ms) | kdb+ (ms) | Fastest | Slowest |
|---|---|---|---|---|---|
| window | 1490.453 | 580.497 | 1.603 | kdb+ | Rust ShelfDB |
| slice | 1268.354 | 26.105 | 0.308 | kdb+ | Rust ShelfDB |
| point | 1087.386 | 0.878 | 0.008 | kdb+ | Rust ShelfDB |
| scan | 1071.537 | 209.501 | 0.023 | kdb+ | Rust ShelfDB |
| single-groupby-1-1-1 | 1214.590 | 22.347 | 0.417 | kdb+ | Rust ShelfDB |
| lastpoint | 1339.324 | 479.509 | 0.059 | kdb+ | Rust ShelfDB |

Two facts set the scale:

1. kdb+ finished each query between 0.008 ms and 1.603 ms.
2. The Rust ShelfDB full path finished each query between 1071 ms and 1490 ms.

The ratios are largest on the single-row queries because the kdb+ time is only a few microseconds. The `window` ratio is 930 and the `single-groupby-1-1-1` ratio is 2916. The `point` ratio is 132608 against a 0.008 ms baseline. A ratio against a microsecond baseline says more about the baseline than about the engine.

## 3. Where the Rust ShelfDB time goes

The Rust ShelfDB program carries all 100,000 rows inside the TQL text. The text is about 14.1 MB. Each query reparses the full text and loads the cells before it runs the query.

Table 2 answers this question: which phase costs the most? Each row is one query. Each cell is a time in milliseconds.

| Query | Parse (ms) | Load (ms) | Execute (ms) | Total (ms) |
|---|---|---|---|---|
| window | 638.946 | 179.780 | 671.727 | 1490.453 |
| slice | 642.973 | 187.693 | 437.688 | 1268.354 |
| point | 606.239 | 182.541 | 298.606 | 1087.386 |
| scan | 630.039 | 197.013 | 244.485 | 1071.537 |
| single-groupby-1-1-1 | 674.031 | 175.813 | 364.746 | 1214.590 |
| lastpoint | 611.197 | 188.479 | 539.648 | 1339.324 |

The parse and the load together are about 0.79 s to 0.85 s per query. That is more than half of the total on all six queries. The query phase alone is 0.24 s to 0.67 s.

The compatibility path does not carry the rows in the query text. It reads the stored table. Its median is 0.878 ms to 580.497 ms.

This is the main finding: the TQL text transport costs more than the query math.

## 4. The cross-engine check

`sheaf-verify` recomputed the six results from `data/quotes.csv` with an independent fold. It then compared:

1. The checksum and the row count in each of the four ShelfDB result files.
2. Every value of every row in each of the four external result sets.

The result was 48 checks and 0 failures. All six ShelfDB paths and all four external engines agree on every value.

One data detail is worth a note. The `size` column is `100 + (i mod 50)`, not `100 + i`. The `point` query returns 135 and the `lastpoint` query returns 149. The verifier derives these values from the CSV, so the check does not depend on a written constant.

## 5. Notes and limits

1. The ShelfDB times are in-process. They exclude process start and client transfer. The kdb+ time is also in-process.
2. The TimescaleDB, QuestDB, and MongoDB times are server-reported execution times. They exclude the client round trip and the result transfer.
3. The containers had one CPU and 2 GB of memory. The in-process engines ran on the host with no container limit. ShelfDB and kdb+ did not use parallel query execution. This asymmetry favors the in-process engines.
4. The MongoDB timer has one-millisecond resolution. Its medians are integers.
5. QuestDB showed large spikes on three queries. The maximum was 94.000 ms on `window` against a median of 14.450 ms. The median of five passes is the reported number.
6. One run of five passes is a measurement and not a statistical study.
7. The data set is synthetic and holds one series. The queries do not test multi-series routing or disk-resident data.
8. The kdb+ engine is KDB-X 5.0 from the pykx 4.2.0 package. It is not a licensed standalone q binary. It ran with one worker thread.
9. MongoDB, TimescaleDB, and QuestDB had no index on `i`. Every row scan examined 100,000 rows or documents.

## 6. Next steps

1. Remove the row text from the TQL program and load the cells from the stored table. The measured parse and load cost is about 0.8 s per query, so this step has the largest expected gain.
2. Add a page-level aggregate scan to the compatibility path. The `scan` query reads 100,000 rows in 209.501 ms.
3. Repeat the run with 1,000,000 rows and record how each phase scales.
4. Repeat the in-process runs under a one-CPU cap to remove the limit asymmetry.

## 7. Evidence files

1. `KDDL_TQL_DEFINITION_2026-12-01_22-09-00.md` gives the data set and the six query texts.
2. `TRILATERAL_QUERY_MATRIX_2026-12-01_22-09-00.md` gives every engine column.
3. `TRILATERAL_RESULT_2026-12-01_22-09-00.json` gives the machine-readable result.
4. `verification.json` gives the 48 checks.
5. `data/quotes.csv` gives the exact input.
6. `rust/`, `compat/`, and `external/` give the raw result files.
7. `shelfdb_run.log` gives the run windows for the in-process engines.
