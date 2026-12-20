# Data Import and Full Verification Plan

Timestamp: 2026-12-20_22-06-48 (2026-12-20 22:06:48 +05:30)
Remote: origin https://github.com/nithin12342/shelf-db.git
Branch: combined-stack-feature-improvement
Base commit: 762cf69e4dac37aaffa14c9e0ffd193940d0890d
Status: plan only. No source file changed. Waiting for user confirmation to execute.
Excluded archive: ARCHIVED_NEURAL_NETWORK_DOCUMENTATION/ was not read, searched, or indexed.

## 1. Result

This plan imports two real datasets with production TQL schemas, runs every operation, capability, direct check, mapped feature, inventory feature, and transformation gap against the imported data, and marks a row PASS only when the production function returns the expected result. Every absent capability gets an explicit UNSUPPORTED status with a named cause.

Definition of done: every case in the case ledger has one terminal status. The terminal statuses are PASS, UNSUPPORTED, or BLOCKED. A row without a command, input hash, expected value, actual value, and top commit is not complete.

## 2. Feature numbering rule

Two numbering schemes exist. The plan uses these prefixes on every row to prevent confusion.

1. `M-F01` to `M-F31` are the 31 missing features from `MISSING_FEATURES_FILE_MAPPING_2026-12-20_19-53-08.md`.
2. `I-F-01` to `I-F-48` are the 48 database features from `results/CONSOLIDATED_FEATURE_INVENTORY_2026-11-22.md`.
3. `G01` to `G58` are the 58 transformation gaps from `docs/reports/SHELFDB_TRANSFORMATION_CLOSURE_2026-12-06_18-35-37.md`.
4. `DC-01` to `DC-09` are the 9 direct functional checks.

## 3. Datasets and schema design

### 3.1 Dataset A: trilateral trade schema (existing designed data)

The data already exists at `results/trilateral_same_env_2026-11-29_18-07-30/data_clean/`. It has 100 customer rows, 400 order rows, and 800 line item rows.

Table 1 answers this question: which cell types, hypercell types, and morphisms form Dataset A? Rows are schema objects. Columns are the TQL object, the production declaration, and the purpose.

| TQL object | Production declaration | Purpose |
|---|---|---|
| `CustomerRow` | `DEFINE CELL TYPE CustomerRow (dim: 0, discrete: { c_id: u64, c_name: string, c_segment: string, c_balance: f64 }, continuous: Float32[1]);` | Holds one real customer CSV row |
| `OrderRow` | `DEFINE CELL TYPE OrderRow (dim: 0, discrete: { o_id: u64, o_customer: u64, o_status: string, o_total: f64 }, continuous: Float32[1]);` | Holds one real order CSV row |
| `LineItemRow` | `DEFINE CELL TYPE LineItemRow (dim: 0, discrete: { l_id: u64, l_order: u64, l_part: u64, l_quantity: f64, l_price: f64, l_return: string }, continuous: Float32[1]);` | Holds one real line item CSV row |
| `Customer` | `DEFINE HYPERCELL TYPE Customer (dim: 1, discrete: { }, continuous: Float32[1]);` | Answers customer queries over real rows |
| `Order` | `DEFINE HYPERCELL TYPE Order (dim: 1, discrete: { }, continuous: Float32[1]);` | Answers order queries over real rows |
| `LineItem` | `DEFINE HYPERCELL TYPE LineItem (dim: 1, discrete: { }, continuous: Float32[1]);` | Answers line item queries over real rows |
| `OrderToCustomer` | `DEFINE MORPHISM OrderToCustomer: Order -> Customer USING PROJECTION { o_customer -> c_id } AND MATRIX [[1.0]];` | Tests a real boundary join through a projection |
| `LineItemToOrder` | `DEFINE MORPHISM LineItemToOrder: LineItem -> Order USING PROJECTION { l_order -> o_id } AND MATRIX [[1.0]];` | Tests a two-level boundary link |

Cell identifier ranges stay disjoint: `1_000_000 + c_id`, `2_000_000 + o_id`, and `3_000_000 + l_id` for cells. Hypercell identifiers use `11_000_000 + row_index`, `12_000_000 + row_index`, and `13_000_000 + row_index`. Each hypercell lists its real boundary cell.

