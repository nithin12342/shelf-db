# Dataset Compression and Build Bloat Audit

Timestamp: 2026-12-12_19-56-03, local time 19:56:03 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at task start: `40ff61d9bf7fdaa98d15cf1f21971c9735ea4a5d`.
Top commit after this report: `92402cea402d6ab934c17e439c8c5f6d1402f2fa`.

## 1. Result

The Rust Arrow and Parquet converter wrote 121 Parquet files from 121 tabular sources.
All 121 files passed an independent Parquet read-back check.
The converter uses ZSTD level 7 and row groups of 250,000 rows.
No Python Parquet binding was used for conversion.
No file was deleted during this task.

## 2. Source inventory before modification

Table 1. Each row is one source archive or dataset folder. Size is on disk before conversion.

| Path | Format | Size (MB) | Treatment |
|---|---|---:|---|
| `shelf_db_all_datasets.zip` | ZIP archive | 3,408.5 | Extracted, converted, original staged |
| `attached_datasets_full_2026-11-29_18-43-00/` | GZ, TBL, nested ZIP | 275.8 | Copied, converted, original staged |
| `attached_bundle_review_2026-11-28_14-19-54/` | Documentation and tool archives | not measured | Left in place. No dataset table inside. |
| `d_complete_2026-12-10_155403.zip` | ZIP of Lean proofs and logs | 14.8 | Left in place. Not a dataset. |
| `Sheaf_Markdown_Documentation_Bundle (1).zip` | ZIP of documentation | under 0.1 | Left in place. Not a dataset. |

The main archive contains 20 data files, 6 nested tool archives, and one README.
The attached folder contains 4 files.
The nested LDBC archive holds 90 tabular CSV files.
The nested BenchBase archive holds 8 TPC-H scale 0.01 tables.
The other nested archives hold benchmark results, SQL queries, and tool source.

## 3. Conversion method

The converter is a standalone Rust crate at `tools/dataset_compression/`.
It uses `arrow` 60.2.0 and `parquet` 60.2.0 with the `zstd` feature.
It uses the `csv` crate for quoted text and hand-written readers for TBL and edge lists.
It builds Arrow arrays with `Int64Builder`, `Float64Builder`, and `StringBuilder`.
It writes each 250,000-row batch as one Parquet row group.
It sets every Arrow field nullable to preserve null semantics.

Build command:

```text
cargo +stable-x86_64-pc-windows-gnu build --release --manifest-path tools/dataset_compression/Cargo.toml
```

Conversion command:

```text
tools\dataset_compression\target\release\dataset_compression.exe --raw _old_dataset_copies_manual_review/extracted_raw --out datasets_parquet --manifest datasets_parquet/conversion_manifest_2026-12-12_19-56-03.json
```

The MSVC linker is absent on this machine.
The GNU Rust toolchain 1.100.1 supplies the linker through MinGW-w64.
This is a toolchain choice, not a data fallback.

## 4. Before and after sizes

Table 2. Each row is one dataset family. Original size is the sum of extracted source file bytes.
Parquet size is the sum of written file bytes. Ratio is original size divided by Parquet size.

| Family | Files | Original size (MB) | Parquet size (MB) | Ratio | Rows | Verification |
|---|---:|---:|---:|---:|---:|---|
| benchbase_tpch_sf0_01 | 8 | 10.1 | 2.3 | 4.39x | 86,805 | pass |
| graph | 2 | 247.8 | 189.1 | 1.31x | 69,082,007 | pass |
| ieee_fraud | 5 | 1,292.2 | 104.6 | 12.35x | 1,890,062 | pass |
| imdb | 7 | 1,918.0 | 1,403.9 | 1.37x | 217,329,337 | pass |
| ldbc | 90 | 14.0 | 3.7 | 3.78x | 294,400 | pass |
| tpch_sf1 | 9 | 919.3 | 195.4 | 4.70x | 7,406,598 | pass |
| Total | 121 | 4,401.4 | 1,899.1 | 2.32x | 296,089,209 | pass |

The two original archives hold 3,684.3 MB.
The Parquet files hold 1,899.1 MB.
The archive-to-Parquet ratio is 1.94x.
The raw-file-to-Parquet ratio is 2.32x.

