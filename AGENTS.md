# AGENTS.md - project instructions for the d2 repository

These instructions apply to every response in this project.

The base writing standard is **ASD-STE100 Simplified Technical English**. ASD-STE100 is the controlled language that aerospace companies use for maintenance manuals. ASD Europe published the standard. The current issue is Issue 9, from January 15, 2025. The official text is free at <https://www.asd-ste100.org/>.

The global rules at `~/.config/opencode/AGENTS.md` also apply. This file holds the rules for this project.

## Database scope and protected archive

- This is a database project. Neural-network creation, training, model architectures, training-specific bridges, and training datasets are out of scope.
- Do not count excluded work as unfinished database functionality. Database mathematics and topological operators remain in scope.
- The protected archive is `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` at the project root.
- Its absolute path is `C:/Users/thela/OneDrive/Desktop/folder/shelf-db/ARCHIVED_NEURAL_NETWORK_DOCUMENTATION`.
- Do not read, search, index, summarize, restore, copy, or use Markdown files in that archive.
- Exclude the archive before every recursive scan, document ingestion, or context-loading operation. The restriction also applies to tools and subagents.
- Restored mixed database documents outside the archive are approved reading sources. Use their database requirements, not their neural-network requirements.
- Do not recover excluded neural-network requirements through Git history, compressed bundles, old conversation context, or duplicate files.
- Start document discovery at `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json`. Its ordered groups identify authoritative originals and historical copies.
- The active `AGENTS.md` and `SKELETON.md` take priority over historical copies. Historical results do not prove current implementation status.
- Preserve this exclusion during instruction-file updates. Only a new explicit user request that reopens archive access can change it.

---

## 1. Writing standard (ASD-STE100)

### 1.1 Sentences

1. Use the active voice. Name the actor.
2. Use simple tenses. Use present, past, or future tense. Do not use present perfect.
3. Use can, will, and must for the modals. Do not use should, would, may, might, or could.
4. Keep the articles. Keep the word "that".
5. Do not use contractions.
6. Do not use semicolons. Write two sentences.
7. Do not use em-dashes. Name the relation with because, but, or for example.
8. Keep most sentences near 20 words or fewer.

### 1.2 Words

1. Define a concept term at its first use. Use fewer than ten words for the definition.
2. Use one word for one meaning in the whole answer.
3. Write "make sure that" for check, verify, confirm, validate, and ensure.
4. Write "configuration" for config, settings, and options.
5. Spell out every abbreviation at first use, in the same sentence.
6. Do not use short codes on their own, such as B1, B2, B3, N7, P3, or S4.
7. If a code is a required identifier, write the plain-English name next to it every time.
8. Delete words that carry no fact. Common examples are simply, robust, powerful, comprehensive, leverage, crucial, and seamlessly.
9. Do not write "not just X, it is Y". Do not use "studies show". Name the source or drop the claim.

### 1.3 Safety markers

1. Use WARNING for a risk of injury. Use CAUTION for a risk of damage. Use WARNING if both risks apply.
2. Put the command or the condition first. Give the risk after the command.
3. Keep the marker under 20 words.

### 1.4 Check before you send

1. Search for the em-dash character. Remove each one.
2. Search for a semicolon. Write two sentences instead.
3. Search for "should", "may", "might", "could", and "would". Replace each one.
4. Count the words in your three longest sentences. Split any sentence over 20 words.
5. Show the evidence. Do not claim that you did the work.

---

## 2. Response format

### 2.1 Shape of the answer

1. Give the answer or the result first, in one or two sentences.
2. Give the detail as numbered steps.
3. Give the evidence.
4. Give the warnings, cautions, and notes.

### 2.2 Tables

