-- Timestamp: 2026-12-22_20-32-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Reference architecture models and separation theorems.
--
-- This file defines the cost models of the competing architecture families:
-- row store scan, column store scan, comparison index, nested-loop join,
-- dense graph matrix, full recount, and centralized execution. It then proves
-- factor separations between the ShelfDB cost model and each reference model.
--
-- Every theorem is a statement about the named model. It does not name a
-- product and it does not claim a wall-clock measurement.

import ArchitectureROM
import ArchitectureSearch
import ArchitectureJoins
import ArchitectureGraph

namespace ArchitectureProver

/-! ## 1. Reference architecture families -/

/-- The competing architecture families used as reference models. -/
inductive RefArch where
  | rowStore
  | columnStore
  | comparisonIndex
  | nestedLoop
  | denseGraph
  | fullRecount
  | centralized
  deriving DecidableEq, Repr

/-- A factor separation: `theirs` costs at least `factor` times `ours`. -/
def Separates (factor ours theirs : Nat) : Prop :=
  factor * ours ≤ theirs

theorem separates_mono {factor ours theirs : Nat} (hf : 1 ≤ factor)
    (h : Separates factor ours theirs) : ours ≤ theirs := by
  unfold Separates at h
  have h1 : 1 * ours ≤ factor * ours := Nat.mul_le_mul_right ours hf
  rw [Nat.one_mul] at h1
  omega

/-! ## 2. Cost models for each reference family -/

/-- ShelfDB direct metadata slot read: one step. -/
def ourDirectCost : Nat := 1

/-- Row store point read without a direct index: full scan of `N` rows. -/
def rowScanCost (N : Nat) : Nat := N

/-- ShelfDB cached exact cardinality read: one step. -/
def cachedCountCost : Nat := 1

/-- Reference full recount: scan `N` keys. -/
def recountCost (N : Nat) : Nat := N

/-- ShelfDB pre-aggregated group read: one entry per group. -/
def preAggCost (groups : Nat) : Nat := groups

/-- Reference aggregate without pre-aggregation: scan `N` rows. -/
def fullAggregateCost (N : Nat) : Nat := N

/-- ShelfDB hash join: one build pass plus one probe pass. -/
def ourHashJoinCost (A B : Nat) : Nat := A + B

/-- Reference nested-loop join: one comparison per pair. -/
def nestedLoopJoinCost (A B : Nat) : Nat := A * B

/-- ShelfDB incidence compressed sparse row traversal: offsets plus edges. -/
def csrCost (V E : Nat) : Nat := V + 2 * E

/-- Reference dense adjacency matrix traversal: `V * V` entries. -/
def denseMatrixCost (V : Nat) : Nat := V * V

/-- ShelfDB fused cellular scan: one cell read per row. -/
def fusedScanCost (N : Nat) : Nat := N

/-- Reference columnar scan: one read per column per row. -/
def columnarScanCost (cols N : Nat) : Nat := cols * N

/-- A peer that also uses a direct slot read. -/
def peerDirectCost : Nat := 1

/-! ## 3. Direct lookup against a row store scan -/

/-- A direct slot read beats a row store scan by any factor `k` up to `N`. -/
theorem direct_lookup_gap (N k : Nat) (h : k ≤ N) :
    Separates k ourDirectCost (rowScanCost N) := by
  unfold Separates ourDirectCost rowScanCost
  omega

/-- A cached exact count beats a full recount by any factor `k` up to `N`. -/
theorem cached_count_gap (N k : Nat) (h : k ≤ N) :
    Separates k cachedCountCost (recountCost N) := by
  unfold Separates cachedCountCost recountCost
  omega

/-! ## 4. Pre-aggregation against a full scan -/

/-- When there are at least `k` rows per group, the pre-aggregated read is at
least `k` times cheaper than a full aggregate scan. -/
theorem preagg_gap (N groups k : Nat) (h : k * groups ≤ N) :
    Separates k (preAggCost groups) (fullAggregateCost N) := by
  unfold Separates preAggCost fullAggregateCost
  exact h

/-! ## 5. Hash join against a nested-loop join -/

