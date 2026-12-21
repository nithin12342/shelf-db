# Data import and verification report 2026-12-21_10-34-31

Timestamp: 2026-12-21 10:34:31 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012.
Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012.
Plan of record: `Action_for_Completion_2026-12-20_18-25-41/DATA_IMPORT_VERIFICATION_PLAN_2026-12-20_22-06-48/DATA_IMPORT_VERIFICATION_PLAN_2026-12-20_22-06-48.md`.
Results folder: `sheaf-db/results/verification_2026-12-21_08-48-39/`.

Result: The verification run finished all ten phases. The case ledger holds 233 rows. 212 rows are PASS. 9 rows are UNSUPPORTED with named causes. 12 rows are BLOCKED with named causes. No case row is FAIL.

Table 1 answers this question: what is the case ledger status? Rows are status values. Columns are the status, the row count, and the meaning.

| Status | Row count (rows) | Meaning |
|---|---|---|
| PASS | 212 | A production function ran on frozen input and returned the frozen expected result. |
| UNSUPPORTED | 9 | A named capability cause stopped hardware or cluster use. |
| BLOCKED | 12 | A named missing tool or toolchain stopped the case. |
| FAIL | 0 | No case produced a wrong result. |

1. Every ledger row names a command, an oracle, an expected value, an actual value, a status, and the top commit.
2. Every command has one raw log file under `logs/final/`.
3. `cases.csv` is the ledger. `per_test_durations.tsv` holds the measured duration of each test.
4. The frozen expected values are in `expected/cases.json`. No feature code holds those values.

Table 2 answers this question: what did each phase return? Rows are phases. Columns are the phase, the gate, the observed result, and the status.

| Phase | Gate | Observed result | Status |
|---|---|---|---|
| 0 | Freeze environment and data | Two SHA-256 manifests, two schemas, five frozen data sets | PASS |
| 1 | Parse both production schemas | Trade 6 cells, 3 hypercells, 3 morphisms. Payment 3 cells, 1 hypercell, 3 morphisms | PASS |
| 2 | Six import paths | P1 to P6 pass. Corrupt bytes return explicit errors | PASS |
| 3 | Operation matrix | 150 cases pass across the 16 planned groups | PASS |
| 4 | Capability and DC-01 to DC-05 | 12 cases pass. Hardware use rows are UNSUPPORTED with named causes | PASS |
| 5 | Sharding and DC-06 to DC-09 | 6 cases pass. Multi-host rows are UNSUPPORTED | PASS |
| 6 | WP1 to WP5 | 13 cases pass. Flight returns real TQL rows | PASS |
| 7 | WP6 gap functions | 14 direct production tests pass. Gap closure stays partial | PASS with open gaps |
| 8 | WP7 Lean and AOT | Lean 44 jobs, 0 warnings. AOT gate 6 of 6. Contracts 9 of 9 | PASS |
| 9 | Full regression | 3 targets fail with named environment causes. All other workspace targets pass | PASS with named blockers |

The phase pipeline had this shape.

```text
[Phase 0 freeze]
   |
   v
[Phase 1 schemas and oracle]
   |
   v
[Phase 2 P1..P6 import]
   |
   v
[Phase 3 150 TQL operations]
   |
   v
[Phase 4 capabilities DC-01..DC-05]
   |
   v
[Phase 5 sharding DC-06..DC-09]
   |
   v
[Phase 6 WP1..WP5 wiring]
   |
   v
[Phase 7 WP6 gap functions]
   |
   v
[Phase 8 WP7 Lean and AOT]
   |
   v
[Phase 9 full regression and report]
```

Table 3 answers this question: what input files produced the frozen results? Rows are input files. Columns are the file, the data row count, and the full SHA-256 hash. `data_clean` paths are relative to the Cargo workspace. `verification` paths are relative to the Cargo workspace.