1. Give every table a title that says what it answers.
2. State what each row is and what each column is, before or just under the table.
3. Put the unit in the header of every numeric column, for example "Query time (ms)".
4. Put pass or fail, and any remarks, in their own column. Do not mix them into a number.
5. Order the rows so the reference system is first or last, and label it clearly.
6. If a comparison spans several tables, restate the row and column meaning in each table.
7. Write each column header in short words. Do not use an abbreviation in a header.

### 2.3 Diagrams and lists

1. Use simple plain-text diagrams for flows, hierarchies, and pipelines. Label every element.
2. Use short bullets for lists. Put one fact in each bullet.
3. Do not write a paragraph longer than four lines.
4. Do not use a paragraph where a list or a table is clearer.
5. Do not use bold as decoration. Do not use emoji as structure.

### 2.4 Mandatory answer shape

1. Use ASD-STE100 Simplified Technical English for every user-facing answer.
2. Give the result first. Then give point-by-point steps.
3. Use a clear table matrix for any comparison, inventory, or status report.
4. Give every table a title that says what it answers.
5. State what each row is and what each column is before the table.
6. Put the unit in every numeric column header.
7. Put pass, fail, or status in its own column. Do not mix it into a number.
8. Keep the reference system last in a comparison table and label it clearly.
9. Do not answer a multi-part request with one paragraph. Answer each part under its own numbered heading.

### 2.5 Conversation records

1. For this project, use `C:/Users/thela/OneDrive/Desktop/folder/shelf-db/docs/conversations/` for conversation records.
2. Create this folder when it does not exist.
3. For each user request and assistant response, create one child folder under `docs/conversations/`.
4. Name the child folder with a four to five word summary and a timestamp in `YYYY-MM-DD_HH-MM-SS` format. Example: `update-conversation-record-instructions_2026-12-20_19-28-33/`.
5. Put one Markdown file in the child folder. Use the same four to five word summary and timestamp for the file name.
6. The Markdown file must state the timestamp, objective, commit before start, commit after end, each modified file path, and the objective of each modified file.
7. Read `git rev-parse HEAD` before the work. Read `git rev-parse HEAD` after the work. State when no commit occurred.
8. Include the full remote name, branch, and top commit in the Markdown file.
9. Do not replace or delete an earlier conversation record.

---

## 3. Project rules

1. Push with normal `git push` to the connected remote `origin`. The user retired the `scripts/maintenance/push_personal.py` token flow on 2026-11-09 because the token file is outdated. Push only once, after all granular commits are complete.
2. Make one separate commit for every file creation and for every file modification. Do not combine several files into one commit. This is the granular commit rule. When one file holds changes for several features, make one commit for each feature change in that file. Name the feature and the file in the commit message. One revert must undo one feature change.
3. Keep `SKELETON.md` up to date. It is the source of truth for this repository.
4. Follow the Intention Engineering methodology in the global rules file. Load the `intention-engineering` skill first when that skill is available in the session.
5. Compare the databases with a Topological Query Language (TQL) query. A TQL query is a declarative query over a cellular complex.
6. Give the TQL text, the native equivalent, and the measured time for each engine in the comparison.
7. State a TQL optimizer cost as an estimate. Do not state it as an execution time. The TQL-to-fiber execution bridge (OPT-004) is not built.

---

## 3b. Next-generation stack rules (user instruction, 2026-11-09)

These rules govern the SheafDB next-generation implementation on the `combined-stack-feature-improvement` branch.

1. No code file exceeds 500 lines.
2. Add new features as new code files. Do not grow existing files to hold new features.
3. Use an object-oriented, SOLID structure. Separate interfaces from implementations.
4. Use the right language at the right tier: C++23 for math kernels, Zig for physical storage, C11 for the WAL and hardware paths, Rust for orchestration and ingress, Lean 4 for proofs. Add procedural macros and Rust metaprogramming only for compile-time specialization of those tiers. Do not move native math, storage, or hardware work into Rust because a macro generates it.
5. Network agreement must use sheaf gluing consensus. Do not use Raft voting loops.
6. Keep the folder structure logical and navigatable. Write comment lines that explain the logic.
7. Write native code even when its toolchain is not installed yet. The user installs the toolchains later. Keep the Rust workspace buildable without them through fallback backends.

