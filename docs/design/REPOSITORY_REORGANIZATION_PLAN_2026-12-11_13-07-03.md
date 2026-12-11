# Repository reorganization plan

Timestamp: 2026-12-11_13-07-03 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `4c36346b4cda7e096408b5ec02262cf8f07545f5`.

## 1. Goal

Give the repository a production-grade folder structure. Move the HTML code into one dedicated folder. Explain the HTML cause in the final report. Keep the Rust workspace buildable and keep every test green.

## 2. Findings from the current tree

| Finding | Evidence |
|---|---|
| Two tracked HTML files sit at the repository root | `git ls-tree -r --name-only main` and the same command on `combined-stack-feature-improvement` both return `docs/html/architecture_storage_structure.html` and the Gemini conversation export `.html` |
| The two branches hold the same two HTML blobs | `git rev-parse main:docs/html/architecture_storage_structure.html` and `git rev-parse combined-stack-feature-improvement:docs/html/architecture_storage_structure.html` both return `34bc5647d96d1916aae5e0a6d4b73ff4a91f868b` |
| A 3.1 MB transcript embeds HTML source blocks | `docs/archive/Implement_combined_stack_feature_2026-11-15_19-20.md` holds 74 `<file_content>` blocks, three of them from the HTML visualizer |
| The root holds 121 tracked entries | `git ls-tree --name-only HEAD` excluding folders |
| GitHub shows source, not a rendered page | No GitHub Pages workflow exists. GitHub serves `.html` as text in the file view. |

## 3. Target tree

```text
shelf-db/
  AGENTS.md                    source of truth for agent rules
  SKELETON.md                  source of truth for code
  SPEC.md                      database specification
  ARCHITECTURE.md              architecture index
  README.md                    entry point, created by this plan
  Dockerfile, .dockerignore, .env.example, .gitignore, LICENSE
  FEATURE_DOCUMENT_CHRONOLOGY/ index path fixed by the global instruction
  sheaf-db/                    Rust workspace, source and tests
  results/                     measured benchmark output
  tools_work/                  local benchmark tooling
  docs/
    html/                      all HTML visualizers and exports
    requirements/              requirements and schemas
    design/                    architecture notes and plans
    reports/                   results, comparisons, and status reports
    archive/                   transcripts and conversation logs
    bundles/                   restored document bundle
    benchmark-plans/           benchmark plan set
    hardware-probe/            hardware measurements
  scripts/
    benchmark/                 benchmark drivers
    maintenance/               distribution and support scripts
  artifacts/
    images/                    generated images
    notes/                     loose text notes
    recursive-test/            historical recursive test material
```

## 4. Bounded contexts, aggregates, and invariants

| Context | Aggregate | Invariant |
|---|---|---|
| Source code | `sheaf-db/` | The Cargo workspace and every relative path inside it stay unchanged |
| Source of truth | `AGENTS.md`, `SKELETON.md`, `SPEC.md`, `ARCHITECTURE.md`, chronology index | These keep their root paths so the global instruction and traceability chain stay valid |
| Documentation | `docs/**` | Every moved document keeps its filename and its full content |
| HTML assets | `docs/html/` | No HTML file remains at the repository root |
| Scripts | `scripts/**` | Python and PowerShell drivers keep their filenames and their embedded paths |
| Evidence | `results/`, `artifacts/**` | Measured output keeps its byte content |

## 5. Nodes and gates

| Node | Work | Gate |
|---|---|---|
| R01 | Write this plan and the target tree | File exists before any move |
| R02 | Create the folder tree | Every top-level folder maps to one context |
| R03 | Move both HTML files and the three embedded HTML blocks into `docs/html/` | No tracked HTML remains at root |
| R04 | Move markdown documents into the `docs/` groups | Every filename is present exactly once |
| R05 | Move scripts and artifacts into `scripts/` and `artifacts/` | Script runs still resolve from the workspace root |
| R06 | Update `AGENTS.md`, `SKELETON.md`, chronology paths, and add `README.md` | No path points to the old root location |
| R07 | Run `cargo test --workspace` and `cargo build --workspace` | Both commands pass |
| R08 | Commit one file per commit and push once | One push, branch in sync with origin |

## 6. Exclusions

1. `ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/` stays excluded from every scan and every move.
2. The pre-existing uncommitted deletions under `FEATURE_DOCUMENT_CHRONOLOGY/` stay untouched.
3. Untracked IDE folders stay at the root. They are local configuration, not repository content.
4. `results/` and `tools_work/` stay at the root. Benchmark scripts use those paths.

## 7. Verification commands

| Command | Expected |
|---|---|
| `git ls-files '*.html'` | Every path starts with `docs/html/` |
| `cargo test --workspace` | 0 failed |
| `cargo build --workspace` | exit 0 |
| `git status -sb` | branch in sync with `origin/combined-stack-feature-improvement` |