### 3.2 Dataset B: payment risk schema (schema design document)

This schema comes from `docs/requirements/SHELFDB_SCHEMA_DESIGN_AND_QUERY_PATTERNS.md` Section 3 and Section 6. It uses the production TQL syntax. The fixture is 2,000 payment rows with a fixed seed. The fixture contains nulls, negative amounts, zero amounts, repeated merchants, repeated countries, and risk values 0 and 1.

Table 2 answers this question: which objects form the payment risk schema? Rows are schema objects. Columns are the TQL object, the production declaration, and the purpose.

| TQL object | Production declaration | Purpose |
|---|---|---|
| `Account` | `DEFINE CELL TYPE Account (dim: 0, discrete: { account_id: u64, owner: string, country_code: string }, continuous: Float32[4]);` | Holds 200 accounts |
| `Merchant` | `DEFINE CELL TYPE Merchant (dim: 0, discrete: { merchant_id: u64, category: string, risk_tier: u64 }, continuous: Float32[4]);` | Holds 40 merchants |
| `Country` | `DEFINE CELL TYPE Country (dim: 0, discrete: { country_id: u64, code: string, region: string }, continuous: Float32[4]);` | Holds 8 countries |
| `Payment` | `DEFINE HYPERCELL TYPE Payment (dim: 2, discrete: { tx_id: u64, amount: f64, risk: u64, currency: string, memo: string }, continuous: Float32[4]);` | Holds 2,000 payments |
| `AccountToPayment` | `DEFINE MORPHISM AccountToPayment: Account -> Payment USING PROJECTION { account_id -> tx_id } AND MATRIX [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];` | Tests a 4x4 restriction map |
| `MerchantToPayment` | `DEFINE MORPHISM MerchantToPayment: Merchant -> Payment USING PROJECTION { merchant_id -> tx_id } AND MATRIX [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];` | Tests a second boundary face |
| `CountryToPayment` | `DEFINE MORPHISM CountryToPayment: Country -> Payment USING PROJECTION { country_id -> tx_id } AND MATRIX [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];` | Tests a three-face hypercell query |

Every `Payment` inserts with `OVER BOUNDARY [Account(a), Merchant(m), Country(c)]`. A three-face query uses `MATCH HYPERCELL p: Payment OVER (a: Account, m: Merchant, c: Country)`. The Phase 1 gate confirms that the production parser and executor accept this multi-face form. A rejection is a defect and stops Phase 1.

### 3.3 Dataset C: sharding cover graph

Dataset C has 1,000 vertex cells and 999 edge cells. The cover has 4 shards and boundary ghosts. It feeds the manifest check, the ghost sidecar, the fan-out query, the gluing check, and the agreement check. The TQL program used by the fan-out case uses cell identifiers that exist in the persisted manifest.

### 3.4 Dataset D: bulk and limit dataset

Dataset D has 10,000 line item rows derived from the 800 real line item rows with deterministic derived columns. It feeds `execute_bulk`, the bulk cell limit, tile planning, 4-shard fan-out at scale, and NVMe tier round trips. A 512-row and a 513-row copy give the exact standard limit boundary.

### 3.5 Dataset E: edge cases

Dataset E has 12 hand-written rows. The rows cover NULL values, zero values, negative values, duplicate group keys, out-of-order times, equal sort keys, an empty filter result, one-row input, and an exact 32-bit float boundary value. All source text stays ASCII because the production lexer rejects non-ASCII source.

### 3.6 Independent expected results

1. For each case, the expected value is computed before the case runs. The computation uses an independent Rust model walker over the same CSV rows, or hand-derived arithmetic for the small edge rows.
2. SQLite comparison runs only when `SHELFB_SQLITE3` points to a real `sqlite3.exe`. This host has no `sqlite3.exe` and no Python. Every SQLite case therefore records BLOCKED with the cause `sqlite3 executable is not available` until a real binary is supplied.
3. Once Phase 1 freezes the data files, each file gets a SHA-256 hash in `dataset_manifest.json`. A hash mismatch aborts the run.
4. Expected values go into `expected/cases.json` before the run. The test harness reads the file. The feature code never holds the expected value.

