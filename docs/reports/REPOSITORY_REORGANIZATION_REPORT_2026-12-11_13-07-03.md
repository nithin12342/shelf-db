# Repository reorganization and HTML cause report

Timestamp: 2026-12-11_13-07-03 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `4c36346b4cda7e096408b5ec02262cf8f07545f5`.
Top commit at writing: `eeac950e31935259ca4b2dd9f6687f4d3f1ee2dc`.

## 1. Answer

The repository now has a production-grade folder structure. All HTML code sits under `docs/html/`. No HTML file remains at the root of the active branch.

The HTML appeared in GitHub because two HTML files were committed at the root of `main`. The branch `combined-stack-feature-improvement` inherited them. GitHub serves `.html` as source text, so the file view shows the markup. A third file, a 3.1 MB transcript, pasted three HTML source blocks into Markdown. GitHub rendered those blocks as code.

The HTML is not backend code. It is a static architecture visualizer and two saved conversation exports from design sessions.

## 2. Table 1, why HTML appeared in GitHub

Each row is one cause. The columns name the artifact, its size, and the reason GitHub showed it.

| Artifact | Size (bytes) | Cause |
|---|---:|---|
| `docs/html/architecture_storage_structure.html` | 64,656 | Committed at the root of `main` on 2026-10-26. GitHub lists and serves it as source. |
| Gemini conversation HTML export | 5,716,893 | Saved chat export committed at the root. Its size dominated the root listing. |
| `docs/archive/Implement_combined_stack_feature_2026-11-15_19-20.md` | 3,115,435 | Agent transcript with 74 `<file_content>` blocks. Three blocks held HTML source. GitHub renders them as code. |

The two HTML blobs are identical on `main` and `combined-stack-feature-improvement`. `git rev-parse main:docs/html/architecture_storage_structure.html` and `git rev-parse combined-stack-feature-improvement:docs/html/architecture_storage_structure.html` both return `34bc5647d96d1916aae5e0a6d4b73ff4a91f868b`. The combined branch did not add the files. It inherited them from `main`.

There is no GitHub Pages workflow in the repository. GitHub therefore does not render the HTML as a page. It displays the text of the file.

## 3. Table 2, why a backend project held HTML

Each row is one artifact and its real role.

| Artifact | Actual role | Runtime role |
|---|---|---|
| `docs/html/architecture_storage_structure.html` | Static storage architecture visualizer with inline CSS, SVG, and JavaScript | None |
| Gemini HTML export | Saved discussion about seven database paradigms | None |
| Three embedded HTML blocks | Copied source excerpts inside a transcript | None |

No Rust crate reads these files. No server route serves them. No build step consumes them. They were documentation artifacts placed at the root because an earlier session wrote generated output into the working directory and committed the whole directory.

## 4. Table 3, new folder layout

Each row is one top-level folder and its responsibility.

| Folder | Responsibility |
|---|---|
| `sheaf-db/` | Rust workspace, source, binaries, tests, proofs |
| `docs/html/` | All HTML visualizers and exports |
| `docs/requirements/` | Database requirements and schema notes |
| `docs/design/` | Architecture notes and plans |
| `docs/reports/` | Measurements, comparisons, and reports |
| `docs/archive/` | Transcripts and conversation logs |
| `docs/bundles/` | Restored document bundle |
| `docs/benchmark-plans/` | Benchmark plans |
| `docs/hardware-probe/` | Hardware measurements |
| `FEATURE_DOCUMENT_CHRONOLOGY/` | Document index, path fixed by the global instruction |
| `scripts/benchmark/` | Benchmark drivers |
| `scripts/maintenance/` | Distribution and support scripts |
| `results/` | Measured benchmark output |
| `artifacts/` | Images, notes, and historical test material |
| `tools_work/` | Local tooling, ignored by Git |

`AGENTS.md`, `SKELETON.md`, `SPEC.md`, `ARCHITECTURE.md`, and the new `README.md` stay at the root. They are the source of truth and the entry point.

## 5. Changes made

1. Moved both tracked HTML files into `docs/html/`. The Gemini export got an ASCII file name.
2. Extracted three HTML source blocks from the transcript into `docs/html/`. The transcript now holds pointer lines. Its size fell from 3,115,435 bytes to 3,113,404 bytes.
3. Moved 106 tracked root entries into the folder tree. Every filename and every byte of content stayed the same. Git records each move as a rename.
4. Updated the path references in `AGENTS.md`, `SKELETON.md`, and `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json`.
5. Added `README.md` as the production entry point.
6. Moved the reorganization plan into `docs/design/`.

## 6. Table 4, verification evidence

Each row is one command and its result.

| Command | Result |
|---|---|
| `git ls-files '*.html'` | 5 paths, all under `docs/html/` |
| `git ls-tree --name-only HEAD` | 0 HTML files at the root |
| `cargo build --workspace` | no error |
| `cargo test --workspace` | 0 failed |
| Path check on four source-of-truth files | 0 stale old root paths |
| `FEATURE_DOCUMENT_CHRONOLOGY/chronology.json` parse | 5 groups, valid JSON |
| Commits from base to top | 117, one file per commit |
| Push | once, after all commits |

## 7. Follow-up, HTML de-tracking and documentation paths

After this report was written, the user asked to stop tracking the HTML assets. The work added these changes.

| Change | Result |
|---|---|
| `git rm --cached` on every tracked `.html` file | 5 files removed from the index, all kept on disk in `docs/html/` |
| `.gitignore` rule `*.html` | GitHub no longer classifies the repository as HTML |
| `docs/html/README.md` | Folder stays in Git and names the local files |
| Documentation path update | 153 files, 2,482 old root references replaced |
| Stale reference check | 1 reference, the local filename in `docs/html/README.md`, which is intentional |
| Double-prefix check | 0 |
| `cargo build --workspace` | no error |
| `cargo test --workspace` | 0 failed |

## 8. Warnings and notes

- **CAUTION:** The `main` branch still has the old layout. A pull request carries this work to `main`.
- **NOTE:** The 5.7 MB Gemini HTML export stays on disk and is no longer tracked.
- **NOTE:** The pre-existing uncommitted chronology deletions and untracked IDE folders were not staged.
- **NOTE:** Historical transcripts still describe their original source locations. The source-of-truth files point to the new layout.
- **NOTE:** The Gortex graph was built from the old paths. Reindex before using graph navigation on the moved documents.
