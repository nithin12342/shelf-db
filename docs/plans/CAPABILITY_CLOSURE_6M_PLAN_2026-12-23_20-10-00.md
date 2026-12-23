# Capability Closure and Full 6M Verification Plan

Timestamp: 2026-12-23_20-10-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `dcfefe4ee66b2fb842750f5059589dd4a834685c`.
End commit: `31d447b30d73f2c70e386e019287bbbd933a3239`.

## 1. Objective

Implement Priority 1 (`MetadataCommitHook` bridge in `sheaf-engine`), Priority 3 (`ROLLUP`, `CUBE`, `MATCH_RECOGNIZE` in `sheaf-query/src/ops/analytics.rs`), and Priority 4 (`full-6m-verify` subcommand in `shelfdb_all`).
Delete old `shelfdb_all.exe` copies, build a fresh zero-fallback native `--release` binary (`C++23`, `Zig 0.17.0`, `C11`), execute all checks over the full **6,001,215-row** `lineitem.tbl` (no downscaling), verify every result against an independent oracle, then delete the temporary binary and temporary loaded data while leaving `bench_deps/tpch_sf1_full/lineitem.tbl` and `datasets_parquet/` untouched.

## 2. File plan (every file <= 500 lines)

1. `sheaf-db/crates/sheaf-engine/src/transaction/metadata_hook.rs` (new): `MetadataCommitHook` trait and `TxnManager::commit_with_hook`.
2. `sheaf-db/crates/sheaf-engine/src/transaction/mod.rs` (edit): expose `pub mod metadata_hook;`.
3. `sheaf-db/crates/sheaf-query/src/ops/analytics.rs` (new): `rollup_2d`, `cube_2d`, `match_recognize_rising` with unit tests.
4. `sheaf-db/crates/sheaf-query/src/ops/mod.rs` (edit): expose `pub mod analytics;`.
5. `sheaf-db/crates/sheaf-app/src/bin/shelfdb_all/full_6m_verify_cmd.rs` (new): full 6,001,215-row load, analytics (`SUM`, `MIN`, `MAX`, `AVG`, `COUNT`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`, `ROLLUP`, `CUBE`, `MATCH_RECOGNIZE`), in-place mutation, `TxnManager` abort/rollback, and `sheaf-vcs` chronological snapshot + checkout verification.
6. `sheaf-db/crates/sheaf-app/src/bin/shelfdb_all.rs` (edit): dispatch `full-6m-verify`.