## 4. Import path gates

Table 3 answers this question: which import paths must pass before operation checks start? Rows are import paths. Columns are the path, the production entry point, the real input, and the exit check.

| Import path | Production entry point | Real input | Exit check |
|---|---|---|---|
| P1 TQL bulk import | `sheaf_app::service::Application::execute` and `topological::execute_bulk` | Dataset A and Dataset B DDL plus INSERT statements | Zero errors. `candidate_rows` equals the CSV row count. Every field value equals the CSV value. |
| P2 Binary segment import | `BcsfBuilder`, `push_slice`, `write_segment`, `open_segment` | Dataset B cells and stalks | File length is positive. `reader.len()` equals the cell count. `resident_bytes()` is positive. Boundaries round trip. |
| P3 Sidecar and manifest import | `persist_and_reload`, `Partition::write_sidecar`, `Partition::read_sidecar` | Dataset B partition and Dataset C cover | Reloaded manifest equals built manifest. Ghost count and both checksums match. |
| P4 Sharded import | `execute_sharded` | Dataset C manifest plus TQL program | Merged rows equal the unsharded output. Conflicts are empty. |
| P5 WAL replication import | `replicate_and_recover` | Write batch as `SectionDelta` records | Both WAL files exist. Recovered output equals the baseline output. |
| P6 Round-trip read | `open_segment`, `read_manifest`, `replay_shard_wal` | Stored files from P2, P3, P5 | Byte count and checksum match. One corrupt-byte case per format returns an explicit error. |

## 5. Operation verification matrix

Table 4 answers this question: which language and query operations run on imported data? Rows are operation groups. Columns are the operations, the case count, the dataset, and the pass rule.

| Operations | Case count | Dataset | Pass rule |
|---|---|---|---|
| `DEFINE CELL TYPE`, `DEFINE HYPERCELL TYPE`, `DEFINE MORPHISM` | 8 | A, B | Accepted with exact field names and types. Invalid type, duplicate field, and bad dimension return explicit errors. |
| `INSERT CELL`, `INSERT HYPERCELL`, boundary list, continuous stalk | 8 | A, B, E | Stored value equals the source value. Unknown boundary cell returns an error. |
| `MATCH HYPERCELL`, one boundary, two boundaries, three boundaries | 6 | A, B | Row set and field values equal the oracle. |
| `WHERE` with `==`, `!=`, `<`, `<=`, `>`, `>=`, `AND`, `OR`, `NOT` | 10 | A, B, E | Matching row set equals the oracle. |
| `WHERE` with arithmetic `+`, `-`, `*`, `/`, `LIKE`, case-insensitive `LIKE`, `IS NULL` | 8 | A, B, E | Matching row set equals the oracle. |
| `RESTRICT` and `OVER` variable rules | 4 | A | Restricted rows equal the oracle. Invalid variable returns an error. |
| `GROUP BY` one key and two keys | 4 | A, B | Group set and values equal the oracle. |
| `HAVING` on aggregate columns | 4 | A | Filtered groups equal the oracle. |
| `ORDER BY` ascending, descending, multi-key | 4 | A, B, E | Row order equals the oracle. |
| `LIMIT` and offset | 4 | A, B | Row window equals the oracle. |
| `SOLVE HARMONIC` parameter variations and invalid values | 6 | A | Valid plans run. Invalid regularization, non-finite values, and out-of-range iterations return errors. |
| `EMIT SECTION` fields, scalar expression, `SECTION_ENERGY`, `COHOMOLOGY_STATE` | 8 | A, B | Column names and values equal the oracle. |
| Aggregates `AVG`, `SUM`, `MIN`, `MAX`, `COUNT`, `LAST`, `COUNT_DISTINCT`, `MEDIAN`, `STDDEV`, `QUANTILE` | 12 | A, B, E | Every aggregate value equals the independent arithmetic within stated tolerance. |
| Six topological operators `FRONTIER BFS`, `PULLBACK JOIN`, `GLUE SECTIONS`, `SAMPLE BY`, `LATEST ON`, `ASOF JOIN` | 12 | A, B | Rows and order equal the independent model walk. |
| Standard limit 512 cells and bulk limit above 512 cells | 4 | D | 512 passes. 513 fails on standard with the stated error. Bulk path returns all 10,000 rows. |
| Request guard tests: bad JSON, wrong language, oversized packet, unknown type, non-ASCII source | 6 | A | Each returns an explicit error and leaves the service usable. |