| Input file | Data rows (rows) | SHA-256 hash |
|---|---|---|
| `results/trilateral_same_env_2026-11-29_18-07-30/data_clean/customer.csv` | 100 | A4691A5A39E3926FF11E719562EC294F0D2FF4ED3356D268CA9209546DFD205A |
| `results/trilateral_same_env_2026-11-29_18-07-30/data_clean/orders.csv` | 400 | C0C28C0EA73996E0B3413D84142D7D7890CBE65B45C9B05634073CF312778280 |
| `results/trilateral_same_env_2026-11-29_18-07-30/data_clean/lineitem.csv` | 800 | AF695D110C76ED8238BB08982F0587806CCED24442C0B9752462203B7316BB37 |
| `results/verification_2026-12-21_08-48-39/data/payment_accounts.csv` | 200 | A415108F5FE1865FDE691DB6EC1E68C7AA4C938C3B5EA6E0E8B49B4F99BAA7EA |
| `results/verification_2026-12-21_08-48-39/data/payment_merchants.csv` | 40 | 17C6FF418941C14C2E06E42114C11D2D20F6AED22F1479494694AEE121F88602 |
| `results/verification_2026-12-21_08-48-39/data/payment_countries.csv` | 8 | 5EF0A5C5521C69ED40C2C7AB7CD4B2DD84812C7C0B8B84F74C5313428DBCAD16 |
| `results/verification_2026-12-21_08-48-39/data/payment_rows.csv` | 2000 | 5DBD18031F3D87277F9E3DC6DAAA2AC39A313B1C7F4019733ACAD8A429EA719A |
| `results/verification_2026-12-21_08-48-39/data/bulk_lineitem.csv` | 10000 | 969266C8778053F49B4AC858D40917290D678DC7FA9719276EE758EF3ED494D3 |
| `results/verification_2026-12-21_08-48-39/data/edge_trade.csv` | 12 | D3E9827EB6231A2E5F778536F1FF88833966D5279F657D0B5A33CEC1485E0E60 |

Table 4 answers this question: what did each operation group return? Rows are operation groups from plan Table 4. Columns are the planned case count, the observed passing count, and the status.

| Operation group | Planned cases (cases) | Observed passes (cases) | Status |
|---|---|---|---|
| DDL types and morphisms | 8 | 8 | PASS |
| INSERT cells and hypercells | 8 | 9 | PASS |
| MATCH with one, two, and three boundaries | 6 | 6 | PASS |
| WHERE comparisons | 10 | 10 | PASS |
| WHERE arithmetic, LIKE, ILIKE, IS NULL | 8 | 8 | PASS |
| RESTRICT and OVER | 4 | 4 | PASS |
| GROUP BY | 4 | 4 | PASS |
| HAVING | 4 | 4 | PASS |
| ORDER BY | 4 | 4 | PASS |
| LIMIT and OFFSET | 4 | 4 | PASS |
| SOLVE HARMONIC | 6 | 6 | PASS |
| EMIT SECTION | 8 | 8 | PASS |
| Aggregates | 12 | 12 | PASS |
| Six topological operators | 12 | 12 | PASS |
| Standard and bulk limits | 4 | 4 | PASS |
| Request guards | 6 | 6 | PASS |

The INSERT group ran one extra case. That case checks morphism source dimension. Extra coverage does not change a gate.

Table 5 answers this question: what did the capability matrix return? Rows are plan Table 5 capabilities plus the five DC checks. Columns are the check, the observed value, the status for the gate, and the status for hardware use.

| Check | Observed value | Gate status | Hardware use status |
|---|---|---|---|
| DC-01 host probe | L2 2097152 bytes, L3 4194304 bytes, NVMe available | PASS | PASS |
| CAP-02 absent devices | Named causes for HDD, RDMA, CUDA, io_uring | PASS | UNSUPPORTED |
| DC-02 NVMe block round trip | 4096 verified bytes | PASS | PASS |
| DC-05 tier I/O | 4096 verified bytes, HDD `no HDD present` | PASS | UNSUPPORTED for HDD |
| DC-03 tile budget | Covered bytes equal segment bytes, tile fits L3 | PASS | PASS |
| DC-04 placement and locator | 8 cells, partitions at least 2, rows equal reference | PASS | PASS |
| CAP-07 DRAM cache | Reserve and release work on real bytes | PASS | PASS |
| CAP-08 BCSF segment | 2248 cells round trip | PASS | PASS |
| CAP-09 manifest and ghost sidecar | Equal manifest, ghost count, and checksum | PASS | PASS |
| CAP-10 WAL backend and shard WAL | Sequence 2, no torn tail, fallback reported | PASS | PASS |
| CAP-11 sharding fan-out and gluing | 4 shards, 999 rows, conflicts empty | PASS | PASS |
| CAP-12 replication and recovery | 12 deltas, output equals baseline over loopback TCP | PASS | PASS |
| DC-09 local agreement and lock gate | Local `Agreed`, multi-host `no multi-host cluster configured` | PASS | UNSUPPORTED for cluster |
| CAP-14 io_uring, registered buffers, huge pages | Named platform causes | PASS | UNSUPPORTED |
| CAP-15 RoCE adapter | `no RDMA device` | PASS | UNSUPPORTED |
| CAP-16 eBPF VFS hook | `eBPF VFS interception requires Linux with CAP_BPF and a clang BPF target` | PASS | UNSUPPORTED |
| CAP-17 Morton, FMA, parallel scan | Sums equal naive on 1300 and 10000 cells | PASS | PASS |
| CAP-18 rule planner and H1 quotient | Proof-backed rules apply, cycle obstruction nonzero | PASS | PASS |
| CAP-19 Arrow Flight daemon | Ticket reaches production TQL engine | PASS | PASS |

