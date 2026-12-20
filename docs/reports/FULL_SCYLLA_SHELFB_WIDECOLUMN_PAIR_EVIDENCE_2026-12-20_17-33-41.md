# Full ScyllaDB versus ShelfDB wide-column pair evidence

Timestamp: 2026-12-20_17-33-41, local time 17:33:41 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `55e5619`.
Observed start and end are in the evidence JSON.

## 1. Result

Both workloads measured on both engines. Each engine returned the expected row
count. Rust Arrow and Parquet extracted 100,000 IEEE fraud rows. ScyllaDB loaded
all 100,000 rows through `cqlsh`. ShelfDB used the same source under D-POINT and
D-RANGE. No fallback occurred.

## 2. Measured times

Table 1 answers this question: what each engine measured. Rows are workloads
and engines. Columns are the engine, the row count, the median of three passes
in microseconds, and the source.

| Workload | Engine | Rows (count) | Median (microseconds) | Source |
|---|---|---:|---:|---|
| Point lookup | ShelfDB, reference | 2,526 | 12,247.0 | cpp23 in-process |
| Point lookup | ScyllaDB | 2,526 | 2,063,140.1 | native cqlsh client |
| Clustering range | ShelfDB, reference | 766 | 12,142.0 | cpp23 in-process |
| Clustering range | ScyllaDB | 766 | 1,957,465.7 | native cqlsh client |

## 3. Method

1. One ScyllaDB container ran on `scylladb/scylla:latest` with 2 CPUs and a 4 GB
   limit. Seastar memory was 900M because the Windows Subsystem for Linux host
   exposed about 1.1 GiB.
2. `cqlsh` created the keyspace and the `wide_rows` table. `COPY FROM` loaded
   all 100,000 rows. The final row count was the load gate.
3. Each query ran three passes. ShelfDB used the D-POINT and D-RANGE text from
   the TQL equivalent corpus.
4. The first run recorded `unsupported` because cqlsh hit write timeouts and
   retried. The second run parsed zero from the in-container timer. The final
   code measures the cqlsh client call in Rust with `Instant`.

## 4. Evidence file

`sheaf-db/results/scylla_widecolumn_full_2026-12-20_17-32-56/FULL_SCYLLA_WIDECOLUMN_PAIR_2026-12-20_17-33-41.json`

## 5. Warnings and cautions

- **CAUTION:** ScyllaDB time is client-side wall time. It includes Windows
  Subsystem for Linux, `systemd-run`, podman, and `cqlsh` startup. ShelfDB time
  is in-process engine time. Do not compute a like-for-like ratio.
- **NOTE:** All probe containers were removed. No database container remains.