## 6. Capability and direct-check matrix

Table 5 answers this question: which capability checks run, and what is the required outcome on this host? Rows are capabilities. Columns are the capability, the production function, the expected outcome, and the status rule.

| Capability | Production function | Expected outcome | Status rule |
|---|---|---|---|
| Host probe | `probe_host` | L2 2,097,152 bytes, L3 4,194,304 bytes, NVMe available | PASS only on equal values |
| Absent devices | `probe_host` | HDD, RDMA, CUDA, io_uring return named `Unsupported` | PASS as gate proof. Record UNSUPPORTED for hardware use. |
| NVMe block round trip | `verify_nvme_block` | 4096 verified bytes | PASS |
| Tier I/O | `verify_tier_io` | 4096 verified bytes and named no-HDD gate | PASS for NVMe. UNSUPPORTED for HDD use. |
| Tile budget | `plan_tiles` | Covered bytes equal segment bytes and tile fits probed L3 | PASS |
| L3 placement and partition locator | `execute_placed_report`, `place_partitions` | Placed rows equal unpartitioned rows. More than one partition. | PASS |
| DRAM cache and eviction | `DramCache`, eviction policy, `tiering::cache` | Reserve, release, spill, and reload work on real bytes | PASS |
| BCSF segment | `write_segment`, `open_segment` | Metadata and boundary round trip | PASS |
| Manifest and ghost sidecar | `persist_and_reload`, `read_manifest` | Equal manifest, equal ghost count, equal checksums | PASS |
| WAL backend and shard WAL | `WalBackend`, `append_delta`, `replay_shard_wal` | Sequence and checksum hold. Corrupt tail is explicit. | PASS |
| Sharding fan-out and gluing | `execute_sharded`, `glue_manifests` | Four shards equal unsharded output. No conflict. | PASS |
| Replication and recovery | `replicate_and_recover` | Recovered output equals baseline over loopback TCP | PASS as loopback TCP proof. Never report as RDMA. |
| Local agreement and lock gate | `check_boundary_agreement`, distributed lock gate | Local agreement accepts. Multi-host and single-node lock return named `Unsupported`. | PASS as gate proof. Record UNSUPPORTED for cluster use. |
| io_uring, registered buffers, huge pages | `io_uring_ring`, `registered_wal_buffers`, `huge_pages` | Named platform cause | UNSUPPORTED on this host |
| RoCE adapter | `roce_adapter` | `no RDMA device` | UNSUPPORTED on this host |
| eBPF VFS hook | `vfs_intercept` | Named platform cause at segment open | UNSUPPORTED on this host |
| Morton, FMA, parallel scan | `morton_scan`, `fma_scan`, `parallel_scan` | Equal result to naive scan after production wiring | PASS only after wiring |
| Rule planner and H1 quotient | `rule_optimizer`, `h1_quotient` | Only proof-backed rules apply. Obstruction norm is nonzero on the cycle fixture. | PASS |
| Arrow Flight daemon | `flight` daemon path | Real request reaches TQL engine | BLOCKED until the 3 M-F31 files exist |

The 9 direct checks DC-01 to DC-09 stay as defined in the mapping. Each runs at the current commit and records its command and result.

## 7. Mapped feature closure before the final claim

Table 6 answers this question: which mapped features are not complete yet, and what work package closes each? Rows are work packages. Columns are the work package, the mapped features, the missing work, and the completion gate.

