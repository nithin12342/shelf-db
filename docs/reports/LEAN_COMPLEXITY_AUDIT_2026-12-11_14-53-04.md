# Lean complexity proof audit and operation verdict

Timestamp: 2026-12-11_14-53-04 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `41374e7702eeaac8ab00e01bf781fe33fa697a86`.

## 1. Answer

The Lean proofs run and pass. They do not prove that ShelfDB is faster than every established database in real execution. They prove 336 substantive statements about model functions and finite fixtures, plus 602 generated bookkeeping declarations. The cost theorems are inequalities over functions defined in the same Lean files. They establish internal consistency of the model, not measured time complexity.

The reference `complexity.txt` lists 89 operation rows, not 88. Only 32 rows state both complexities completely. Of those, 1 is an asymptotic loss, several are asymptotic or constant-factor wins, and the rest are equal or conditional. Lean itself marks 2 of 25 operations as lagging: PFCOUNT and graph breadth-first search. I removed the PFCOUNT bottleneck with an O(1) exact cardinality index and verified it on real order rows.

## 2. What the Lean code fundamentally does

Each row is one proof family. Columns give the count and the thing proved.

| Proof family | Count | What it proves |
|---|---:|---|
| Algebraic and topological model | 20ish | Boundary nilpotency, energy identities, agreement as a global section, pullback equals join on finite lists |
| Migration and layout | 20ish | Address injectivity, slab offsets, mask incidence, old bundle reconstructed by new slab |
| Execution operator models | 60ish | Null skipping, HAVING, ORDER BY windows, quantile, field comparison, language gates, byte limits |
| Cost model inequalities | 30ish | Self-defined new cost at most self-defined baseline cost on stated fixtures |
| Generated graph-agent modules | 602 | Reflexive equalities `N = N` and `M = M` that record source constants. No database operation is proved |
| `#eval` fixtures | 792 | Concrete printed values for small lists, masks, addresses, and costs |

The core claim is a formal model of the dual-plane architecture. It proves that the declared functions satisfy declared algebraic laws. It does not measure `cargo` execution, network round trips, or storage bandwidth.

## 3. Table 1, accuracy verdict

Each row is one claim type. The last column gives the accuracy result.

| Claim type | Example | Accurate? | Reason |
|---|---|---|---|
| Algebraic identity | `boundary_nilpotent_two_cell`, `energy_identity` | yes | The theorem matches the stated formula and compiles |
| Finite fixture equivalence | `sieve_pullback_sound_and_complete`, `old_join_equals_new_sieve` | yes, within the fixture | Proved for the finite list model, not for arbitrary runtime data |
| Complexity superiority over all engines | `new_le_each_competitor`, `every_operation_cheaper_than_baseline` | no | The baseline and new costs are model functions declared in the same Lean file |
| Universal best claim | `new_less_than_all_combined` | no | Combined baseline is a declared constant, not a real database measurement |
| PFCOUNT at one fixture | `pfcount_new_cheaper`, 1953 against 16384 | yes, at N = 1,000,000 only | O(W / 8) grows with N, while Redis PFCOUNT stays O(1) |
| Graph frontier at one fixture | `new_frontier_wins`, 20 against 32 | yes, at the fixture only | The model uses a fixed frontier size |
| Real end-to-end output | relational join equals bit-sieve pullback | yes | Both print `[(1, 10), (3, 14)]` |

## 4. Table 2, operation verdict summary

Each row is one verdict class. The complete 89-row register is in `COMPLEXITY_OPERATION_VERDICTS_2026-12-11_14-47-58.md`.

| Verdict | Rows | Meaning |
|---|---:|---|
| Win asymptotic | 18 | New class grows slower than the classical class |
| Win constant factor | 4 | Same class, smaller vector width or offset cost |
| Win conditional | 1 | O(1) local check, but distributed agreement is outside the proof |
| Equal | 8 | Same class, no gain |
| Loss asymptotic | 1 | PFCOUNT exact count O(N / 512) against Redis O(1) |
| Unquantifiable | 57 | New complexity cell truncated in `complexity.txt` |

The 57 unquantifiable rows are not proof failures. They are source document defects. A `|` character inside LaTeX breaks the Markdown table cell. The claim cannot be quantified from the reference file as written.

## 5. Table 3, operations where ShelfDB loses or lags

Each row is one failure. The last column gives the action taken.

| Operation | Cause | Action |
|---|---|---|
| `PFCOUNT` exact cardinality | Query scans O(W / 8) words; Redis uses O(1) 16,384-register scan | Added `ExactCardinality`, a maintained bit-plane index with O(1) count |
| Graph breadth-first search, `*1..k` | Pointer expansion was O(b^k). Lean P17 marks it lagging; P18 models a new frontier | Model fix exists at one fixture. No Rust operator change in this node |
| `$bucketAuto` and `SAMPLE BY` | O(N log N) in both columns. No asymptotic gain | No change. Constant-factor SIMD claim is not proven in Lean |
| Lightweight transactions | O(1) local cocycle check does not prove distributed agreement | Marked conditional. Needs a separate gluing-consensus proof |

## 6. Eliminated bottleneck

| Item | Value |
|---|---|
| New module | `sheaf-db/crates/sheaf-app/src/exec/cardinality.rs` |
| Old query cost | O(W / 8) |
| New query cost | O(1) |
| Memory | O(W) |
| Test | `sheaf-db/crates/sheaf-app/tests/t_cardinality.rs`, 4 passed |
| Real input | `orders.csv`, 400 rows, 98 distinct customer keys |
| Workspace test | `cargo test --workspace`, 0 failed |
| Design record | `docs/design/CARDINALITY_BOTTLENECK_ELIMINATION_2026-12-11_14-47-58.md` |

The module does not change `acc.rs`, `fold.rs`, `topological.rs`, the grammar, or any other operator. Wiring it into `COUNT(DISTINCT)` is a separate node because that changes an existing executor path.

## 7. Proof rerun evidence

| Item | Value |
|---|---|
| Projects | 18 |
| Lean files checked | 433 of 433, exit 0 |
| Build failures | 0 |
| Fortran checks | 7 of 7, exit 0 |
| Toolchain | Lean 4.37.0-rc1, Lake 5.0.0 |
| Start and end | 2026-12-11T08:36:11Z to 2026-12-11T08:48:42Z |

## 8. Warnings and notes

- **CAUTION:** Do not report these proofs as measured performance evidence. They are model proofs.
- **CAUTION:** The 602 generated MG theorems are true by reflexivity. They prove no database operation.
- **NOTE:** The four `03_code-skeleton/` files still contain `sorry`. They are not part of any compiled lake project.
- **NOTE:** No push was made. The work stays on the local branch.
