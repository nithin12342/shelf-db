# Architecture Proof Packet and Scaling Evidence

Timestamp: 2026-12-22_21-40-21 +05:30.
Objective: Prove parameterized ShelfDB cost bounds in three cost models and verify the dense point-lookup path with real safe Rust log-log scaling sweeps.

Commit before start: 67bb9c3301c1a1a5c946b9a48af120d914177b20.
Commit after end: 8a9a17047ffe16098a58364378dc6f6afc5ac73d.
The commit after end does not include this conversation record commit.

Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Top commit at record writing: 8a9a17047ffe16098a58364378dc6f6afc5ac73d.

## Modified files

Table 1 answers this question: which file changed and why? Rows are files. Columns are the file, the action, and the objective.

| File | Action | Objective |
|---|---|---|
| `Lean Architecture Prover/ArchitectureCostModels.lean` | Created | Define exact `TimeM`, `IOM`, and `SpaceM` counters and bind laws. |
| `Lean Architecture Prover/ArchitectureSpaceAccounting.lean` | Created | Define four-bucket space accounting and the two-copy counterexample, aligned to the measured 32-byte Rust `Placement`. |
| `Lean Architecture Prover/ArchitecturePointLookup.lean` | Created | Prove parameterized dense point-lookup time, I/O, update, and space bounds. |
| `Lean Architecture Prover/ArchitectureProofPacket.lean` | Created | Join the three cost models, 27-family coverage, and space results. |
| `Lean Architecture Prover/lakefile.lean` | Modified | Register the four new Lean modules in the build roots. |
| `sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs` | Modified | Skip metadata sort when append keeps key order, and add `read_resolved` for the direct payload path. |
| `sheaf-db/crates/sheaf-app/tests/t_architecture_scaling_proof.rs` | Created | Add real safe Rust log-log sweeps for `N`, `d`, and `v_max` with four-bucket accounting. |
| `sheaf-db/results/ARCHITECTURE_SCALING_PROOF_2026-12-22_21-40-21.json` | Created | Record measured wall time, CPU time, block reads, RAM bytes, space buckets, and slopes. |
| `Lean Architecture Prover/README.md` | Modified | Add proof packet module inventory, parameter table, and scaling slopes. |
| `Lean Architecture Prover/ARCHITECTURE_PROOF_PACKET_2026-12-22_21-40-21.md` | Created | Add the timestamped proof packet report with full sweep tables. |

## Test evidence

1. `lake build Prover` in `Lean Architecture Prover`: 47 jobs, exit code 0.
2. `SHEAF_NATIVE_DISABLE=1 cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_checklist_sequential_layout --test t_checklist_direct_metadata -- --nocapture`: 3 tests passed, exit code 0.
3. `SHEAF_NATIVE_DISABLE=1 cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_architecture_scaling_proof -- --nocapture`: 2 tests passed, exit code 0, 19.81 seconds.

The fallback was observed. The named cause is the missing MSVC `link.exe` and the GNU native link failure. The measured path is the safe Rust fallback core.
