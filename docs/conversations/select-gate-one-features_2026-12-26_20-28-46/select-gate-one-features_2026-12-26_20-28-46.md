# Conversation Record select-gate-one-features

Timestamp: 2026-12-26_20-28-46, local time 20:28:46 +05:30 (Asia/Kolkata).
Agentic IDE: OpenCode.
Objective: Complete Gate 1 of the selected feature implementation prompt by choosing three to five canonical features and stating their grammar productions or code paths.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Commit before start: 936d197d0f75dc5116a62c66fadd6ab0f24cd8a0.
Commit after end: no commit occurred.
Start commit: 936d197d0f75dc5116a62c66fadd6ab0f24cd8a0.
End commit: no commit occurred.

## Modified files

Table 1 answers this question: which files did this task create or modify? Rows are files. Columns are the file path, the objective, and the status.

| File path | Objective | Status |
|---|---|---|
| docs/reports/beyond_core_databases_2026-12-23_21-36-00/full_scale_verification_suite_2026-12-26_16-03-33/00_MASTER/GATE1_SELECTION_2026-12-26_20-28-46.md | Record the four selected canonical features and their grammar or code paths | Created, uncommitted |
| docs/conversations/select-gate-one-features_2026-12-26_20-28-46/select-gate-one-features_2026-12-26_20-28-46.md | Record this request and response | Created, uncommitted |

## Selected features

1. FEAT-00306 `approx_count_distinct`, TQL grammar and HyperLogLog fold.
2. FEAT-04770 `median`, TQL grammar and quantile fold.
3. FEAT-07984 `stddev`, TQL grammar and sample standard deviation fold.
4. FEAT-01822 `derived_condition_pushdown`, BCSF zone map predicate pushdown.

## Verification

1. Gortex daemon v0.64.12+824fbf7 reported `shelf-db` fresh at commit 182a9794560a.
2. The 9,385 row Phase 1 registry was queried for exact canonical IDs and verbatim terms.
3. `sheaf-query/src/syntax/ast.rs` and `emit_parser.rs` were read through Gortex for grammar evidence.
4. `sheaf-app/src/exec/sketch.rs` was read through Gortex and confirmed `HyperLogLog`.
5. `bench_deps/tpch_sf1_full/lineitem.tbl` was confirmed at 753862072 bytes with matching SHA-256 in the prior task.
6. The protected archive was excluded from every scan and read.

```text
[Gate 1 selection] --> [stop for review] --> [Gate 2 compile]
```

NOTE: No production code changed. No commit occurred. No test ran.
