# Exact cardinality bottleneck elimination

Timestamp: 2026-12-11_14-47-58 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `b27495366847c9b43bb1faa928a717ea51f3fce2`.

## 1. Problem

`complexity.txt` claims that exact cardinality costs `O(W / 8)` over bit planes. Redis `PFCOUNT` costs `O(1)`. This is the only operation in the reference whose stated new complexity is asymptotically worse than the established engine.

## 2. Elimination

`crates/sheaf-app/src/exec/cardinality.rs` adds `ExactCardinality`. It stores one bit per integer key and a cached count.

| Operation | Complexity before | Complexity after |
|---|---|---|
| Exact count query | O(W / 8) | O(1) |
| Insert new key | O(1) | O(1) amortized |
| Insert present key | O(1) | O(1) |
| Remove key | O(1) | O(1) |
| Membership test | O(1) | O(1) |
| Memory | O(W) | O(W) |

The count changes only when a bit changes state. A repeated insert or a removal of an absent key returns `false` and leaves the count unchanged. No silent fallback exists. A key that needs a new word grows the index once; that growth is amortized O(1) per insertion.

## 3. Scope guarantee

The module adds a new operator. It does not change `acc.rs`, `fold.rs`, `topological.rs`, the typed local scan, the TQL grammar, or any other query operator. Every existing operation keeps its previous path and its previous complexity. No existing result changes.

## 4. Verification

`crates/sheaf-app/tests/t_cardinality.rs` reads the real `orders.csv` rows in `results/trilateral_same_env_2026-11-29_18-07-30/data_clean`. The expected count comes from the distinct customer keys in those rows, not from a constant in the test.

| Test | Result |
|---|---|
| `exact_count_matches_distinct_real_customer_keys` | pass |
| `repeated_inserts_do_not_change_the_count` | pass |
| `removals_of_real_keys_return_the_count_to_zero` | pass |
| `a_key_that_needs_a_new_word_is_counted_exactly` | pass |
| `cargo test --workspace` | 0 failed |

## 5. Integration boundary

The accelerator is ready as an O(1) index. Wiring it into `COUNT(DISTINCT)` would replace the current hash-set path in `acc.rs`. That is a separate node because it changes an existing executor path and needs its own equivalence test. This node only removes the bottleneck as a standalone operator, so the no-collateral-damage rule holds.

## 6. Warnings and notes

- **NOTE:** Exactness is preserved. The index never uses a probabilistic sketch.
- **NOTE:** Keys must fit in `u64`. A negative or non-integer key is outside this operator and is not silently converted.
- **NOTE:** This change was not pushed. The user did not ask for a push in this task.