## 5. Integrity evidence

The converter compares its own written row count with the parsed source row count for every file.
The independent verifier then opens each Parquet file from disk with `SerializedFileReader`.

Verification command:

```text
tools\dataset_compression\target\release\verify_parquet.exe --out datasets_parquet --manifest datasets_parquet/conversion_manifest_2026-12-12_19-56-03.json --report datasets_parquet/verification_report_2026-12-12_19-56-03.json
```

Verification output:

```text
Parquet read-back: checked=121 passed=121 failed=0 rows=296089209
```

The manifest is `datasets_parquet/conversion_manifest_2026-12-12_19-56-03.json`.
The verification report is `datasets_parquet/verification_report_2026-12-12_19-56-03.json`.
The full run log is `conversion_run_2026-12-12_19-56-03.log`.

Five files hold parse warnings.
Four LDBC update-stream tables have ragged rows of 6 to 17 fields.
The converter pads short rows with nulls and records 5,621 warnings for each table.
The IMDB `title.basics` table holds 58 malformed source rows.
The converter records 58 warnings and sets the failed numeric fields to null.
All five tables still match their source row counts exactly.

## 6. Staging and Git safety

The `.gitignore` file now excludes `datasets_parquet/` and `_old_dataset_copies_manual_review/`.
It also excludes `*.parquet`, `*.jsonl`, `*.sqlite`, `*.sqlite3`, and `*.db`.
No dataset file entered the Git index.

Table 3. Each row is a staging folder. Originals stay in place for manual review.

| Folder | Size (MB) | Files | Contents |
|---|---:|---:|---|
| `_old_dataset_copies_manual_review/original_archives/` | 3,408.5 | 1 | Original main ZIP |
| `_old_dataset_copies_manual_review/raw_extracted_originals/` | 275.8 | 4 | Original attached folder |
| `_old_dataset_copies_manual_review/extracted_raw/` | 5,630.5 | 1,648 | Working extraction copy |
| `datasets_parquet/unconverted_assets/` | 1,042.2 | 9 | Unmodified non-tabular assets |

The `cargo init` command created a nested Git folder inside the crate.
That folder was moved into `_old_dataset_copies_manual_review/cargo_init_nested_git_2026-12-12_19-56-03`.
No deletion was used.

## 7. Build size breakdown

Table 4. Each row is one build area. Size is the sum of file bytes on disk.

| Area | Size (MB) | Files | Note |
|---|---:|---:|---|
| `sheaf-db/target/` | 22,318.4 | 83,777 | Largest single area |
| `sheaf-db/target/debug/` | 21,890.6 | 82,482 | Default dev profile |
| `sheaf-db/target/debug/deps/` | 12,060.9 | 5,777 | Duplicate hashed artifacts |
| `sheaf-db/target/debug/incremental/` | 8,989.3 | 69,243 | 1,389 incremental units |
| `sheaf-db/target/debug/build/` | 230.4 | 478 | Build script output |
| `sheaf-db/target/release/` | 403.4 | 1,261 | LTO and one codegen unit |
| `sheaf-db/proofs/.lake/` | 7,853.7 | 152,248 | First Mathlib tree |
| `sheaf-db/proofs/.lake/build/` | 137.2 | 89 | Local proof objects |
| `sheaf-db/proofs/.lake/packages/` | 7,714.7 | 152,150 | Fetched and built Mathlib |
| `sheaf-db/proofs/.lake/packages/mathlib/` | 7,306.0 | 142,491 | Mathlib source and objects |
| `sheaf-db/proofs/after-code-lean-verification/.lake/` | 5,294.0 | 110,395 | Second Mathlib tree |
| `.git/` | 943.5 | 176 | Git history |
| `.git/objects/pack/` | 941.5 | 18 | Packed history |

Table 5. Each row is one artifact extension inside `sheaf-db/target/debug/deps/`.

| Extension | Files | Size (MB) |
|---|---:|---:|
| `.pdb` | 603 | 8,620.3 |
| `.rlib` | 265 | 1,928.5 |
| `.exe` | 588 | 874.4 |
| `.rmeta` | 1,033 | 430.8 |
| `.o` | 1,588 | 176.6 |
| `.dll` | 14 | 26.1 |
| `.d` | 1,639 | 3.6 |

