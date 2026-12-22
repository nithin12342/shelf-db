-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Join bounds.
--
-- A nested-loop join examines every pair of rows, so its cost is the product
-- of the two row counts. A hash join builds a hash table on one side and
-- probes with the other side, so its cost is the sum. For two sides of two
-- or more rows, the sum is smaller than the product. This is the arithmetic
-- core of the join speed claim.

import ArchitectureUnbeatable

namespace ArchitectureProver

/-! ## 1. The Cartesian product -/

/-- Every ordered pair of rows, in order. -/
def product : List Nat → List Nat → List (Nat × Nat)
  | [], _ => []
  | a :: as, B => B.map (fun b => (a, b)) ++ product as B

/-- The product has `|A| * |B|` pairs. -/
theorem product_length (A B : List Nat) :
    (product A B).length = A.length * B.length := by
  induction A with
  | nil => simp [product]
  | cons a as ih =>
      simp only [product, List.length_append, List.length_map, ih]
      rw [List.length_cons, Nat.succ_mul]
      omega

/-! ## 2. Join output bound

The join result is a filter of the product. It can never hold more pairs
than the product. A nested loop must examine all product pairs to be
correct without an index. -/

/-- Equi-join as a filter of the product. -/
def joinFiltered (A B : List Nat) (keyOf : Nat → Nat) : List (Nat × Nat) :=
  (product A B).filter (fun p => keyOf p.1 == keyOf p.2)

/-- The join result is at most the product size. -/
theorem join_output_le_product (A B : List Nat) (keyOf : Nat → Nat) :
    (joinFiltered A B keyOf).length ≤ A.length * B.length := by
  unfold joinFiltered
  rw [← product_length A B]
  exact List.length_filter_le _ _

/-- A join cannot return more pairs than the product of its inputs. -/
theorem join_output_bound (A B : List Nat) (keyOf : Nat → Nat) (R : Nat)
    (h : (joinFiltered A B keyOf).length = R) : R ≤ A.length * B.length := by
  rw [← h]
  exact join_output_le_product A B keyOf

/-! ## 3. Nested loop cost is the product -/

/-- Cost of the nested loop: one comparison per pair. -/
def nestedLoopCost (A B : List Nat) : Nat := A.length * B.length

theorem nested_loop_exact (A B : List Nat) :
    nestedLoopCost A B = A.length * B.length := rfl

/-! ## 4. Hash join cost is the sum -/

/-- Cost of the hash join: one build pass and one probe pass. -/
def hashJoinCost (A B : List Nat) : Nat := A.length + B.length

/-- For two sides of two or more rows, the sum is at most the product. -/
theorem hash_join_beats_nested (N M : Nat) (hN : 2 ≤ N) (hM : 2 ≤ M) :
    N + M ≤ N * M := by
  revert hM
  induction M with
  | zero => intro hM; omega
  | succ k ih =>
      intro hM
      cases k with
      | zero => omega
      | succ j =>
          cases j with
          | zero => omega
          | succ i =>
              have hk : 2 ≤ Nat.succ (Nat.succ i) := by omega
              have hprev : N + Nat.succ (Nat.succ i) ≤
                  N * Nat.succ (Nat.succ i) := ih hk
              have hmul : N * (Nat.succ (Nat.succ (Nat.succ i))) =
                  N * Nat.succ (Nat.succ i) + N :=
                Nat.mul_succ N (Nat.succ (Nat.succ i))
              rw [hmul]
              omega

/-- For three or more rows on the probe side, the sum is strictly smaller. -/
theorem hash_join_strict (N M : Nat) (hN : 2 ≤ N) (hM : 3 ≤ M) :
    N + M < N * M := by
  revert hM
  induction M with
  | zero => intro hM; omega
  | succ k ih =>
      intro hM
      cases k with
      | zero => omega
      | succ j =>
          cases j with
          | zero => omega
          | succ i =>
              cases i with
              | zero => omega
              | succ h =>
                  have hk : 3 ≤ h + 3 := by omega
                  have hprev : N + (h + 3) < N * (h + 3) := ih hk
                  have hmul : N * (h + 4) = N * (h + 3) + N := by
                    rw [show h + 4 = (h + 3) + 1 from rfl, Nat.mul_succ]
                  rw [hmul]
                  omega

/-- The hash join saves work on a concrete pair of five-row sides. -/
theorem hash_join_example : 5 + 5 < 5 * 5 := by decide

end ArchitectureProver
