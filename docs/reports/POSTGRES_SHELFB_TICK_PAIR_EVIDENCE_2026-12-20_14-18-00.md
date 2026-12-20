# PostgreSQL versus ShelfDB Tick pair evidence

Timestamp: 2026-12-20_14-18-00, local time 14:18:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `54d3afa5b4852a086cace9e4cc0acd886fbf3811`.
Observed start: 2026-12-20T14:17:09+05:30.
Observed end: 2026-12-20T14:17:29+05:30.

## 1. Result

PostgreSQL 16 ran in one container with the Rust youki runtime and resource
limits of one central processing unit and 2 gigabytes of memory. ShelfDB used
the native C++23 kernel on all six cases. No fallback occurred. PostgreSQL was
faster in every case. Row counts matched after removing four psql formatting
lines from each PostgreSQL output.

## 2. Container runtime correction

The first start attempt failed with `could not find cgroup mount in
/proc/self/cgroup`. Windows Subsystem for Linux presents the unified cgroup at
`0::/`. Podman 3.4 needs a named cgroup path. The driver now wraps each Podman
call in `systemd-run --scope --collect`, which gives a named scope. The youki
runtime receives resource limits and runs the container. Each call uses a
unique unit name. The readiness wait was extended from 20 seconds to 90 seconds
because PostgreSQL initialization exceeded the first limit.

## 3. Hardware and resources

The host is an AMD Ryzen 3 7320U with 8 logical cores and 5.7 gigabytes of
random access memory. One container ran at a time. The container held one CPU
and 2048 megabytes of memory. The driver used one thread per pass. Three
measured passes ran per SQL query. ShelfDB ran one measured pass through the
production Tick runner.

## 4. Query text

Table 1 answers this question: which SQL text each case used. Rows are cases.
Columns are the case, the exact SQL, and the TQL source. The TQL text is in
`queries()` in `tick_bench.rs`.

| Case | Exact PostgreSQL SQL | TQL source |
|---|---|---|
| window | `SELECT i/60 AS bucket, AVG(price), SUM(size) FROM Tick GROUP BY i/60 ORDER BY bucket;` | `queries()` window |
| slice | `SELECT AVG(price), SUM(size) FROM Tick WHERE i >= 900 AND i < 4500;` | `queries()` slice |
| point | `SELECT price, size FROM Tick WHERE i = 2535;` | `queries()` point |
| scan | `SELECT AVG(price) FROM Tick;` | `queries()` scan |
| single-groupby-1-1-1 | `SELECT i/60 AS bucket, AVG(price) FROM Tick WHERE i >= 0 AND i < 3600 GROUP BY i/60 ORDER BY bucket;` | `queries()` single-groupby-1-1-1 |
| lastpoint | `SELECT i, price, size FROM Tick ORDER BY i DESC LIMIT 1;` | `queries()` lastpoint |

## 5. Measured times

Table 2 answers this question: what each engine measured. Rows are cases.
Columns are the case, the PostgreSQL median in microseconds, the ShelfDB time
in microseconds, the matched row count, and the backend source. PostgreSQL
output lines include four psql formatting lines per result.

| Case | PostgreSQL median (microseconds) | ShelfDB time (microseconds) | Matched rows (count) | Backend source |
|---|---:|---:|---:|---|
| window | 5045 | 206143 | 84 | cpp23 native |
| slice | 3601 | 201981 | 1 | cpp23 native |
| point | 2535 | 197525 | 1 | cpp23 native |
| scan | 2675 | 180502 | 1 | cpp23 native |
| single-groupby-1-1-1 | 4966 | 205066 | 60 | cpp23 native |
| lastpoint | 3619 | 197135 | 1 | cpp23 native |

## 6. Gates

1. One container ran at a time. PASS.
2. Container limits were one CPU and 2048 megabytes. PASS.
3. Row counts matched on all six cases. PASS.
4. The backend source was `cpp23` on all six cases. PASS.
5. No fallback occurred. PASS.
6. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.
7. The container was removed after the pair. PASS.

## 7. Evidence files

- `sheaf-db/results/matrix_postgres_ok_2026-12-20_14-18-00/POSTGRES_SHELFB_PAIR_2026-12-20_14-17-29.json`
- `sheaf-db/results/matrix_postgres_2026-12-20_14-12-00/` failed cgroup attempt
- `sheaf-db/results/matrix_postgres_final_2026-12-20_14-15-00/` readiness timeout attempt

## 8. Warnings and cautions

- **CAUTION:** ShelfDB time includes parsing, loading 5,000 hypercells, and
  solving. The PostgreSQL time measures the query only. Do not report a
  like-for-like speed ratio.
- **NOTE:** `SECTION_ENERGY` has no SQL equivalent. This pair compares row count
  only.
- **NOTE:** The PostgreSQL container used password authentication inside the
  container only. No secret entered Git.
