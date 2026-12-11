# Deterministic timing analysis from measured inputs

Timestamp: 2026-11-29_19-51-30, local time 19:51:30 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `5acec4c9fc4689785f833f3543eb7997d1b8796a`.
Source review: `docs/design/HARDWARE_ESTIMATE_REVIEW_2026-11-29_19-11-55.md`.

## 1. Result

I replaced the estimate table with a deterministic calculation. Every input is a measured value from this host. The corrected deterministic total is **1.334 hours**, not 33.1 hours. That total is a measured floor for the cases with recorded inputs. It is not a full run time for all 64 pair plans. Four BenchBase pair plans and several unsupported cases have no measured input here, so I do not claim a complete run time.

## 2. Deterministic rule

The calculation uses one rule for every workload family.

```text
T_family = pairs * (setup + bytes / measured_load_rate + passes * measured_query_time)

setup                = 15 seconds, measured container start
bytes / load_rate    = measured archive extraction or measured SQL load
passes               = 4, one warm-up and three measured passes
measured_query_time  = a value from a completed result file
```

I use seconds for every input. I convert to hours only after the sum.

## 3. Measured inputs

Each row is one measured input. Columns give the value, the unit, and the source of the measurement.

| Input | Value | Unit | Source |
|---|---|---|---|
| Archive extraction rate | 67.77 | MB/s | measured on `customer.tbl`, 24,346,144 bytes in 0.343 s |
| SQL load rate | 20.26 | MB/s | measured SQLite load, 24,346,144 bytes in 1.201 s |
| Container setup | 15 | s | TimescaleDB start 16 s, QuestDB start 15 s |
| Durable write | 0.6898 | ms/op | `fsync_probe.exe`, 1000 operations |
| Steady NVMe read | 1.21 | GB/s | two `nvme_probe.exe` runs |
| Steady NVMe write | 0.998 | GB/s | two `nvme_probe.exe` runs |
| Small relational, SQLite load and run | 72 | s | same-environment run |
| Small relational, PostgreSQL load and run | 59 | s | same-environment run |
| Small relational, MongoDB load and run | 139 | s | same-environment run |
| Fifty fraud cases | 26.72 | s | 50-case execution record |
| TSBS load, QuestDB | 7 | s | exhaustive one-hour run |
| TSBS load, TimescaleDB | 4 | s | earlier TSBS pair |
| Kdb+ embedded q run | 12 | s | Kdb+ pair |
| Neo4j 600k path traversal | 0.8468 | s | seven-database live run |
| TPC-H join and scan, all engines | 152.95 | s/pass | seven-database live run |
| IMDb nine-engine comparison | 4.65 | s/pass | conversation record in `docs/design/CONTEXT.md` |

## 4. Table 1, deterministic floors

Each row is one workload family. Columns give the pair count, the derived floor in seconds for one pair, and the family total in seconds.

| Workload family | Pairs | Per pair (s) | Total (s) |
|---|---|---|---|
| Archive extraction | 1 | 50.3 | 50.3 |
| TPC-H scale factor 1 load | 5 | 51.8 | 259.0 |
| IMDb load | 8 | 179.7 | 1437.3 |
| IEEE fraud load | 3 | 33.4 | 100.2 |
| ClickBench load | 4 | 4.3 | 17.1 |
| YCSB durable writes | 4 | 69.0 | 275.9 |
| Fifty fraud cases | 5 | 26.7 | 133.6 |
| TSBS load and query | 7 | 7.6 | 52.9 |
| Kdb time series | 7 | 12.0 | 84.0 |
| Small relational | 5 | 72.0 | 360.0 |
| Key value and range | 6 | 13.0 | 78.0 |
| Graph and LDBC | 5 | 12.2 | 61.2 |
| **Total** | **60** | | **2908.8** |

The 60 pairs exclude four BenchBase pair plans. The review file counts 64 pairs. I do not fabricate a floor for the four missing plans.

## 5. Table 2, measured query time

Each row is one workload family. Columns give the measured query seconds for one pass and the four-pass total.

| Workload family | One pass (s) | Four passes (s) |
|---|---|---|
| TPC-H join and scan | 152.95 | 611.8 |
| IMDb nine-engine comparison | 4.65 | 18.6 |
| Small relational | 58.1 | 232.4 |
| Fifty fraud cases | 26.72 | 26.7 |
| TSBS | 4.3 | 17.2 |
| Kdb time series | 12.0 | 12.0 |
| Key value and range | 13.0 | 13.0 |
| Graph traversal | 0.8468 | 3.4 |
| **Total query seconds** | | **935.2** |

## 6. Corrected total

```text
setup       960.0 s   = 15 s * 64 pairs
load       2908.8 s   = Table 1 total
query       935.2 s   = Table 2 total
--------------------------------
total      4804.0 s   = 1.334 hours
```

The former estimate of 33.1 hours is 24.8 times this deterministic floor. The gap is not hardware throughput. It is process setup, toolchain work, unsupported gates, and unmeasured cases that the former estimate folded into its per-pair hours.

## 7. Inputs I rejected

1. I rejected the Neo4j batch window of 4,603 seconds. A container stop ended that run. I used the measured 0.8468-second traversal instead.
2. I rejected the i7-1165G7 numbers in `docs/design/VON_NEUMANN_LIMITS.md`. They describe another host.
3. I rejected the first NVMe write probe at 0.033 GB/s. It was a cold outlier. I used the two steady runs.
4. I did not invent a row width for TPC-H, ClickBench, IEEE fraud, or LDBC. I used the named archive byte counts.

## 8. Limits of this result

1. This is a measured floor. It is not the duration of a full 64-pair run.
2. Four BenchBase pair plans have no measured input. I did not include them in the load floor.
3. ScyllaDB cases report `unsupported` under the 2 gigabyte limit. Their time is the startup attempt, 90 seconds, not a query time.
4. TSBS cases report `unsupported` for ShelfDB until a `Tick` type exists.
5. The BenchBase and ClickBench plans name no ShelfDB runner. Those pairs cannot complete without a runner.

## 9. Warnings and notes

- **CAUTION:** Do not present 1.334 hours as a completed benchmark run. It is a deterministic floor from measured inputs.
- **CAUTION:** Do not present 33.1 hours as a measured duration. The review file already rejects it.
- **NOTE:** The archive extraction rate was measured on one 24-megabyte member. A full extraction may differ.
- **NOTE:** The SQL load rate was measured on pipe-delimited TPC-H customer data. Other formats may load at another rate.
- **NOTE:** I excluded the protected neural-network archive from this analysis.
