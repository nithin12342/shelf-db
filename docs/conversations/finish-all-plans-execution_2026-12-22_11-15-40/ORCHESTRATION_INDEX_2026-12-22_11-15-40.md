# Orchestration index 2026-12-22_11-15-40

Timestamp: 2026-12-22 11:15:40 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece.

Result: This folder coordinates three parallel work packages and one parent integration package. Each package has a separate file owner. The parent wires modules, runs the full workspace, and writes evidence.

Table 1 answers this question: which subagent owns which work? Rows are work packages. Columns are the owner, the files, and the gate.

| Owner | Files | Gate |
|---|---|---|
| Subagent one | `crates/sheaf-engine/src/checklist/` and `crates/sheaf-app/tests/t_distributed_correctness.rs` | All distributed correctness tests pass on frozen CSV data |
| Subagent two | `crates/sheaf-engine/src/pipeline/` and `crates/sheaf-app/tests/t_horizontal_pipeline.rs` | Five stage pipeline output equals the single threaded oracle |
| Subagent three | `proofs/after-code-lean-verification/AfterCodeVerification/Proofs/DirectIndex.lean` | Lean build passes with the new proof |
| Parent | `lib.rs`, `checklist/mod.rs`, evidence, conversation record, and commits | Full workspace run and final report pass |

1. Subagents do not commit and do not push.
2. Subagents do not edit `AGENTS.md`, `SKELETON.md`, plan folders, or benchmark result folders.
3. The parent waits for all three subagents before wiring modules.
4. The parent runs every new test with `SHEAF_NATIVE_DISABLE=1` and the GNU Rust toolchain.
5. The parent writes one log per command under `mass_execution_results/logs/`.
6. The parent writes one row per case in `mass_execution_results/cases.csv`.
7. No item is left unresolved. Hardware and cluster cases return named causes from production code and pass their named-cause tests.

The orchestration flow has this shape.

```text
[three subagents in parallel]
        |
        v
[parent wires modules]
        |
        v
[cargo check and targeted tests]
        |
        v
[full workspace execution]
        |
        v
[evidence CSV and final report]
```

WARNING: Do not start the full workspace run before all three subagents finish. Partial wiring fails the gate.

NOTE: This file is an orchestration record. It is updated when results arrive.