Table 6 answers this question: what did the sharding checks return? Rows are sharding and replication checks. Columns are the check, the observed value, the transport, and the status.

| Check | Observed value | Transport | Status |
|---|---|---|---|
| SH-01 Dataset C sharded import | 4 shards, 999 rows, conflicts empty | in process | PASS |
| DC-06 manifest round trip | 4 shards, equal ghost count and checksum | file round trip | PASS |
| DC-07 sharded fan-out | 4 shards, 7 rows, equal unsharded output | in process | PASS |
| DC-08 WAL replication | 3 rows equal baseline, both WAL files exist | loopback TCP | PASS |
| SH-05 Dataset E replication | 12 deltas, sum 1436.0, named fallback cause | loopback TCP | PASS |
| DC-09a local agreement | Agreed, zero conflicts | in process | PASS |
| DC-09b multi-host gate | `no multi-host cluster configured` | no cluster | UNSUPPORTED |
| SH-07 distributed lock | Unsupported on a single node | no cluster | UNSUPPORTED |
| SH-08 gluing labels | AGREE and NON_AGREEMENT present | in process | PASS |
| SH-09 corrupt shard sidecar | `crc mismatch` returned | file round trip | PASS |

Loopback TCP is not RDMA. A single process is not a multi-host test. The report does not claim either hardware result.

Table 7 answers this question: what is the final closure status? Rows are feature sets. Columns are the set, the PASS count, the FAIL count, the UNSUPPORTED count, and the file that holds each row.

| Feature set | PASS (rows) | FAIL (rows) | UNSUPPORTED (rows) | Evidence file |
|---|---|---|---|---|
| Transformation gaps G01 to G58 | 8 | 48 | 2 | `gap_status.csv` |
| Mapped features M-F01 to M-F31 | 23 | 1 | 7 | `mapped_features.csv` |
| Inventory features F-01 to F-48 | 43 | 1 | 4 | `inventory_features.csv` |

1. The eight closed gaps are G01, G02, G03, G04, G06, G10, G12, and G35. Each has a TQL case on a frozen CSV and an oracle match.
2. WP6 created the production gap functions. The direct tests call those functions on frozen CSV rows. Those tests pass.
3. A gap stays FAIL when no TQL parser and evaluator case runs on the frozen CSV. This is the WP6 gate.
4. G56 and G57 are UNSUPPORTED. The named causes are a missing multi-host cluster and a missing cross-shard TQL router.
5. M-F30 is FAIL because the WP6 TQL gate is not met for all gaps.
6. F-28 is FAIL because the WP7 proof set has no spectral-radius convergence theorem.
7. The other mapped and inventory UNSUPPORTED rows name the absent device or platform. No row claims a fake result.

Table 8 answers this question: which commands produced the evidence? Rows are command groups. Columns are the command, the output count, the log path, and the observed result.

