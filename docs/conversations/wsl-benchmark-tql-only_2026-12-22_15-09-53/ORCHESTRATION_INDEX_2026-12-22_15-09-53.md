# Orchestration index 2026-12-22_15-09-53

Timestamp: 2026-12-22 15:09:53 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit: 4ed826346db22959411629674054f397bd877426.

Result: Only ShelfDB will run. No opponent database will be started. The new ShelfDB binary will run in the Windows Subsystem for Linux on the exact benchmark TQL queries and full data sets named in the user's Table 1.

Table 1 answers this question: which work packages are active? Rows are work packages. Columns are the owner, the scope, and the gate.

| Owner | Scope | Gate |
|---|---|---|
| Subagent one | Locate exact benchmark TQL queries and full data file paths | Paths reported and full data presence checked |
| Subagent two | Add `tql-file` and `tql` subcommands to the installed binary module | Production TQL file runner passes real data test |
| Parent | Wire module, rebuild Linux binary in WSL, execute only ShelfDB cases, write evidence | Every runnable ShelfDB case has a command, real output, and measured time |

1. Do not start SQLite, DuckDB, PostgreSQL, Neo4j, Redis, ScyllaDB, or Kdb plus.
2. Do not use opponent times as ShelfDB outputs.
3. Record each ShelfDB command, input path, row count, elapsed nanoseconds, and observed result.
4. If a full data set is absent on disk, state that fact with its exact path. Do not fabricate a run.

WARNING: Opponent databases are explicitly out of scope for this task.

NOTE: This file is an orchestration record. It is updated when results arrive.
