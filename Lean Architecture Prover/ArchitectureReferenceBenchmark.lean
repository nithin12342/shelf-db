-- Timestamp: 2026-12-22_20-32-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Concrete separation instances at the benchmark data set sizes.
--
-- The constants match the committed benchmark report: 6001215 lineitem rows
-- and the 4039 vertex, 88234 edge SNAP Facebook graph. The theorems instantiate
-- the generic separation lemmas of ArchitectureReference and
-- ArchitectureDeployment.

import ArchitectureReference
import ArchitectureDeployment

namespace ArchitectureProver

/-! ## 1. Benchmark dimensions -/

/-- Row count of the full TPC-H SF1 lineitem table. -/
def lineitemRows : Nat := 6001215

/-- Vertex count of the SNAP Facebook graph. -/
def snapVertices : Nat := 4039

/-- Edge count of the SNAP Facebook graph. -/
def snapEdges : Nat := 88234

/-! ## 2. Concrete separations -/

/-- Direct lookup is at least one million times cheaper than a row scan on
the 6001215 row table. -/
theorem lineitem_direct_scan_gap :
    Separates 1000000 ourDirectCost (rowScanCost lineitemRows) := by
  unfold Separates ourDirectCost rowScanCost lineitemRows
  decide

/-- A cached exact count is at least one million times cheaper than a full
recount on the 6001215 row table. -/
theorem lineitem_cached_recount_gap :
    Separates 1000000 cachedCountCost (recountCost lineitemRows) := by
  unfold Separates cachedCountCost recountCost lineitemRows
  decide

/-- A hash join is at least one thousand times cheaper than a nested-loop join
on two 6001215 row sides. -/
theorem lineitem_join_gap :
    Separates 1000 (ourHashJoinCost lineitemRows lineitemRows)
      (nestedLoopJoinCost lineitemRows lineitemRows) := by
  apply hash_join_gap
  · unfold lineitemRows
    omega
  · unfold lineitemRows
    omega

/-- With at most 6000 groups, pre-aggregation is at least one thousand times
cheaper than a full aggregate scan on the 6001215 row table. -/
theorem lineitem_preagg_gap (groups : Nat) (hgroups : groups ≤ 6000) :
    Separates 1000 (preAggCost groups) (fullAggregateCost lineitemRows) := by
  unfold Separates preAggCost fullAggregateCost lineitemRows
  have h1 := Nat.mul_le_mul_left 1000 hgroups
  have h2 : 1000 * 6000 ≤ 6001215 := by decide
  omega

/-- With at most 6000 boundary cells, the boundary protocol sends at least one
thousand times fewer messages than a full broadcast on 6001215 cells. -/
theorem lineitem_boundary_gap (boundary : Nat) (hboundary : boundary ≤ 6000) :
    Separates 1000 (boundaryMessages boundary) (broadcastMessages lineitemRows) := by
  unfold Separates boundaryMessages broadcastMessages lineitemRows
  have h1 := Nat.mul_le_mul_left 1000 hboundary
  have h2 : 1000 * 6000 ≤ 6001215 - 1 := by decide
  omega

/-- On the SNAP Facebook graph, CSR is at least ninety times cheaper than a
dense `V * V` matrix traversal. -/
theorem snap_csr_dense_gap :
    Separates 90 (csrCost snapVertices snapEdges) (denseMatrixCost snapVertices) := by
  unfold Separates csrCost denseMatrixCost snapVertices snapEdges
  decide

/-- A comparison tree for 6001215 keys needs depth at least 23, because
`2 ^ 22 = 4194304` is below the row count. -/
theorem lineitem_search_depth (t : Tree) (h : lineitemRows ≤ leafCount t) :
    23 ≤ treeDepth t := by
  by_cases hd : 23 ≤ treeDepth t
  · exact hd
  · exfalso
    have hle : treeDepth t ≤ 22 := by omega
    have hpow : 2 ^ treeDepth t ≤ 2 ^ 22 :=
      Nat.pow_le_pow_right (by decide : 0 < 2) hle
    have hlow : lineitemRows ≤ 2 ^ treeDepth t :=
      search_depth_lower t lineitemRows h
    have h22 : 2 ^ 22 = 4194304 := by decide
    unfold lineitemRows at hlow
    omega

/-- The direct read is at least twenty times cheaper than comparison search
for 6001215 keys. -/
theorem lineitem_search_gap (t : Tree) (h : lineitemRows ≤ leafCount t) :
    Separates 20 ourDirectCost (treeDepth t) := by
  have hd := lineitem_search_depth t h
  unfold Separates ourDirectCost
  omega

/-- The modified Harvard fetch plus read step is two times cheaper than the
shared-memory step. -/
theorem lineitem_harvard_gap :
    Separates 2 (stepCycles true true) (sharedStepCycles true true) :=
  harvard_vs_von_neumann_gap

/-! ## 3. Equal-class cases recorded as ties -/

/-- A fused scan and a row store scan have the same model cost. No factor
separation exists for a full scan at this abstraction. -/
theorem fused_scan_row_scan_tie (N : Nat) :
    fusedScanCost N = rowScanCost N := rfl

/-- A fused scan against a two-column columnar scan has a factor of two. -/
theorem fused_scan_two_column_gap (N : Nat) :
    Separates 2 (fusedScanCost N) (columnarScanCost 2 N) := by
  unfold Separates fusedScanCost columnarScanCost
  omega

/-- A direct lookup against a peer direct lookup has a factor of one. No
strict win exists over an equal-class opponent. -/
theorem direct_lookup_tie_peer :
    Separates 1 ourDirectCost peerDirectCost := by
  unfold Separates ourDirectCost peerDirectCost
  decide

/-! ## 4. Master reference separation theorem -/

/-- All benchmark separation results hold together for any grouping with at
most 6000 groups, any boundary count at most 6000, any correct comparison tree
for 6001215 keys, and any shard count of at least 1000. -/
theorem reference_separation_master
    (groups boundary : Nat) (hgroups : groups ≤ 6000) (hboundary : boundary ≤ 6000)
    (t : Tree) (ht : lineitemRows ≤ leafCount t)
    (S m : Nat) (hS : 1000 ≤ S) :
    Separates 1000000 ourDirectCost (rowScanCost lineitemRows) ∧
    Separates 1000000 cachedCountCost (recountCost lineitemRows) ∧
    Separates 1000 (ourHashJoinCost lineitemRows lineitemRows)
      (nestedLoopJoinCost lineitemRows lineitemRows) ∧
    Separates 1000 (preAggCost groups) (fullAggregateCost lineitemRows) ∧
    Separates 1000 (boundaryMessages boundary) (broadcastMessages lineitemRows) ∧
    Separates 90 (csrCost snapVertices snapEdges) (denseMatrixCost snapVertices) ∧
    Separates 20 ourDirectCost (treeDepth t) ∧
    Separates 2 (stepCycles true true) (sharedStepCycles true true) ∧
    Separates 1000 (shardedLatency m) (centralizedLatency (S * m)) := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · exact lineitem_direct_scan_gap
  · exact lineitem_cached_recount_gap
  · exact lineitem_join_gap
  · exact lineitem_preagg_gap groups hgroups
  · exact lineitem_boundary_gap boundary hboundary
  · exact snap_csr_dense_gap
  · exact lineitem_search_gap t ht
  · exact lineitem_harvard_gap
  · exact sharded_latency_gap S m 1000 hS

end ArchitectureProver
