-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Comparison search and sort lower bounds.
--
-- A comparison algorithm is a binary decision tree. A tree of depth `d` has
-- at most `2 ^ d` leaves. A correct search over `N` keys needs at least `N`
-- leaves. A correct sort of `N` keys needs at least `N!` leaves. These are
-- information limits, so they hold for every architecture.
--
-- The direct metadata index answers in one read. The decision-tree bound
-- shows that comparison search cannot match it for three or more keys.

import ArchitectureUnbeatable

namespace ArchitectureProver

/-! ## 1. Binary decision tree -/

/-- A binary decision tree. A leaf holds an answer. -/
inductive Tree where
  | leaf (label : Nat)
  | node (left right : Tree)

/-- Number of leaves. -/
def leafCount : Tree → Nat
  | .leaf _ => 1
  | .node l r => leafCount l + leafCount r

/-- Longest path from the root to a leaf. -/
def treeDepth : Tree → Nat
  | .leaf _ => 0
  | .node l r => 1 + max (treeDepth l) (treeDepth r)

/-- A tree of depth `d` has at most `2 ^ d` leaves. -/
theorem leafCount_le_pow_depth (t : Tree) :
    leafCount t ≤ 2 ^ treeDepth t := by
  induction t with
  | leaf _ => simp [leafCount, treeDepth]
  | node l r ihl ihr =>
      have hl : 2 ^ treeDepth l ≤ 2 ^ max (treeDepth l) (treeDepth r) :=
        Nat.pow_le_pow_right (by decide) (Nat.le_max_left _ _)
      have hr : 2 ^ treeDepth r ≤ 2 ^ max (treeDepth l) (treeDepth r) :=
        Nat.pow_le_pow_right (by decide) (Nat.le_max_right _ _)
      have hsum : 2 ^ treeDepth l + 2 ^ treeDepth r ≤
          2 * 2 ^ max (treeDepth l) (treeDepth r) := by
        have h := Nat.add_le_add hl hr
        omega
      have hpow : 2 ^ (1 + max (treeDepth l) (treeDepth r)) =
          2 * 2 ^ max (treeDepth l) (treeDepth r) := by
        rw [Nat.add_comm, Nat.pow_succ, Nat.mul_comm]
      simp only [leafCount, treeDepth]
      calc leafCount l + leafCount r
          ≤ 2 ^ treeDepth l + 2 ^ treeDepth r := Nat.add_le_add ihl ihr
        _ ≤ 2 * 2 ^ max (treeDepth l) (treeDepth r) := hsum
        _ = 2 ^ (1 + max (treeDepth l) (treeDepth r)) := hpow.symm

/-- A correct search tree with at least `N` leaves needs `N ≤ 2 ^ depth`. -/
theorem search_depth_lower (t : Tree) (N : Nat) (h : N ≤ leafCount t) :
    N ≤ 2 ^ treeDepth t :=
  Nat.le_trans h (leafCount_le_pow_depth t)

/-- A depth-one tree has at most two leaves. It cannot separate three keys. -/
theorem depth_one_cannot_distinguish_three (t : Tree) (h : 3 ≤ leafCount t) :
    2 ≤ treeDepth t := by
  have h3 : 3 ≤ 2 ^ treeDepth t := Nat.le_trans h (leafCount_le_pow_depth t)
  cases hd : treeDepth t with
  | zero => rw [hd] at h3; simp at h3
  | succ k =>
      cases k with
      | zero => rw [hd] at h3; simp at h3
      | succ j => omega

/-- The direct index needs one read. Comparison search needs two levels for
three keys. The direct index is strictly faster. -/
theorem direct_index_beats_comparison_three (t : Tree) (h : 3 ≤ leafCount t) :
    (1 : Nat) < treeDepth t := by
  have h2 := depth_one_cannot_distinguish_three t h
  omega

/-! ## 2. Sort lower bound -/

/-- Factorial, used as the number of input orders. -/
def fact : Nat → Nat
  | 0 => 1
  | n + 1 => (n + 1) * fact n

theorem fact_three : fact 3 = 6 := by decide

/-- A correct sort of `N` keys needs at least `N!` leaves. -/
theorem sort_depth_lower (t : Tree) (N : Nat) (h : fact N ≤ leafCount t) :
    fact N ≤ 2 ^ treeDepth t :=
  Nat.le_trans h (leafCount_le_pow_depth t)

/-- A tree of depth two has at most four leaves. It cannot sort three keys,
because three keys have six orders. -/
theorem depth_two_cannot_sort_three (t : Tree) (h : 6 ≤ leafCount t) :
    3 ≤ treeDepth t := by
  have h6 : 6 ≤ 2 ^ treeDepth t := Nat.le_trans h (leafCount_le_pow_depth t)
  cases hd : treeDepth t with
  | zero => rw [hd] at h6; simp at h6
  | succ k =>
      cases k with
      | zero => rw [hd] at h6; simp at h6
      | succ j =>
          cases j with
          | zero => rw [hd] at h6; simp at h6
          | succ i => omega

/-- The sort bound grows with the number of keys. -/
theorem fact_two_lt_three : fact 2 < fact 3 := by decide

end ArchitectureProver
