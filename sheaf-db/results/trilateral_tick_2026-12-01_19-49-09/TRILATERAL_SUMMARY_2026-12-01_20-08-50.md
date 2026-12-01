# Trilateral Rerun Summary

Timestamp: 2026-12-01_20-08-50, local time 20:08:50 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `58795fa794261490b0077ab796adb96131c8d60a`.

## 1. Run Windows (UTC+05:30)

Each row is one rerun phase. Each column gives the start time, stop time, and status.

| Phase | Start time (UTC+05:30) | Stop time (UTC+05:30) | Status |
|---|---|---|---|
| `rust-shelf-db` native TQL (`MATCH HYPERCELL`, 6 queries) | 2026-12-01 20:08:11 +05:30 | 2026-12-01 20:08:12 +05:30 | Pass |
| `compatibility layer shelf-db` SQL (Kdb+ 4 queries) | 2026-12-01 20:08:12 +05:30 | 2026-12-01 20:08:23 +05:30 | Pass |
| `compatibility layer shelf-db` SQL (TSBS 2 queries) | 2026-12-01 20:08:40 +05:30 | 2026-12-01 20:08:45 +05:30 | Pass |

## 2. Cause of SQL Scan Latency

1. `compatibility layer shelf-db` scans 6,250 pages (16 rows per page) on `quotes` (100,000 rows) in `sheaf-db/data/shelf_kdb_tick`.
2. Point lookups (`point` at 0.519 ms, `lastpoint` at 0.544 ms) prune pages via `Pushdown`, whereas `scan` (408.501 ms) reads all 6,250 pages.
3. `rust-shelf-db` executes all six `MATCH HYPERCELL` queries in 3.015 ms to 4.034 ms on 256 `Tick` cells.
