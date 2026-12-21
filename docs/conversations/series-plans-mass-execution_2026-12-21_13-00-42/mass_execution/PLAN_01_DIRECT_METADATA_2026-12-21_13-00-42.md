# Plan 01: direct metadata and sequential layout

Timestamp: 2026-12-21 13:00:42 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 9a74c164825694bf3caa64580d227626054b9745.
Bounded context: SequentialTierLayout.

Result: This plan closes the metadata path. The direct address index and the sequential arena already exist. This plan verifies them, adds the dense key gate, and records the complexity result.

Table 1 answers this question: what nodes does this plan close? Rows are nodes. Columns are the node, the acceptance criteria, and the status.

| Node | Acceptance criteria | Status |
|---|---|---|
| METHOD-107 | One hundred real rows sit in one contiguous arena | Verified |
| METHOD-108 | Ordered metadata resolves every key to the exact bytes | Verified |
| METHOD-109 | Ten hot keys gain real contiguous copies and priority two | Verified |
| METHOD-110 | Unavailable physical tiers return named BLOCKED causes | Verified |
| METHOD-111 | Sequential and random scans return equal sums with measured timings | Verified |
| METHOD-112 | Dense keys resolve in constant time and sparse keys report a named fallback | Verified |

1. Re-run `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_sequential_layout -- --nocapture`.
2. Re-run `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_direct_metadata -- --nocapture`.
3. Confirm sequential cost stays below random key cost on the same frozen rows.
4. Confirm the sparse fallback key returns the named cause.
5. Append measured values to the result CSV under `results/checklist_closure_2026-12-21_11-07-34/`.

Table 2 answers this question: what is the exit gate? Rows are gates. Columns are the gate and the condition.

| Gate | Condition |
|---|---|
| Compile | Zero errors and zero unused warnings |
| Execution | Both tests pass with real frozen customer data |
| Complexity | Direct resolve is faster than binary search on the same host |
| Fallback | Sparse key returns the named cause and no silent success |
| Evidence | Log and result row exist for both commands |

WARNING: Constant time metadata resolve is not universal superiority. Keep the complexity warning in the report.

NOTE: This plan can start now. It has no upstream dependency.
