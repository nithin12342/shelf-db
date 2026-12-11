# HTML assets, local only

Timestamp: 2026-12-11_13-07-03 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `82482ef304c27c9833a280e8bc0ab994d86ec997`.

This folder holds HTML artifacts for local viewing only. Git does not track `*.html`. The root `.gitignore` carries the rule.

| File | Role |
|---|---|
| `architecture_storage_structure.html` | Static storage architecture visualizer. |
| `gemini_database_paradigms_conversation_2026-10-08.html` | Saved conversation export. |
| `architecture_storage_structure_lines_*.html` | HTML source excerpts extracted from an archived transcript. |

No Rust crate reads these files. No server route serves them. No build step uses them. They stayed in the working tree because they document design discussions. They must not decide how GitHub classifies this repository.

To view the visualizer, open `docs/html/architecture_storage_structure.html` in a local browser. To restore tracking, remove the `*.html` rule from `.gitignore` and state the reason in the commit message.