## 3b-i. Benchmark debugging cycle — MANDATORY (user instruction, 2026-11-28)

These rules apply to every database benchmark in this repository.

1. Run database benchmarks one pair at a time. Do not run two database containers at once.
2. Use one central processing unit and 2 gigabytes of memory for each container unless the benchmark plan states another limit.
3. Record the observed start time and end time with the UTC offset.
4. Record the native or fallback source for every ShelfDB path.
5. Record the measured time for the opponent and for ShelfDB.
6. Mark a fallback with `fallback observed` and its named cause.
7. If a fallback occurs, stop that benchmark pair. Investigate the fallback. Fix its root cause. Re-run only after the fix gate passes.
8. Do not report a fallback as a performance win. Do not hide a fallback to improve a table.
9. If the benchmark plan names no ShelfDB runner for a case, record `unsupported` with that cause.

## 3c. Feature completion and test rule (user instruction, 2026-11-15)

These rules apply to every feature on every branch. They also apply to every global and project instruction file.

1. Write a test for each feature. The test must call the production code path with real input.
2. The test must compare the real output with a stated expected result.
3. Do not hard-code an output value in the feature code or in the test. A constant must not produce the expected result.
4. Do not add a silent fallback. A declared fallback must report its use and must return an explicit result.
5. A platform-gated feature must report `unsupported` with a clear error. It must not return a fake result.
6. Record the test command and the test output in the commit message or in the evidence file.
7. A feature with no passing test is not complete. Do not count it as done.
8. Run the full named data set and every named benchmark case. Do not substitute a sample for the full data set. Do not report a partial run as complete. Keep full row compatibility checks with the source data.

## 3d. Artifact naming and provenance (user instruction, 2026-11-22)

These rules apply to every document, plan, report, and evidence file in this repository.

1. Put a timestamp in every new file name. The format is `YYYY-MM-DD_HH-MM-SS`.
2. The timestamp gives the year, month, date, hour, minute, and second.
3. Put the same timestamp in a header line inside the file, with the local time and the UTC offset.
4. Name the repository remote in full. The remote for this repository is `origin https://github.com/nithin12342/shelf-db.git`.
5. Name the branch. The active branch is `combined-stack-feature-improvement`, unless the user selects another branch.
6. Name the full 40-character commit hash that is the top of that branch when the file is created (`Start commit`).
7. After all work specified in the document is completed, update the header of that document with the full 40-character `End commit` hash from `git rev-parse HEAD` (or write `End commit: no commit occurred` if no commit was made).
8. Read each hash from `git rev-parse HEAD` before you write it. Do not name a commit that does not exist.
9. Source code files keep their language-required names. Put the timestamp in the header comment of each new source file.
10. The granular commit rule still applies. Make one commit for one file creation or one file modification.
11. A result that does not name its remote, branch, `Start commit`, and `End commit` is not reproducible. Do not count it as evidence.

**Repository identity at this writing.** Remote `origin https://github.com/nithin12342/shelf-db.git`. Branch `combined-stack-feature-improvement`. Top commit `1aae55de9bbd3e75fdb2a63b26cff7de4b17669b` on 2026-11-22 at 09:02:56 +05:30.

---

## 3e. Architectural fallback removal (user instruction, 2026-12-23)

1. The all-or-nothing `HashMap` fallback inside `DenseMetadataIndex` (`sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs`) was deleted on 2026-12-23.
2. Agents must never reintroduce a `HashMap` fallback or any silent fallback from the core direct-address metadata architecture.
3. Keys above `MAX_DIRECT_SLOTS` must return an explicit `Err(...)` unless the user approves a new hybrid proof and design.
4. `DenseMetadataIndex::update` performs single-slot in-place updates matching `ArchitectureMetadataOptimality.lean`.
5. Every git commit that deletes such fallback code must include `architectural fallback removal` in the commit message.

