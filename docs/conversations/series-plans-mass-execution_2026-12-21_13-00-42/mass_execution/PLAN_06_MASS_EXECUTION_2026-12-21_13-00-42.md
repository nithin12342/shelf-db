# Plan 06: mass execution and evidence

Timestamp: 2026-12-21 13:00:42 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 9a74c164825694bf3caa64580d227626054b9745.
Bounded context: Verification evidence.
Dependencies: Plans 01 through 05.

Result: This plan executes the whole series and records every command. No case is marked done on a claim. Every row needs a command, a log, an expected value, an actual value, a status, and a commit.

Table 1 answers this question: what does mass execution produce? Rows are artifacts. Columns are the artifact and the content.

| Artifact | Content |
|---|---|
| `mass_execution/logs/` | One raw log per command |
| `mass_execution/cases.csv` | One row per case with expected, actual, status, cause, command, and commit |
| `mass_execution/cost.csv` | Cloud instances, start time, end time, region, and measured invoice |
| `mass_execution/FINAL_REPORT_<timestamp>.md` | Commands, results, gaps, and provenance |
| `mass_execution/STOP_GATE.md` | Failed gate, cause, and rollback point |

1. Create the folders before the first command.
2. Read Plan 00. Do not reorder plans.
3. Run Plan 01. If a gate fails, write `STOP_GATE.md` and stop.
4. Run Plan 02. In process cases use local data. Cluster cases stay BLOCKED until Plan 05.
5. Run Plan 03. Compare pipeline output byte for byte against the single threaded oracle.
6. Run Plan 04. Keep Lean model evidence separate from runtime evidence.
7. Run Plan 05 only after Plans 02, 03, and 04 pass.
8. Start the budget timer and budget alert before cloud instance creation.
9. Tear down cloud instances even on failure.
10. Write the final report after every gate passes or after a documented stop.

Table 2 answers this question: what are the ledger columns? Rows are columns. Columns are the column and the rule.

| Column | Rule |
|---|---|
| case_id | Unique and stable |
| phase | Plan number |
| dataset | Frozen CSV or cloud fixture name |
| entry_point | Production function or cloud command |
| oracle | Source of the expected value |
| expected_value | Value from the frozen oracle or named cause |
| actual_value | Observed value from the log |
| status | PASS, FAIL, UNSUPPORTED, or BLOCKED |
| cause | Named cause for BLOCKED or UNSUPPORTED |
| command | Exact command that produced the log |
| commit | Full forty character hash from `git rev-parse HEAD` |

WARNING: A cloud run without teardown is a failure. Record the invoice or mark the cost evidence BLOCKED.

NOTE: This plan does not push. Central instructions require explicit user approval before a push. Granular commits stay local until approval.