## 8. Root causes of build bloat

1. The workspace has no `[profile.dev]` section.
   Cargo therefore uses `debug = 2` and `incremental = true` for every dev build.
   That produces 603 PDB files that hold 8,620.3 MB.
   It also produces 1,389 incremental units that hold 8,989.3 MB.
2. The workspace declares 17 member crates.
   Many crates build a library, a binary, and benchmark binaries.
   The artifact groups with the most files are `sheaf_app` with 131 files and 902.2 MB,
   `libsheaf_app` with 72 files and 732.0 MB, and `flight` with 37 files and 546.3 MB.
   Repeated builds with changed feature sets leave several hashes for the same crate name.
3. The Arrow, Flight, and DataFusion dependency set is large.
   `libsqlparser` alone holds one 101.3 MB rlib.
   `libarrow_cast` holds one 70.2 MB rlib.
4. The Lean side holds two separate Mathlib trees.
   `sheaf-db/proofs/.lake/packages/mathlib` holds 7,306.0 MB and 142,491 files.
   `sheaf-db/proofs/after-code-lean-verification/.lake` holds 5,294.0 MB and 110,395 files.
   The first tree holds 9,165 `.olean` files that total 1,886.4 MB.
   Large single binaries include `emitRules.exe` at 132.2 MB,
   mathlib `cache.exe` at 119.0 MB, and a second `cache.exe` at 107.7 MB.
5. Git history holds 941.5 MB in 18 pack files.

## 9. Manual optimization commands

The commands in this section are for manual execution only.
I did not run them.
Each reclaim value is an estimate from the measured size in Table 4 or Table 5.

### 9.1 Move the Rust build cache outside OneDrive

```powershell
New-Item -ItemType Directory -Force C:\cargo-target\shelf-db
$env:CARGO_TARGET_DIR = 'C:\cargo-target\shelf-db'
Move-Item -LiteralPath .\sheaf-db\target -Destination C:\cargo-target\shelf-db\target_moved_2026-12-12_19-56-03
```

The move removes 22,318.4 MB from the OneDrive tree.
It does not delete the build cache.

### 9.2 Tune the dev profile

Add these lines to `sheaf-db/Cargo.toml`.

```toml
[profile.dev]
debug = "line-tables-only"
incremental = true
split-debuginfo = "off"
```

`line-tables-only` keeps stack traces and drops most type metadata.
`split-debuginfo = "off"` stops separate PDB generation on the MSVC target.
Use `split-debuginfo = "unpacked"` on the Windows GNU target instead.
The size gain is an estimate. A fresh dev build must measure it.

### 9.3 Remove stale Rust artifacts after review

```powershell
Remove-Item -LiteralPath .\sheaf-db\target\debug\incremental -Recurse -Force
Get-ChildItem .\sheaf-db\target\debug\deps -Filter *.pdb -File | Remove-Item -Force
```

The first command reclaims 8,989.3 MB.
The second command reclaims 8,620.3 MB.
Both commands force a full rebuild of the dev profile.

### 9.4 Reduce Lean duplication

```powershell
 lake exe cache get
```

Run that command inside `sheaf-db/proofs/` to fetch prebuilt Mathlib objects.
It avoids a local Mathlib rebuild.

```powershell
Remove-Item -LiteralPath .\sheaf-db\proofs\after-code-lean-verification\.lake -Recurse -Force
```

That command reclaims 5,294.0 MB after the verification results are archived.
Check that no running Lean process uses that tree first.

### 9.5 Repack Git history

```powershell
git gc --aggressive --prune=now
```

The reclaim amount is not measured.
Run this when no Git process and no OneDrive sync is active.

## 10. Warnings and cautions

- The zero-deletion rule was honored. I used only `New-Item`, `Copy-Item`, `Move-Item`, and Parquet writes.
- The new folders raise disk use by about 12.3 GB until the user deletes the staged originals.
- `.gitignore` does not stop OneDrive sync. The user must exclude both new folders in OneDrive settings.
- The staged originals are the only retained copies of the raw source files.
- The converter reports parse warnings instead of hiding them.
- No TQL query ran. No TQL optimizer cost was used.
