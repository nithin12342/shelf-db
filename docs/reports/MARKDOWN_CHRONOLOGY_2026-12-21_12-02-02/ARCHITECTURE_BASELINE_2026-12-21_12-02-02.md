# Architecture baseline 2026-12-21_12-02-02

Timestamp: 2026-12-21 12:02:02 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: 99780b5dc11dcf3473a1eb2bb8443d393e3393ff.
Chronology: `docs/reports/MARKDOWN_CHRONOLOGY_2026-12-21_12-02-02/MARKDOWN_CHRONOLOGY_2026-12-21_12-02-02.md`.

Result: This file states the current architecture from `SKELETON.md`, the source of truth. It lists authoritative sources and drift controls. Use it before writing new comprehensive architecture documents.

Table 1 answers this question: what is the current data flow? Rows are bounded contexts in order. Columns are the position, the context, and the role.

| Position | Bounded context | Role |
|---:|---|---|
| 1 | TopologyCore | Owns the graded poset and incidence math. |
| 2 | StalkMorphism | Owns discrete and continuous payloads and morphisms. |
| 3 | StorageEngine | Owns bytes on disk and in random access memory. |
| 4 | SheafKernel | Owns native math kernels. |
| 5 | TQLCompiler | Owns Topological Query Language parsing and lowering. |
| 6 | EngineRuntime | Owns execution and placement. |
| 7 | DistributedEngine | Owns sharding, replication, and agreement. |

A second data flow order covers the checklist work: HardwareChain, DistributedGate, ApachePaths, OperationCorpus. A third covers sequential memory: SequentialTierLayout.

Table 2 answers this question: what is the verified state? Rows are feature sets. Columns are the set, the PASS count, the FAIL count, and the BLOCKED or UNSUPPORTED count.

| Feature set | PASS (rows) | FAIL (rows) | BLOCKED or UNSUPPORTED (rows) |
|---|---:|---:|---:|
| Case ledger | 212 | 0 | 21 |
| Transformation gaps | 8 | 48 | 2 |
| Mapped features | 23 | 1 | 7 |
| Inventory features | 43 | 1 | 4 |
| Checklist closure concepts | 5 | 0 | 7 |

1. `SKELETON.md` is the source of truth. Historical reports do not prove current implementation.
2. `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json` is the ordered reading index. Use it before older reports.
3. The verification report at `docs/reports/VERIFICATION_REPORT_2026-12-21_10-34-31.md` records commands and results for the import run.
4. The checklist report at `docs/reports/CHECKLIST_CLOSURE_REPORT_2026-12-21_11-07-34.md` records later hardware, distributed, and Apache results.
5. The root checklist file is an exception. It stays at the repository root and appears in the chronology at its own timestamp.
6. `docs/conversations/` is already chronological. It is excluded from the new chronology.

WARNING: Do not use a historical report as current evidence. Check the commit, the command, and the current source of truth first.

NOTE: The protected archive is excluded from all scans, reads, searches, and subagent tasks.
