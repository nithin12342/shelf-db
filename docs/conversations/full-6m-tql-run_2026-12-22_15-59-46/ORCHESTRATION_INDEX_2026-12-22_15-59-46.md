# Orchestration index 2026-12-22_15-59-46

Timestamp: 2026-12-22 15:59:46 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit: 41a2e990a23533fda105702e1ab4be13bafd73f3.

Result: Only ShelfDB will run. The full 6001215 row TPC-H SF1 lineitem dataset will be regenerated from the present dbgen archive. Full row compatibility and all TQL equivalent scan queries will be executed in Windows Subsystem for Linux. No opponent database will be started.

Table 1 answers this question: which work packages are active? Rows are packages. Columns are the owner, the scope, and the gate.

| Owner | Scope | Gate |
|---|---|---|
| Parent | Regenerate full `lineitem.tbl` with dbgen and check row count | 6001215 rows present |
| Subagent one | Add `tpch_full_cmd.rs` full segment TQL equivalent runner | Small real TBL fixture passes full row compatibility |
| Parent | Wire command, build Linux binary, run full 6001215 rows three times | Full row compatibility and sum match independent CSV oracle |
| Parent | Write report, ledger, commits, and task records | Evidence complete |

WARNING: No sample row substitution. No partial run report.

NOTE: This file is an orchestration record. It is updated when results arrive.