/-- For sides of at least `2 * k` rows, the hash join sum is at least `k`
times cheaper than the nested-loop product. -/
theorem hash_join_gap (A B k : Nat) (hA : 2 * k ≤ A) (hB : 2 * k ≤ B) :
    Separates k (ourHashJoinCost A B) (nestedLoopJoinCost A B) := by
  unfold Separates ourHashJoinCost nestedLoopJoinCost
  by_cases h : A ≤ B
  · have h1 : (2 * k) * B ≤ A * B := Nat.mul_le_mul_right B hA
    have h2 : k * A + k * B ≤ (2 * k) * B := by
      have h3 : k * A ≤ k * B := Nat.mul_le_mul_left k h
      have h4 : (2 * k) * B = k * B + k * B := by
        rw [Nat.two_mul, Nat.add_mul]
      omega
    have h5 : k * (A + B) = k * A + k * B := Nat.mul_add k A B
    omega
  · have hle : B ≤ A := by omega
    have h1 : A * (2 * k) ≤ A * B := Nat.mul_le_mul_left A hB
    have h2 : k * A + k * B ≤ A * (2 * k) := by
      have h3 : k * B ≤ k * A := Nat.mul_le_mul_left k hle
      have h4 : A * (2 * k) = k * A + k * A := by
        rw [Nat.two_mul, Nat.mul_add, Nat.mul_comm A k]
      omega
    have h5 : k * (A + B) = k * A + k * B := Nat.mul_add k A B
    omega

/-! ## 6. Fused scan against a columnar scan -/

/-- A fused cellular scan reads one cell per row. A columnar scan reads one
entry per selected column per row. With `k` or more selected columns, the
fused scan is at least `k` times cheaper. -/
theorem fused_vs_columnar_gap (N cols k : Nat) (hcols : k ≤ cols) :
    Separates k (fusedScanCost N) (columnarScanCost cols N) := by
  unfold Separates fusedScanCost columnarScanCost
  exact Nat.mul_le_mul_right N hcols

/-- With one or more columns, the fused scan is never worse. -/
theorem fused_vs_columnar_no_worse (N cols : Nat) (hcols : 1 ≤ cols) :
    fusedScanCost N ≤ columnarScanCost cols N := by
  unfold fusedScanCost columnarScanCost
  have h := Nat.mul_le_mul_right N hcols
  rw [Nat.one_mul] at h
  exact h

/-! ## 7. Dense graph matrix against CSR -/

/-- If a graph of `V` vertices and `E` edges is sparse enough that `k` times
the CSR cost fits in `V * V`, then CSR beats the dense matrix by `k`. -/
theorem csr_vs_dense_gap (V E k : Nat) (h : k * (V + 2 * E) ≤ V * V) :
    Separates k (csrCost V E) (denseMatrixCost V) := by
  unfold Separates csrCost denseMatrixCost
  exact h

/-! ## 8. Direct index against comparison search -/

/-- A comparison tree with `N` leaves needs depth `d` with `N ≤ 2 ^ d`.
If the depth is at least `k`, the direct read is `k` times cheaper. -/
theorem direct_vs_comparison_gap (t : Tree) (k : Nat) (h : k ≤ treeDepth t) :
    Separates k ourDirectCost (treeDepth t) := by
  unfold Separates ourDirectCost
  omega

/-! ## 9. Modified Harvard against von Neumann -/

/-- One overlapped fetch plus read costs one cycle. The shared-memory step
costs two. The separation factor is two. -/
theorem harvard_vs_von_neumann_gap :
    Separates 2 (stepCycles true true) (sharedStepCycles true true) := by
  unfold Separates stepCycles sharedStepCycles
  decide

/-- A read-only fetch with no data read costs one cycle on both machines. -/
theorem read_only_no_gap :
    stepCycles false false = sharedStepCycles false false := by
  decide

/-! ## 10. Limits of the model -/

/-- A peer that also uses a direct slot read ties our direct read. No strict
win exists over every model. -/
theorem no_strict_win_over_direct_peer : ¬ (ourDirectCost < peerDirectCost) := by
  decide

/-- A factor separation of zero is never useful. -/
theorem zero_factor_trivial (ours theirs : Nat) :
    Separates 0 ours theirs := by
  unfold Separates
  simp

end ArchitectureProver