| Work package | Mapped features | Missing work | Completion gate |
|---|---|---|---|
| WP1 | M-F21, M-F22, M-F23 | Call Morton, FMA, and parallel scan from the production scan path | Each scan result equals the naive result on Dataset A and D |
| WP2 | M-F26, M-F27, M-F28 | Wire partition routing, partition sidecar load, and segment lookup into the production path. Add real tests. | Placed query uses each path. Sidecar generation and fingerprint mismatch returns an error. |
| WP3 | M-F04 | Add 5 eBPF loader, hook, build, and C files | Named `Unsupported` on Windows. A Linux run is required for PASS, so this host records UNSUPPORTED. |
| WP4 | M-F01, M-F03 | Add native `wal_uring_probe.c` and `roce_probe.c` | Rust gates already return named causes. Native build is BLOCKED on this host with the named toolchain cause. |
| WP5 | M-F31 | Add Flight bridge, Flight daemon, and AOT contract gate | A real Flight request returns TQL rows. AOT table equals Lean output or reports named blocked cause. |
| WP6 | M-F30 | Add 28 execution and storage files that close 45 open and 4 partial gaps | Each gap has one production function, one real TQL case, and one oracle match. A gap stays open until its row is PASS. |
| WP7 | M-F29 | Add 7 Lean contract and proof files and 1 production contract file | Lean build passes or records BLOCKED with the named missing-toolchain cause. |

These 16 mapped features already have executed proofs on imported test data: M-F05 to M-F13, M-F15 to M-F19, M-F24, and M-F25. These 6 mapped features have gate proofs with named `Unsupported` results for the absent hardware path: M-F01, M-F02, M-F03, M-F04, M-F14, and M-F20. The work packages above close the other 9 features.

## 8. Phases and gates

```text
[Phase 0 Preflight and freeze]
        |
        v
[Phase 1 Schema, fixtures, expected results]
        |
        v
[Phase 2 Import paths P1 to P6]
        |
        v
[Phase 3 TQL operations on imported data]
        |
        v
[Phase 4 Storage, tiering, hardware capabilities]
        |
        v
[Phase 5 Sharding, replication, consensus]
        |
        v
[Phase 6 WP1 to WP5 feature closure]
        |
        v
[Phase 7 WP6 transformation gaps]
        |
        v
[Phase 8 WP7 Lean and AOT]
        |
        v
[Phase 9 Full regression, report, commits]
```

Table 7 answers this question: what does each phase deliver, and what is its exit gate? Rows are phases. Columns are the phase, the objective, the exit gate, and the evidence.

| Phase | Objective | Exit gate | Evidence |
|---|---|---|---|
| 0 | Freeze current commit, verify toolchains, verify archive exclusion | Branch, remote, and commit recorded. GNU toolchain check passes. | `environment_manifest.json` |
| 1 | Write schema files, fixture CSVs, and oracle expected values | Production parser accepts both schemas. Row counts and SHA-256 hashes equal the manifest. Oracle cases are frozen. | `dataset_manifest.json`, `expected/cases.json` |
| 2 | Run import paths P1 to P6 | All import cases pass. One corrupt-byte case per stored format returns an explicit error. | `import_trace.log`, case rows |
| 3 | Run the operation matrix | Every operation row is PASS, or FAIL with a named cause that blocks Phase 4 | `operation_results.csv` |
| 4 | Run capability and direct checks DC-01 to DC-05 | Every row is PASS or UNSUPPORTED with a named cause. Measured values are recorded with units. | `capability_results.csv` |
| 5 | Run sharding and direct checks DC-06 to DC-09 | Fan-out equals unsharded. Manifest, WAL, agreement, and replication rows pass. Loopback TCP labeled. | `sharding_results.csv` |
| 6 | Close WP1 to WP5 | Each feature has a passing test on imported data, or UNSUPPORTED or BLOCKED with a named cause | Feature matrix rows |
| 7 | Close WP6 gaps | No open or partial gap row without a named BLOCKED cause | Updated closure report |
| 8 | Close WP7 Lean and AOT | Lean and AOT rows are PASS or BLOCKED with named cause | Build logs |
| 9 | Run full regression and write the report | Every ledger row has a terminal status. Full GNU fallback suites run. Report names remote, branch, commit. | `VERIFICATION_REPORT_<timestamp>.md` |

## 9. Case ledger and evidence format