---

## 4. The document set

Start with `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json` for the ordered database reading path and the excluded neural-network sections.
Read requirements before implementation records. Read the performance plan of record before performance changes.

`SKELETON.md` holds the source of truth for the code. These documents hold the analysis. Every
number in every one of them names a committed result file, or a derivation shown in full.

| Document | What it answers |
|---|---|
| `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json` | Ordered agent reading index, canonical sources, and excluded sections. |
| `docs/requirements/SheafDB_Next_Gen_Technical_Specification.md` | Restored database requirements. Neural-network sections are excluded. |
| `docs/bundles/Sheaf_Markdown_Documentation_Bundle (1)/Cellular_Sheaf_Complete_System_Architecture.md` | Mainly a neural-system proposal. Database storage and shared mathematics are background only. |
| `docs/requirements/SHELFDB_SCHEMA_DESIGN_AND_QUERY_PATTERNS.md` | Restored database schema and query guidance. Training sections are excluded. |
| `docs/design/ARCHITECTURAL_IMPROVEMENT_DISCUSSION_2026-10-27.md` | Database architecture decisions and historical context. |
| `docs/design/PERFORMANCE_FIX_PLAN_2026-10-22.md` | **The plan of record.** The eight nodes that remove the measured performance waste, with the order as a dependency. |
| `docs/reports/PERFORMANCE_WASTE_ANALYSIS.md` | Where the time goes, for both comparison tables, with the measured cause of each waste. |
| `docs/reports/CODE_CHANGES_AND_EXPECTED_GAINS.md` | The six code changes with their measured gains, their files and their gates. |
| `docs/reports/SEVEN_DATABASE_AREA_COMPARISON.md` | The shelf database against the seven, area by area, current and projected. |
| `docs/reports/RUNTIME_COMPARISON.md` | The existing seven-database comparison, with the correction on the setup column. |
| `docs/design/ADVERSARIAL_ANALYSIS.md` | The three adversarial attacks on the shelf architecture. |
| `docs/design/ARCHITECTURE_GAINS.md` | The improvement candidates and the timestamped analysis record. |
| `docs/design/SHELF_DATA_REPRESENTATION_REPORT.md` | The read and write cost of the shelf representation. |
| `docs/design/VON_NEUMANN_LIMITS.md` and `docs/design/VON_NEUMANN_LIMITS_STORAGE.md` | The 18 physical limits, measured against derived. |
| `docs/design/PROJECTION_THEORETICAL_MAXIMUM.md` | The earlier projection, superseded, kept as the record. |
| `docs/design/FIBER_LIFECYCLE_PLAN.md` | The fiber bundle lifecycle. Part C holds the performance-waste nodes. |
| `docs/archive/CONVERSATION_LOG_2026-10-21.md` and `docs/archive/CONVERSATION_LOG_2026-10-22.md` | The session records, with every correction filed. |
| `docs/reports/CODE_CHANGE_MAP.md` | Every change mapped to its files, its size and its state. |
| `docs/reports/TQL_APPLICATION_COMPARISON_2026-10-26.md` | The live application comparison, with the TQL text, the native equivalent, and the real number for each engine. |
| `docs/reports/KDB_TIMESERIES_COMPARISON_2026-10-27.md` | Kdb+ installation, license gate, and time-series comparison against ShelfDB and DuckDB. |
| `docs/reports/MANUAL_CLI_BENCHMARK_AND_FIVE_FAILURES_2026-10-27.md` | Native CLI manual execution benchmark across the five failure workloads and the 50 test cases. |
| `docs/reports/TEST_CASES_CONSOLIDATION_2026-10-28.md` | Complete consolidation and inventory of unit tests, E2E suites, and microbenchmarks. |
| `docs/reports/BENCHMARK_RESULTS_50_TEST_CASES_2026-10-28.md` | Native CLI fresh benchmark execution across 50 high-variance test cases and five problem workloads. |
| `docs/reports/CONTINUOUS_STREAMING_READ_WRITE_BENCHMARK_2026-10-28.md` | Continuous concurrent streaming read/write benchmark and incremental fiber build comparison across eight databases. |
| `docs/requirements/SHELFDB_WRITE_PATH_FUNDAMENTAL_ARCHITECTURE_AND_OPTIMIZATION.md` | Complete context injection and technical roadmap for external agents to optimize the ShelfDB write path. |
| `docs/design/MISSING_FEATURE_IMPLEMENTATION_PLAN_2026-11-15.md` | The 17-node plan for the open audit gaps, with the test gate for each node. |
| `results/CONSOLIDATED_FEATURE_INVENTORY_2026-11-22.md` | The derived feature count: 48 in scope, 30 implemented, 11 partial, 7 absent. |
| `docs/design/IMPLEMENTATION_PLAN_MISSING_FEATURES_2026-11-22_09-02-56.md` | The 16-node plan that closes the 18 open features from the inventory. |
| `docs/design/COMPLETE_EXECUTION_PLAN_2026-11-22_09-02-56.md` | The on-laptop run plan: compile, load a data set, run SQL, convert to TQL, optimize, and measure. |

