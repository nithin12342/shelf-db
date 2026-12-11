# ShelfDB

Timestamp: 2026-12-11_13-07-03 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `4c36346b4cda7e096408b5ec02262cf8f07545f5`.

ShelfDB is a database project. The Topological Query Language (TQL) is the only query language. The production code lives in the Rust workspace at `sheaf-db/`.

## 1. Folder layout

Each row names one folder and its responsibility.

| Folder | Responsibility |
|---|---|
| `sheaf-db/` | Rust workspace. Crates, binaries, tests, and proof sources. |
| `docs/html/` | Static HTML visualizers and conversation exports. No runtime code. |
| `docs/requirements/` | Database requirements and schema notes. |
| `docs/design/` | Architecture notes, plans, and analysis. |
| `docs/reports/` | Measurements, comparisons, and status reports. |
| `docs/archive/` | Historical transcripts and conversation logs. |
| `docs/bundles/` | Restored document bundle. |
| `docs/benchmark-plans/` | Benchmark plans. |
| `docs/hardware-probe/` | Hardware measurements. |
| `FEATURE_DOCUMENT_CHRONOLOGY/` | Ordered document index. Its path is fixed by the global instruction. |
| `scripts/benchmark/` | Benchmark drivers. |
| `scripts/maintenance/` | Distribution and support scripts. |
| `results/` | Measured benchmark output. |
| `artifacts/` | Images, notes, and historical test material. |
| `tools_work/` | Local tooling. Git ignores this folder. |

`AGENTS.md`, `SKELETON.md`, `SPEC.md`, and `ARCHITECTURE.md` stay at the root. They are the source of truth for rules, code structure, requirements, and architecture.

## 2. Commands

Run these commands from `sheaf-db/` for the Rust workspace.

| Command | Purpose |
|---|---|
| `cargo build --workspace` | Build every Rust crate. |
| `cargo test --workspace` | Run every Rust test. |
| `cargo run -p sheaf-app -- tql-file <program>` | Run one TQL program. |

## 3. HTML assets

HTML files live in `docs/html/` for local viewing only. Git does not track `*.html`. The root `.gitignore` carries that rule. GitHub therefore does not classify this database repository as an HTML project.

The two earlier root files were design artifacts. The storage visualizer is a static page with inline CSS, SVG, and JavaScript. The Gemini file is a saved conversation. Neither file is served by a database process. A 3.1 MB transcript had also pasted three HTML source blocks into Markdown. Those blocks were extracted. The transcript now holds pointer lines.

`docs/html/README.md` names the local files and explains the rule.

## 4. Document order

Start at `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json`. Read requirements before implementation records. Read the performance plan of record before performance changes.

## 5. Warnings and notes

- **WARNING:** Do not read, search, or copy `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/`. It is outside the database scope.
- **NOTE:** This is a database project. Neural-network creation and training are out of scope.
- **NOTE:** Historical transcripts describe original source locations. Use this layout for current paths.
