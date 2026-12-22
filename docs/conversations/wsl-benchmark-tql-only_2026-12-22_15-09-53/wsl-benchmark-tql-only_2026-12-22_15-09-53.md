# Conversation record: WSL benchmark TQL only

Timestamp: 2026-12-22 15:25:56 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Commit before start: 4ed826346db22959411629674054f397bd877426.
Commit after end: 667ce5dfcbc2d64b111f7ef8ca3fdd579e11d013.
Top commit: 667ce5dfcbc2d64b111f7ef8ca3fdd579e11d013.

## Objective

Run only the newly created ShelfDB binary in Windows Subsystem for Linux on the specific benchmark TQL queries. Do not run opponent databases.

## Modified files

1. `sheaf-db/crates/sheaf-app/src/bin/shelfdb_all.rs`. Objective: wire `tql-file` and `tql` commands.
2. `sheaf-db/crates/sheaf-app/src/bin/shelfdb_all/tql_file_cmd.rs`. Objective: run TQL files and inline TQL through the production executor with measured timing.
3. `sheaf-db/crates/sheaf-app/tests/t_tql_file_module.rs`. Objective: verify the TQL file runner with real frozen rows.
4. `docs/conversations/wsl-benchmark-tql-only_2026-12-22_15-09-53/`. Objective: hold the runner scripts, WSL build log, WSL benchmark log, and report.
5. `docs/conversations/finish-all-plans-execution_2026-12-22_11-15-40/mass_execution_results/cases.csv`. Objective: append five WSL benchmark rows.

## Result

1. Only ShelfDB ran. No opponent database started.
2. Redis key set sample returned 100 rows in 15.731 ms.
3. Redis key get sample returned 1 row in 10.887 ms.
4. Scylla wide point returned 200 rows in 11.691 ms.
5. Scylla clustering range returned 100 rows in 13.929 ms.
6. Kdb tick window returned 1667 rows in 1857.726 ms from 100000 CSV rows.
7. TPC-H SF1 lineitem.tbl and the plain SNAP Facebook edge list are absent on disk. Those cases did not run as standalone TQL.
8. Full Windows workspace passed with 187 ok result lines and zero failed targets.
9. No push occurred. Central instructions require explicit user approval before a push.
