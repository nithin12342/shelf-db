# Parallel architecture experiment results

Timestamp: 2026-12-11_15-33-22 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `0967c2a3aa888ffa496449401d72920f187b5d5b`.

## 1. Answer

I executed the confirmed plan. Four parallel experiments produced designs. The Lean proofs for three designs pass. Two isolated Rust operators were implemented and tested on real rows. The combined-stack core is not implemented because the measurement gate is blocked. Named opponents for the changed operations are absent on this host. No result claims a measured win.

## 2. Table 1, gates

Each row is one gate. The last column gives the result.

| Gate | Requirement | Result |
|---|---|---|
| G0, audit | Run all Lean proofs and Fortran checks | pass |
| G1, quantify | State both complexities for 89 rows | fail, 32 complete and 57 unsupported |
| G2, experiments | Four parallel architecture designs | pass |
| G3, proof | Lean bound for each new design | partial, three pass and one stays open |
| G4, measurement | Real prototype beats named opponent | partial. All named opponents are unsupported on this host |
| G5, implementation | Combined-stack core change | blocked on G4. Isolated prototypes only |
| G6, evidence | Commands, output, dataset, commit | pass for the work done |

## 3. Table 2, experiment outcomes

Each row is one sub-agent. The last column gives the decision.

| Agent | Operation family | New bound | Decision |
|---|---|---|---|
| A | Graph BFS, path traversal, anti-join | O(k·n/64 + m) | Proof conditional. Neo4j absent. Not implemented |
| B | PFCOUNT, distinct count, membership | O(1) count, O(1) amortized insert | Proof pass. Redis and Valkey absent. Existing index kept, no wiring |
| C | `$bucketAuto`, window rank, time stride | O(9N+2048+B), O(2N+1) | Proof pass. MongoDB and QuestDB absent. Isolated operators implemented |
| D | Lightweight transactions, gluing agreement | local O(1) check | Conditional win stands. P4, P7, P8 open. Not implemented |

## 4. Table 3, proof evidence

Each row is one new proof module. All modules sit in `tools_work/lp/prof/production/2026-12-11_15-17-15_quantile-stride/01_lean`.

| Module | Theorem | Result |
|---|---|---|
| `QuantileStride.lean` | `radix_le_compare` | pass |
| `QuantileStride.lean` | `stride_le_compare` | pass |
| `QuantileStride.lean` | `bucket_le_compare` | pass |
| `QuantileStride/FrontierA.lean` | `frontier_le_classical`, fixture | pass, bound conditional on hypothesis |
| `QuantileStride/CardinalityB.lean` | `count_le_scan`, `count_le_hll` | pass |

Commands: `lake +leanprover/lean4:v4.37.0-rc1 build` and `lake +leanprover/lean4:v4.37.0-rc1 env lean QuantileStride.lean`. Both exited 0. The printed fixture values are `9002048`, `29000000`, `801`, and `5656`.

## 5. Table 4, implemented isolated operators

Each row is one file added under `crates/sheaf-app/src/exec/`.

| File | Operator | Test | Result |
|---|---|---|---|
| `radix.rs` | Fixed-width radix order, linear quantile, bucket edges | `t_radix_stride.rs` | 4 passed |
| `window_stride.rs` | Monotonic time bucket accumulator | `t_radix_stride.rs` | 4 passed |
| `cardinality.rs` from the earlier node | O(1) exact cardinality | `t_cardinality.rs` | 4 passed |

The tests read `customer.csv`, `orders.csv`, and `lineitem.csv` from `sheaf-db/results/trilateral_same_env_2026-11-29_18-07-30/data_clean`. Every expected value is derived from the same rows through an independent path. `cargo test --workspace` exits 0.

## 6. Table 5, unsupported measurements

Each row is one blocked measurement. The last column names the cause.

| Case | Result | Cause |
|---|---|---|
| Redis PFCOUNT | unsupported | No `redis-server` or `redis-cli` on this host |
| Valkey PFCOUNT | unsupported | No `valkey-server` on this host |
| MongoDB `$bucketAuto` | unsupported | No native binary. Docker daemon stopped |
| QuestDB `SAMPLE BY` | unsupported | No native binary. Docker daemon stopped |
| Neo4j graph BFS | unsupported | No Neo4j runtime. Docker daemon stopped |
| Multi-host transaction RTT | unsupported | One host. No second node |
| Container 1 CPU and 2 GB limit | unsupported | Docker daemon pipe absent |
| PostgreSQL transaction pair | environment gate | Service runs, but `psql -U postgres` needs a password |
| `$bucketAuto` on 1,000,000 real keys | unsupported | The real CSV holds 400 order rows |

## 7. Decision

The end goal is not reached. I will not implement the combined-stack core until a named opponent runs and the measured prototype wins. The design and proof work is complete for agents A, B, and C. Agent D stays open because gluing agreement needs P4, P7, and P8 plus a multi-host measurement.

## 8. Warnings and notes

- **CAUTION:** The Lean theorems compare declared model functions. They are not execution evidence.
- **CAUTION:** The 57 unsupported complexity rows are source defects, not measured losses.
- **NOTE:** The new Rust operators are isolated. They do not change the TQL grammar, the fold, the scan, or any existing aggregate path.
- **NOTE:** No push was made.