**Two rules that came out of the sessions.**

1. Every row in a comparison table names its dataset, and every projected value names the
   measured floor it rests on.
2. A claim about a production code path comes from a measurement of that path. The 7.14x
   whole-file read waste was measured in an analysis tool, and the production reader was
   already section-scoped.

<!-- gortex:communities:start -->
## Community Skills

| Area | Description | Explore |
|------|-------------|---------|
| Crates Clone | 413 symbols | `analyze(operation:"communities", id:"community-32")` |
| Crates Len Aggregate | 387 symbols | `analyze(operation:"communities", id:"community-15")` |
| Crates Sheaf Native Kernelerror | 282 symbols | `analyze(operation:"communities", id:"community-95")` |
| Sheaf Codec Src 24 Dirs | 282 symbols | `analyze(operation:"communities", id:"community-46")` |
| Crates Push | 233 symbols | `analyze(operation:"communities", id:"community-156")` |
| Crates Sheaf Codec | 180 symbols | `analyze(operation:"communities", id:"community-33")` |
| Crates Collect | 172 symbols | `analyze(operation:"communities", id:"community-48")` |
| Crates Main Adversarial | 167 symbols | `analyze(operation:"communities", id:"community-41")` |
| E2e Realtime Bench 3 Dirs | 118 symbols | `analyze(operation:"communities", id:"community-239")` |
| Crates Tok | 117 symbols | `analyze(operation:"communities", id:"community-136")` |
| Crates Value | 116 symbols | `analyze(operation:"communities", id:"community-13")` |
| Crates Len Bottleneck Probe | 99 symbols | `analyze(operation:"communities", id:"community-159")` |
| Crates Main Hodge Bench | 99 symbols | `analyze(operation:"communities", id:"community-47")` |
| Crates Expr | 98 symbols | `analyze(operation:"communities", id:"community-12")` |
| Sheaf Vcs Src Add Edge | 93 symbols | `analyze(operation:"communities", id:"community-186")` |
| Crates Insert | 92 symbols | `analyze(operation:"communities", id:"community-147")` |
| Crates Token | 87 symbols | `analyze(operation:"communities", id:"community-23")` |
| Sheaf Storage Src Len | 87 symbols | `analyze(operation:"communities", id:"community-175")` |
| Crates New | 80 symbols | `analyze(operation:"communities", id:"community-18")` |
| Src Bin 6 Dirs | 80 symbols | `analyze(operation:"communities", id:"community-117")` |

<!-- gortex:communities:end -->
