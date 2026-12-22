-- Timestamp: 2026-12-22_21-08-09 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Master theorems for the consolidated architecture investigation.
--
-- The architecture is recorded as a segment, a direct metadata index, a
-- sequential arena, a shard cover, and a replicated log. The structure master
-- theorem proves every layer invariant together. The cost master theorem
-- restates the benchmark reference separations. The investigation master
-- theorem joins the two results. A concrete architecture witness proves that
-- the assumptions are consistent.

import ArchitectureSpine
import ArchitectureMetadata
import ArchitectureSequential
import ArchitectureSharding
import ArchitectureReplication
import ArchitectureReferenceBenchmark

namespace ArchitectureProver

/-- The consolidated architecture record from the investigation file. -/
structure ConsolidatedArchitecture where
  segment : Segment
  index : DirectIndex
  arena : Arena
  cover : List Shard
  allCells : List Nat
  log : List Delta
  replicas : Nat
  faults : Nat

/-- Every layer invariant holds for the consolidated architecture. -/
def ConsolidatedArchitecture.WellFormed (a : ConsolidatedArchitecture) : Prop :=
  SegmentWellFormed a.segment ∧
  a.index.WellFormed ∧
  a.arena.InBounds ∧
  a.arena.KeysOrdered ∧
  ContiguousFrom 0 a.arena.entries ∧
  CoverComplete a.cover a.allCells ∧
  PairwiseAgree a.cover ∧
  a.faults < a.replicas

/-- The structure claim proved for a well-formed consolidated architecture. -/
def ArchitectureStructureClaim (a : ConsolidatedArchitecture) : Prop :=
  SortedNat a.segment.offsets ∧
  a.segment.offsets.length = a.segment.cells.length ∧
  SortedNat a.segment.index ∧
  a.segment.index.length = a.segment.cells.length ∧
  a.index.slots.length = a.index.bound + 1 ∧
  a.arena.InBounds ∧
  a.arena.KeysOrdered ∧
  ContiguousFrom 0 a.arena.entries ∧
  (∃ g : Section, GlobalSection a.cover g) ∧
  (∀ g1 g2 : Section, GlobalSection a.cover g1 → GlobalSection a.cover g2 →
    ∀ c ∈ a.allCells, g1 c = g2 c) ∧
  ¬ HasConflict a.cover ∧
  1 ≤ survivors a.replicas a.faults

/-- The benchmark cost claim proved by the reference separation theorems. -/
def ArchitectureCostClaim (groups boundary : Nat) (t : Tree) (S m : Nat) : Prop :=
  Separates 1000000 ourDirectCost (rowScanCost lineitemRows) ∧
  Separates 1000000 cachedCountCost (recountCost lineitemRows) ∧
  Separates 1000 (ourHashJoinCost lineitemRows lineitemRows)
    (nestedLoopJoinCost lineitemRows lineitemRows) ∧
  Separates 1000 (preAggCost groups) (fullAggregateCost lineitemRows) ∧
  Separates 1000 (boundaryMessages boundary) (broadcastMessages lineitemRows) ∧
  Separates 90 (csrCost snapVertices snapEdges) (denseMatrixCost snapVertices) ∧
  Separates 20 ourDirectCost (treeDepth t) ∧
  Separates 2 (stepCycles true true) (sharedStepCycles true true) ∧
  Separates 1000 (shardedLatency m) (centralizedLatency (S * m))

/-- Every structural invariant holds together for a well-formed architecture. -/
theorem architecture_structure_master (a : ConsolidatedArchitecture)
    (h : a.WellFormed) : ArchitectureStructureClaim a := by
  rcases h with ⟨hseg, hidx, hinb, hkeys, hcontig, hcover, hagree, hfault⟩
  have hidx' : a.index.slots.length = a.index.bound + 1 := by
    simpa [DirectIndex.WellFormed] using hidx
  refine ⟨?_, ?_, ?_, ?_, hidx', hinb, hkeys, hcontig, ?_, ?_, ?_, ?_⟩
  · exact segment_offsets_sorted a.segment hseg
  · exact segment_offsets_length a.segment hseg
  · exact segment_index_sorted a.segment hseg
  · exact segment_index_length a.segment hseg
  · exact ⟨resolveGlobal a.cover, gluing_exists a.cover hagree⟩
  · intro g1 g2 h1 h2 c hc
    exact gluing_unique a.cover a.allCells hcover g1 g2 h1 h2 c hc
  · exact no_conflicts_of_pairwise a.cover hagree
  · exact survivors_positive a.replicas a.faults hfault

/-- The benchmark cost separations hold together. -/
theorem architecture_cost_master
    (groups boundary : Nat) (hgroups : groups ≤ 6000) (hboundary : boundary ≤ 6000)
    (t : Tree) (ht : lineitemRows ≤ leafCount t)
    (S m : Nat) (hS : 1000 ≤ S) :
    ArchitectureCostClaim groups boundary t S m :=
  reference_separation_master groups boundary hgroups hboundary t ht S m hS

/-- The consolidated architecture investigation holds as one theorem. -/
theorem architecture_investigation_master (a : ConsolidatedArchitecture)
    (h : a.WellFormed)
    (groups boundary : Nat) (hgroups : groups ≤ 6000) (hboundary : boundary ≤ 6000)
    (t : Tree) (ht : lineitemRows ≤ leafCount t)
    (S m : Nat) (hS : 1000 ≤ S) :
    ArchitectureStructureClaim a ∧ ArchitectureCostClaim groups boundary t S m :=
  ⟨architecture_structure_master a h,
    architecture_cost_master groups boundary hgroups hboundary t ht S m hS⟩

/-- A concrete architecture witness that satisfies every layer invariant. -/
def sampleArchitecture : ConsolidatedArchitecture :=
  { segment := sampleSegment
    index := sampleDirectIndex
    arena := sampleArena
    cover := sampleShards
    allCells := [0, 1, 2, 3, 4]
    log := sampleLog
    replicas := 3
    faults := 1 }

theorem sampleArchitecture_wellFormed : sampleArchitecture.WellFormed := by
  refine ⟨sampleSegment_wellFormed, sampleDirectIndex_wellFormed,
    sampleArena_inBounds, sampleArena_ordered, sampleArena_contiguous,
    sampleShards_complete, sampleShards_pairwise, ?_⟩
  decide

theorem sampleArchitecture_proved :
    ArchitectureStructureClaim sampleArchitecture :=
  architecture_structure_master sampleArchitecture sampleArchitecture_wellFormed

end ArchitectureProver