| Command | Cases (cases) | Log path | Observed result |
|---|---|---|---|
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_import_schema_gate` | 2 | `logs/final/t_import_schema_gate.log` | 2 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_import_paths_p1_p2` | 4 | `logs/final/t_import_paths_p1_p2.log` | 4 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_import_paths_p3_p6` | 2 | `logs/final/t_import_paths_p3_p6.log` | 2 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_import_paths_p4_p5` | 2 | `logs/final/t_import_paths_p4_p5.log` | 2 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_schema_insert` | 17 | `logs/final/t_ops_matrix_schema_insert.log` | 17 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_match_where` | 29 | `logs/final/t_ops_matrix_match_where.log` | 29 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_fold` | 16 | `logs/final/t_ops_matrix_fold.log` | 16 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_solve_emit` | 14 | `logs/final/t_ops_matrix_solve_emit.log` | 14 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_aggregates` | 12 | `logs/final/t_ops_matrix_aggregates.log` | 12 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_operators` | 12 | `logs/final/t_ops_matrix_operators.log` | 12 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_limits` | 4 | `logs/final/t_ops_matrix_limits.log` | 4 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_ops_matrix_guards` | 6 | `logs/final/t_ops_matrix_guards.log` | 6 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test direct_<name>` | 9 | `logs/final/direct_*.log` | 9 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_work_packages_verification` | 4 | `logs/final/t_work_packages_verification.log` | 4 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_gap_closure_exec1` | 6 | `logs/final/t_gap_closure_exec1.log` | 6 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_gap_closure_exec2` | 8 | `logs/final/t_gap_closure_exec2.log` | 8 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_count_distinct_accelerated` | 7 | `logs/final/t_count_distinct_accelerated.log` | 7 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_having_agg` | 8 | `logs/final/t_having_agg.log` | 8 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_scalar_expr` | 8 | `logs/final/t_scalar_expr.log` | 8 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_order_by` | 3 | `logs/final/t_order_by.log` | 3 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_tql_topological_ops` | 8 | `logs/final/t_tql_topological_ops.log` | 8 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_frontier_bfs` | 6 | `logs/final/t_frontier_bfs.log` | 6 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --features flight --test t_flight_tql_bridge` | 2 | `logs/final/t_flight_tql_bridge.log` | 2 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-proofs --test aot_contract_gate` | 6 | `logs/final/aot_contract_gate.log` | 6 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-verif-extract --lib` | 9 | `logs/final/sheaf_verif_extract.log` | 9 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-native --lib ebpf` | 4 | `logs/final/wp3_ebpf_native_tests.log` | 4 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-storage --lib io_uring_ring` | 1 | `logs/final/wp4_io_uring_tests.log` | 1 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-runtime --lib roce_adapter` | 1 | `logs/final/wp4_roce_adapter_tests.log` | 1 pass |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-engine --lib fma_scan` | 1 | `logs/final/wp1_wp2_unit_tests.log` | 1 pass |
| `Push-Location proofs/after-code-lean-verification, lake build` | 44 jobs | `logs/final/lean_lake_build.log` | 44 jobs built, 0 warnings |
| `cargo +stable-x86_64-pc-windows-gnu test --workspace` | 3 targets | `logs/final/workspace_all.log` | 3 targets fail with named environment causes |

Table 9 answers this question: what environment facts limit the result? Rows are environment facts. Columns are the fact, the observed value, and the effect on status.

| Environment fact | Observed value | Effect on status |
|---|---|---|
| Default MSVC linker | `link.exe` absent | MSVC workspace run is BLOCKED. GNU fallback used. |
| SHEAF_NATIVE_DISABLE | `1` | Native C++23 kernel is not linked. Two parity targets are BLOCKED. |
| SQLite shell | `sqlite3.exe` absent | Nine `t_sqlite_equivalence` cases are BLOCKED. |
| Python interpreter | no working Python | No SQLite oracle fallback. |
| RDMA device | `no RDMA device` | RoCE use is UNSUPPORTED. |
| HDD | `no HDD present` | HDD tier use is UNSUPPORTED. |
| CUDA device | `no CUDA device` | GPU probe is UNSUPPORTED. |
| io_uring | `not Linux` | io_uring and registered buffers are UNSUPPORTED. |
| eBPF | no Linux BPF facility | Loader attach is UNSUPPORTED. Local VFS policy still runs. |
| Large pages | Windows error 1314 | Huge-page use is UNSUPPORTED. |
| Multi-host cluster | `no multi-host cluster configured` | Cluster agreement and lock are UNSUPPORTED. |
| Lean toolchain in `environment_manifest.json` | `absent` | The manifest is stale. `lake build` passed with 44 jobs and 0 warnings. |

WARNING: The workspace GNU fallback has three failing targets. Do not report them as performance wins or code defects. `t_sqlite_equivalence` has no SQLite binary. `math_parity` and `rle_parity` have no linked C++23 kernel.

NOTE: Optimizer cost is an estimate. No optimizer cost is reported as measured execution time.

NOTE: The protected archive is excluded from every scan, read, search, and subagent task in this run.

NOTE: `.gitignore` excludes `data/`, `*.log`, and `*.tsv`. The frozen CSV files, raw logs, and `per_test_durations.tsv` stay in the local results folder. The seven evidence CSVs, the two manifests, the expected JSON, and the two schemas are committed.

NOTE: The TQL-to-fiber execution bridge is wired. The report does not claim a production optimizer execution time.

The evidence files in the results folder are `cases.csv`, `operation_results.csv`, `capability_results.csv`, `sharding_results.csv`, `gap_status.csv`, `mapped_features.csv`, `inventory_features.csv`, `per_test_durations.tsv`, `dataset_manifest.json`, `environment_manifest.json`, `expected/cases.json`, the two frozen schema files, the nine frozen CSV files, and the logs under `logs/` and `logs/final/`.
