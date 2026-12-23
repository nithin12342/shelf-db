# Conversation Record: Architectural Fallback Removal

Timestamp: 2026-12-23_14-31-00 +05:30.
Agentic IDE: `AntiGravity`.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Commit before start: `77a1a6063a654033deff2203ceb5c22ce6a65578`.

## Objective

Delete the all-or-nothing `HashMap` architectural fallback from `DenseMetadataIndex`, return an explicit error for keys above `MAX_DIRECT_SLOTS`, add single-slot in-place `update()`, update callers and tests, instruct `AGENTS.md` and `C:\Users\thela\context.md` to never reintroduce such fallback, and create granular commits marked `architectural fallback removal`.

## Modified files

| File path | Action | Objective |
|---|---|---|
| `sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs` | Modified | Deleted `HashMap` fallback fields/methods, made `from_arena` return `Result<Self, String>`, added in-place `update()` |
| `sheaf-db/crates/sheaf-app/src/bin/shelfdb_all/meta.rs` | Modified | Propagated `Result` from `from_arena`, replaced `"fallback_used"` with `"direct_only": true` |
| `sheaf-db/crates/sheaf-app/tests/t_checklist_direct_metadata.rs` | Modified | Replaced fallback test with out-of-bound rejection test and added single-slot `update()` test |
| `sheaf-db/crates/sheaf-app/tests/t_architecture_scaling_proof.rs` | Modified | Unwrapped `Result` from `DenseMetadataIndex::from_arena` |
| `sheaf-db/crates/sheaf-app/tests/t_installed_binary.rs` | Modified | Replaced `fallback_used == false` assertion with `direct_only == true` |
| `AGENTS.md` | Modified | Added section 3e forbidding reintroduction of the removed `HashMap` fallback |
| `C:\Users\thela\context.md` | Modified | Added Session 26 memory entry recording the architectural fallback removal |

## Verification evidence

- Command: `SHEAF_NATIVE_DISABLE=1 cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_direct_metadata -- --nocapture`
- Output: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.69s` (`TEST_EXIT=0`).
- Measured ratio on 100 real frozen customer keys: `DIRECT_METADATA binary_ns=1527474900 direct_ns=164625400 ratio=9.278 slots=101`.
- Note: `SHEAF_NATIVE_DISABLE=1` was required because `link.exe` (MSVC) is absent on this host; the GNU toolchain compiled the safe Rust path cleanly.
