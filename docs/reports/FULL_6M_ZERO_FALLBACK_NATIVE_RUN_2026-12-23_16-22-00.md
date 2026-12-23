# Full 6,001,215-Row Zero-Fallback Native Release Run Report

Timestamp: 2026-12-23_16-22-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `5fd5f4f4e5c0d50cecfd08533715a1fa07888e62`.
End commit: recorded by commit of this file (`git log -n 1` on this path).

## 1. Result

Built `shelfdb_all.exe` in `--release` mode with all three native tiers linked (`C++23` via `g++` + `-lstdc++`, `Zig 0.17.0`, `C11` via `gcc`) and **zero fallback** (`fallback_activated: false`).
Ran the complete **6,001,215-row** TPC-H SF1 `lineitem.tbl` (718.94 MB, no downscaling) into a single BCSF custom-format segment, verified cell-by-cell compatibility, and passed every query and kernel check with exit code 0.

## 2. Build configuration

```text
Toolchain:   stable-x86_64-pc-windows-gnu
Profile:     --release (LTO, codegen-units = 1)
SHEAF_KERNEL_CXX = g++
SHEAF_WAL_CC     = gcc
RUSTFLAGS        = -C link-arg=-lstdc++
SHEAF_NATIVE_DISABLE = UNSET (zero fallback)
Build exit code: 0 (2m 43s)
```

## 3. Observed results

Table 1 answers this question: did every command pass with zero fallback?
Rows are commands. Columns are the command, key observed output, exit code, and status.

| Command | Key observed output | Exit code (num) | Status |
|---|---|---:|---|
| `shelfdb_all native` | `fallback_activated=false`, `kernel_linked=true`, `spectral_source="cpp23"`, `storage_linked=true`, `wal_linked=true` | 0 | Pass |
| `shelfdb_all meta` | `direct_only=true`, `resolved=100`, `rows=100`, `slots=101` | 0 | Pass |
| `shelfdb_all tpch-full` (6,001,215 rows) | `full_row_compatible=true`, `load_ns=1394418800`, scan times `8.69 ms` / `8.57 ms` / `8.55 ms`, `difference=3.12` (tol `218102.22`), `kernel_cells=6001215`, `tql_syntax_valid=true`, `plan_phases=13` | 0 | Pass |
| `shelfdb_all complexity` (220 ops) | `operations=220`, `verified=220`, `total_ns=230287700` (`1.05 ms/op`), `scan_scaling_ratio=12.17` | 0 | Pass |
| `shelfdb_all dist` | `aggregate_matches=true` (`100` rows, `470564.0`), `quorum_intersects=true`, `hlc_monotonic=true`, `two_phase_abort_has_no_partial_write=true` | 0 | Pass |
| `shelfdb_all seq` | `storage_to_ram_bytes=68874`; blocked physical tiers reported explicitly | 0 | Pass |

## 4. Cleanup

Temporary release `shelfdb_all.exe` copies under `sheaf-db/target/release/` were removed after verification.