1. One ledger file records every case. The path is `results/verification_<timestamp>/cases.csv`.
2. Each row has these columns: `case_id, phase, dataset, entry_point, mapped_features, inventory_features, gap_ids, oracle, expected_value, actual_value, status, cause, duration_ms, command, commit`.
3. Status values are exactly `PASS`, `FAIL`, `UNSUPPORTED`, and `BLOCKED`.
4. `UNSUPPORTED` requires a named capability cause from the production code.
5. `BLOCKED` requires a named missing tool, toolchain, binary, or cluster cause.
6. Raw command output goes to one log file per command under the same results folder.
7. Every document and report name carries the timestamp `YYYY-MM-DD_HH-MM-SS`. The header line names remote, branch, and top commit.
8. Commit every file change in its own commit. Push once after all commits.

## 10. Ruthless rules

1. A feature is not verified by a mapping document, a module existing, or a compile-only check.
2. A feature is verified only when the production function runs on the imported data and returns the frozen expected result.
3. A constant in the feature or the test must never produce the expected result.
4. A silent fallback is a failure. A declared fallback reports its use and returns an explicit result.
5. `UNSUPPORTED` is not `PASS`. The final report keeps the two columns separate.
6. Loopback TCP is not RDMA. A single-process test is not a multi-process or multi-host test.
7. An optimizer cost is an estimate. It is never reported as measured execution time.
8. One failed case stops its phase. Fix the root cause. Re-check sibling cases on the same chain before the phase resumes.
9. A partial run is not complete. Every unrun case stays in the ledger with a named cause.
10. The protected archive is excluded from all scans, reads, searches, and subagents.
11. Code files stay at or below 500 lines. Split a file near 400 lines before adding new logic.
12. The final report states the full remote, branch, top commit, every command, and every observed result.

## 11. Current blockers carried into the plan

Table 8 answers this question: which items are blocked before the run, and what is the named cause? Rows are blockers. Columns are the blocker, the affected cases, and the named cause.

| Blocker | Affected cases | Named cause |
|---|---|---|
| Default MSVC workspace test | Workspace test command | MSVC `link.exe` is absent. GNU toolchain with `SHEAF_NATIVE_DISABLE=1` is the declared run path. |
| SQLite oracle | `t_sqlite_equivalence` cases | No `sqlite3.exe` and no Python on this host. Set `SHELFB_SQLITE3` to a real binary to unblock. |
| Linux io_uring and eBPF | M-F01, M-F04 | Host is Windows. Native Linux verification needs a Linux host. |
| RDMA hardware | M-F03 | No RDMA adapter on this host. |
| HDD hardware | M-F19 HDD side | No HDD on this host. |
| CUDA hardware | GPU capability rows | No CUDA device on this host. |
| Multi-host cluster | M-F14 cluster rows | No second host and no cluster configuration. |
| Windows large pages | M-F20 | OS returned Windows error 1314. |
| Lean toolchain | WP7 | Lean is not installed. |
| Missing eBPF and native C files | WP3, WP4 | Source files are not created yet. |

## 12. Time estimate

This is an estimate, not a measurement. It assumes one engineer-operator on this host with the GNU fallback toolchain.

Table 9 answers this question: how much effort does each phase need? Rows are phases. Columns are the phase, the estimated effort (hours), and the basis.

| Phase | Estimated effort (hours) | Basis |
|---|---|---|
| 0 | 0.5 | Environment check and freeze |
| 1 | 3 | Two schemas, fixtures, hashes, and expected values |
| 2 | 2 | Six import paths and corrupt-byte cases |
| 3 | 3 | About 100 operation cases |
| 4 | 1 | 9 direct checks and capability rows |
| 5 | 1 | Existing sharding path rerun on imported data |
| 6 | 12 | WP1 to WP5 wiring, tests, and Flight gate |
| 7 | 40 to 80 | 28 modules and 49 gap rows |
| 8 | 8 to 16 | 7 proof files plus build, or blocked without Lean |
| 9 | 2 | Full regression, report, commits, push |
| Total | 73 to 109 | About 9 to 14 working days |

## 13. Next action

1. User confirms this plan.
2. Phase 0 starts at the current commit.
3. Phase 1 writes the schema files and fixture generators under `results/verification_<timestamp>/`.
4. No feature is reported complete until its ledger row is PASS or has an explicit named UNSUPPORTED or BLOCKED status.
