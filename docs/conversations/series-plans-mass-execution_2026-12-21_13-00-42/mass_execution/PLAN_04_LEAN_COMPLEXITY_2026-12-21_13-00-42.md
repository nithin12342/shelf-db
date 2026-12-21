# Plan 04: Lean and complexity integration

Timestamp: 2026-12-21 13:00:42 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 9a74c164825694bf3caa64580d227626054b9745.
Bounded context: Proofs and complexity evidence.
Dependency: Plan 01.

Result: This plan turns Lean findings into architecture rules. `complexity.txt` already has the appended section dated 2026-12-21_13-00-42. This plan verifies each appended row against code or marks it model only.

Table 1 answers this question: which Lean findings become architecture rules? Rows are findings. Columns are the finding, the code action, and the evidence gate.

| Finding | Code action | Evidence gate |
|---|---|---|
| Exact cardinality beat the bit plane scan | Maintain ExactCardinality index | Real order rows return the exact distinct count |
| Graph frontier model improved at one fixture | Keep as model only until a Rust operator exists | Lean theorem passes. No measured claim |
| Lightweight transaction check is conditional | Add distributed agreement namespace | Plan 05 cluster gate |
| Direct address resolve | Add a Lean lookup lemma | Direct index test passes on real keys |
| Sparse fallback | Add a named cause lemma | Sparse fallback test passes |

1. Add `DirectIndex.lean` under `proofs/after-code-lean-verification/AfterCodeVerification/Proofs/`.
2. Prove that a key maps to one slot and that a missing key returns none.
3. Add the theorem name to the ahead of time contract gate manifest.
4. Re-run `Push-Location proofs/after-code-lean-verification`, then run `lake build`.
5. Re-run `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-proofs --test aot_contract_gate`.
6. Re-run `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-verif-extract --lib`.
7. Re-run `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_cardinality`.
8. Update `complexity.txt` with the verified theorem names and the commands.

Table 2 answers this question: what is the exit gate? Rows are gates. Columns are the gate and the condition.

| Gate | Condition |
|---|---|
| Lean | Build passes with zero warnings |
| Ahead of time contract | Every emitted theorem name has a production oracle |
| Cardinality | Real order rows match the exact distinct count |
| Direct index | Real customer keys resolve by direct slot |
| Honesty | Model only rows stay marked model only |

WARNING: Do not report Lean inequalities as measured wall clock wins. Keep model evidence separate from execution evidence.

NOTE: `complexity.txt` is an extracted historical reference. Appending to it is allowed by this request. It is not the source of truth. `SKELETON.md` remains the source of truth.
