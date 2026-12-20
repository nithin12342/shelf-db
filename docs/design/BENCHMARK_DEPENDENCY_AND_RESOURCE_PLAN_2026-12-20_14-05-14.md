# Benchmark dependency and resource plan

Timestamp: 2026-12-20_14-05-14, local time 14:05:14 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `d82b3746d5bdf85174c1ba061e3a578127026f66`.

## 1. Result

All ten container images are cached on disk. The container runtime is Rust
written. One SQLite versus ShelfDB pair ran with real input and passed all
gates. The full matrix needs about 3.5 to 4 hours of wall time when every
executable pair uses the 180-second cooldown. Unsupported cases need no run.

## 2. Host and reservation

Table 1 answers this question: what hardware drives the plan. Rows are
resources. Columns are the resource, the measured value, and the reserved
share.

| Resource | Measured value | Reserved share |
|---|---:|---|
| Central processing unit | AMD Ryzen 3 7320U, 8 logical cores | 4 cores for the host, 1 core for one container |
| Random access memory | 5.7 gigabytes | 2.85 gigabytes for the host, 2 gigabytes for one container |
| Free disk, Windows drive | 294.6 gigabytes | shared with the repository |
| Free disk, Windows Subsystem for Linux | 921 gigabytes | image cache and container storage |
| Parquet data on disk | 2.94 gigabytes | read only |

## 3. Installed dependencies

Table 2 answers this question: which dependencies exist before execution.
Rows are dependencies. Columns are the dependency, the version, and the
location.

| Dependency | Version | Location |
|---|---|---|
| Rust command line tools | 1.98.0 | Windows host |
| GNU Rust toolchain | stable x86_64 pc windows gnu | Windows host |
| youki | 0.8.0 | `bench_deps/youki/`, copied to `/usr/local/bin/youki` in Windows Subsystem for Linux |
| Podman client | 3.4.4 | Windows Subsystem for Linux, Ubuntu 22.04 |
| Skopeo | 1.4.1 | Windows Subsystem for Linux |
| SQLite command line tool | 3.55.0 | `tools_work/sqlite/sqlite3.exe` |
| ShelfDB app | local debug build | `sheaf-db/target/debug/sheaf-app.exe` |
| ShelfDB Tick runner | local debug build | `sheaf-db/target/debug/tick_bench.exe` |
| Rust matrix driver | local debug build | `sheaf-db/target/debug/matrix_driver.exe` |

## 4. Cached container images

Table 3 answers this question: which images are cached and how long each pull
took. Rows are images. Columns are the image, the pull duration in seconds, and
the outcome. The measured total is 560 seconds.

| Image | Pull duration (seconds) | Outcome |
|---|---:|---|
| `postgres:16-alpine` | 31 | cached |
| `mariadb:11.4` | 32 | cached |
| `redis:7-alpine` | 11 | cached |
| `valkey/valkey:8-alpine` | 11 | cached |
| `scylladb/scylla:latest` | 64 | cached |
| `neo4j:5-community` | 78 | cached |
| `mongo:7` | 73 | cached |
| `timescale/timescaledb:latest-pg16` | 165 | cached |
| `influxdb:2` | 43 | cached |
| `questdb/questdb:latest` | 52 | cached |

The first pull attempt used `mariadb:11-alpine`. The registry returned
`manifest unknown`. The supported tag `mariadb:11.4` replaced it. The pull log
is at `bench_deps/image_pull_log.txt`. No image pull needs internet after this
step unless an image is removed.

## 5. Missing dependencies

1. DuckDB command line tool. Not installed. Download before its pair.
2. Kdb+ q interpreter. A license token is absent. Record `unsupported`.
3. BenchBase, YCSB, memtier, and TSBS runners. Tool archives exist under
   `attached_bundle_review_2026-11-28_14-19-54/` but are not built.
4. ClickBench data subset. Not present as a local table.
5. The `Tick` hypercell type for TSBS. Absent in the query layer. Record
   `unsupported` until it exists.

## 6. Time estimate

The estimate uses three measured inputs. First, the image pull total was 560
seconds. Second, the SQLite versus ShelfDB pair with 5,000 rows used 3 seconds
of measured run time. Third, the Parquet data totals 2.94 gigabytes. A small
subset of 100,000 rows loads in an estimated 5 to 30 seconds on this hardware.
The 180-second cooldown follows each executable pair.

Table 4 answers this question: what the full matrix costs. Rows are work
classes. Columns are the count, the seconds per item, and the total in minutes.

| Work class | Count | Seconds per item | Total (minutes) |
|---|---:|---:|---:|
| Image pulls | 10 | measured 56 average | 9.3 |
| Small executable pairs, including cooldown | 40 | 190 to 215 | 127 to 143 |
| Large executable pairs, including cooldown | 9 | 250 to 320 | 38 to 48 |
| Unsupported records | 10 | 5 | 0.8 |
| Total | 59 | not applicable | 175 to 201 |

The estimate rounds to 3.0 to 3.4 hours. Add time for tool builds. The estimate
is a derivation from measured pull times, measured pair times, and data size.
It is not an execution time. Record the real start and end times for every pair.

## 7. Execution rules

1. Run one pair at a time. Do not run two containers.
2. Give one container one central processing unit and 2 gigabytes of memory.
3. Pass the youki runtime path explicitly on each Podman run.
4. Record the observed start and end times with the UTC offset.
5. Record the native or fallback source for every ShelfDB path.
6. Stop and fix a pair that hits an unexpected fallback.
7. Do not report a fallback as a performance win.
8. Wait 180 seconds after each executable pair.
9. Commit evidence files one file at a time. Push once after the matrix ends.

## 8. Warnings and cautions

- **CAUTION:** The first SQLite pair compared whole-program ShelfDB cost with
  SQLite query cost. Do not report that ratio as a like-for-like speed result.
- **CAUTION:** The 34 pair plans without exact SQL text cannot run as exact-text
  comparisons. Record `unsupported` or load text from the named tool.
- **NOTE:** The matrix driver is Rust only. It does not use a Python binding.
