# Operations, loader, and query quantification

Timestamp: 2026-12-20_16-20-00, local time 16:20:00 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `851cc08`.

## 1. Result

Yes. The operations exist. The dataset loading mechanism does not exist for
most database and dataset pairs. The benchmark queries exist in the repository.
Three full-data pairs have numbers. The rest cannot run until a loader maps each
operation to its target database and dataset.

## 2. Operations inventory

Table 1 answers this question: which operation lists exist and how many entries
each holds. Rows are inventories. Columns are the inventory, the count, and the
file.

| Inventory | Count | File |
|---|---:|---|
| Named engine-specific operations | 70 | `C:/Users/thela/Downloads/database_operations_master_reference.md` |
| Rows in the complete logical operations matrix | 24 | Same file |
| Transformations reviewed for ShelfDB | 89 | `docs/reports/SHELFDB_TRANSFORMATION_SUPPORT_2026-12-06_17-01-30.md` |
| Transformations supported at register | 31 | Same file, 17 native and 14 rewrite |
| Transformations still gap at register | 58 | `docs/reports/SHELFDB_TRANSFORMATION_GAPS_2026-12-06_17-01-30.md` |
| Gaps later closed | 9 | `docs/reports/SHELFDB_ARCHITECTURE_CORRECTIONS_2026-12-06_17-53-56.md` and task records |
| Gaps later moved to partial | 4 | Task records |
| Derived current gaps | 45 | Derived, not a refreshed register |
| Operation rows with both complexities stated | 32 | `docs/reports/COMPLEXITY_OPERATION_VERDICTS_2026-12-11_14-47-58.md` |
| Operation rows truncated in source | 57 | Same file |

## 3. Dataset loading state

Table 2 answers this question: which database and dataset pairs have a loading
path. Rows are pairs. Columns are the database, the data set, the loading path,
and the status.

| Database | Data set | Loading path | Status |
|---|---|---|---|
| SQLite | TPC-H SF1 full `lineitem.tbl` | Rust `full_tpch_driver` with `.import` | Measured |
| DuckDB | TPC-H SF1 full `lineitem.tbl` | Rust `full_duckdb_driver` with `read_csv` | Measured |
| PostgreSQL | TPC-H SF1 full `lineitem.tbl` | Rust `full_postgres_driver` with `COPY` in youki container | Measured |
| DuckDB | IMDb 1.900 GB | None | Unsupported |
| PostgreSQL | IMDb 1.900 GB and LDBC SNB | None | Unsupported |
| Redis | YCSB 0.17.0 full workload | None; Java and Maven absent | Unsupported |
| ScyllaDB | IMDb denormalized and YCSB | None | Unsupported |
| Neo4j | SNAP Facebook, LiveJournal, LDBC SNB | None | Unsupported |
| Kdb+ | Full synthetic tick series and IEEE fraud | None; token present | Unsupported |

## 4. Query inventory present

Table 3 answers this question: which benchmark query text is present in the
repository. Rows are corpora. Columns are the corpus, the count, and the path.

| Corpus | Count | Path |
|---|---:|---|
| Exact SQL statements | 24 | `artifacts/recursive-test/recursive test/SQL_CORPUS_2026-11-22_15-04-04.sql` |
| High-variance case names | 50 | `artifacts/recursive-test/recursive test/CASE_NAMES_2026-11-22_15-04-04.md` |
| TQL equivalent shapes | 25 | `docs/reports/TQL_EQUIVALENT_CORPUS_FOR_TRILATERAL_BENCHMARK_2026-11-29_16-09-39.md` |
| SQL and TQL and native text | consolidated | `artifacts/recursive-test/recursive test/TQL_AND_NATIVE_2026-11-22_15-04-04.txt` |
| SQL and TQL corpus | consolidated | `docs/reports/SQL_TQL_CORPUS_2026-11-22_11-53-08.md` |
| TQL gap corpus | consolidated | `docs/reports/TQL_GAP_CORPUS_2026-12-06_15-39-29.md` |
| Pair plans | 59 | `docs/benchmark-plans/BENCHMARK_PLANS_2026-11-28_14-38-34/` |

The 50 case names have no SQL text. The approved plans forbid inventing text
for them.

## 5. Measured full-data results

Table 4 answers this question: which full-data pairs have numbers. Rows are
opponents. Columns are the opponent, its specific strength, its best time, the
ShelfDB best time, and the row count. ShelfDB is the reference and is last.

| Opponent | Specific strength | Opponent time (milliseconds) | ShelfDB time (milliseconds) | Rows (count) |
|---|---|---:|---:|---:|
| SQLite | Embedded single-file scan | 1994.957 | 72.6 | 6,001,215 |
| DuckDB | Columnar analytical scan | 128 | 73.5 | 6,001,215 |
| PostgreSQL | Relational scan with ACID engine | 4626.062 | 107.3 | 6,001,215 |

## 6. Build order for the loader

1. Build one dataset registry that maps each operation to its data set and
   target database. Use one declarative file, not code literals.
2. Add one loader per database and data family. Reuse the three existing
   full-data drivers as adapters.
3. Load one database at a time with 2 CPUs and 4 GB.
4. Verify the loaded row count against a manifest before timing.
5. Run the exact query text from the corpus. Do not invent text.
6. Run the matching ShelfDB TQL operation on the same data.
7. Write evidence JSON with remote, branch, commit, start and end times, and
   the native or fallback source.
8. Report the margin from measured times only.

## 7. Warnings and cautions

- **CAUTION:** The 45 current gaps are derived from task records. Refresh the
  register before reporting them as a new count.
- **CAUTION:** The measured times compare different scopes. Do not call the
  ratio a like-for-like engine result.
- **NOTE:** This document does not run a benchmark.
