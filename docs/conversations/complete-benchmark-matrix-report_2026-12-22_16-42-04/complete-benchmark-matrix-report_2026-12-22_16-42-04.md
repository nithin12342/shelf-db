# Conversation record: complete benchmark matrix report

Timestamp: 2026-12-22 16:42:04 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Commit before start: 6612aa275ba771f6450bf62afc189d9eb864e137.
Commit after end: 63a51ef3b312b4d9684a3eccd702371b9c5e3fba.
Top commit: 63a51ef3b312b4d9684a3eccd702371b9c5e3fba.

## Objective

Report the complete performance comparison between ShelfDB and each opponent database, with special focus on each opponent strength and every query that passed on the 6 million row data set.

## Modified files

1. `docs/reports/COMPLETE_BENCHMARK_COMPARISON_2026-12-22_16-42-04.md`. Objective: report the 6 million row query table, the complete benchmark matrix, Kdb plus queries, native equivalents, and evidence sources.
2. `docs\conversations\complete-benchmark-matrix-report_2026-12-22_16-42-04\complete-benchmark-matrix-report_2026-12-22_16-42-04.md`. Objective: record this request and its provenance.
3. `C:\Users\thela\agent-actions\projects\shelf-db\2026-12-22_16-42-04_complete-benchmark-report\00-task-summary.md`. Objective: record the task in the central action folder.
4. `C:\Users\thela\agent-actions\projects\shelf-db\PROJECT_TASKS_INDEX.md`. Objective: append this task with OpenCode as the agentic IDE.

## Result

1. ShelfDB wins the 6 million row scan against SQLite by 27.479 times, DuckDB by 1.741 times, and PostgreSQL by 43.113 times.
2. ShelfDB wins Neo4j two-hop by 9.330 times and ScyllaDB point and range by 168.461 and 161.214 times.
3. Redis wins key set and key get by 178.187 and 145.162 times on its 5000000 operation basis.
4. Kdb plus has no measured opponent time on this host. ShelfDB measured all four tick queries.
5. The fresh ShelfDB-only WSL full 6 million row run is reported separately and is not mixed with opponent timings.
6. No push occurred. Central instructions require explicit user approval before a push.
