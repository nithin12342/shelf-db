-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Coverage inventory and master dominance theorem.
--
-- This file lists every operation family that the prover covers, checks the
-- list against the inductive enumeration, and packages the main dominance
-- theorems into one conjunction. The count is machine-checked, so the list
-- cannot silently drop a family.

import ArchitectureROM
import ArchitectureOperations
import ArchitectureSearch
import ArchitectureJoins
import ArchitectureGraph
import ArchitectureConsensus

namespace ArchitectureProver

/-! ## 1. Operation families -/

/-- Every operation family that the architecture prover covers. -/
inductive OpFamily where
  | harvardStep
  | wordTransfer
  | pointLookup
  | fullScan
  | insert
  | delete
  | update
  | metadataRead
  | metadataWrite
  | exactCount
  | aggregate
  | filter
  | window
  | topK
  | sort
  | comparisonSearch
  | join
  | groupBy
  | graphTraversal
  | timeSeriesAppend
  | timeSeriesRange
  | romFetch
  | romTable
  | singleMessage
  | consensusRounds
  | quorumRead
  | replication
  deriving DecidableEq, Repr

/-- The explicit family list. -/
def allFamilies : List OpFamily :=
  [ .harvardStep
  , .wordTransfer
  , .pointLookup
  , .fullScan
  , .insert
  , .delete
  , .update
  , .metadataRead
  , .metadataWrite
  , .exactCount
  , .aggregate
  , .filter
  , .window
  , .topK
  , .sort
  , .comparisonSearch
  , .join
  , .groupBy
  , .graphTraversal
  , .timeSeriesAppend
  , .timeSeriesRange
  , .romFetch
  , .romTable
  , .singleMessage
  , .consensusRounds
  , .quorumRead
  , .replication
  ]

/-- The list has 27 families. -/
theorem allFamilies_length : allFamilies.length = 27 := rfl

/-- Every constructor of `OpFamily` is in the list. -/
theorem allFamilies_complete (op : OpFamily) : op ∈ allFamilies := by
  cases op <;> simp [allFamilies]

/-- Each family maps to its bound theorem names. -/
def boundTheoremNames : OpFamily → String
  | .harvardStep => "harvard_unbeatable_step"
  | .wordTransfer => "wordsFor_capacity, wordsFor_min"
  | .pointLookup => "lookup_reads_key, lookup_time_lower"
  | .fullScan => "scan_unbeatable, read_count_eq"
  | .insert => "write_cost_lower, append_needs_one_write"
  | .delete => "write_cost_lower, delete_needs_one_write"
  | .update => "write_cost_lower"
  | .metadataRead => "metadata_slots_unbeatable"
  | .metadataWrite => "metadata_write_constant"
  | .exactCount => "cardinality_words_unbeatable"
  | .aggregate => "aggregate_reads_all"
  | .filter => "filter_reads_all"
  | .window => "window_reads_all"
  | .topK => "topk_reads_all"
  | .sort => "sort_depth_lower, depth_two_cannot_sort_three"
  | .comparisonSearch => "search_depth_lower, direct_index_beats_comparison_three"
  | .join => "join_output_bound, hash_join_strict"
  | .groupBy => "sensitive_read_count"
  | .graphTraversal => "bfs_vertices_all, bfs_edges_lower"
  | .timeSeriesAppend => "ts_append_one_write, append_writes_count"
  | .timeSeriesRange => "range_reads_exact"
  | .romFetch => "rom_fetch_one_cycle, rom_access_halves_cycles"
  | .romTable => "rom_entry_lower, rom_table_lower"
  | .singleMessage => "reaches_needs_message, silent_node_unknown"
  | .consensusRounds => "chainTo_rounds_lower, chainTo_reaches"
  | .quorumRead => "quorum_intersection_majority"
  | .replication => "one_copy_survives, replication_cost_lower"

/-! ## 2. Master dominance theorems -/

/-- The core bounds hold together: metadata space, cardinality space, scan
reads, and the Harvard step. -/
theorem architecture_core_bounds
    {P : Type} (k : Nat) (other : List (Option P)) (p : P)
    (hslot : other[k]? = some p)
    (key : Nat) (words : List Nat) (hword : containsWord words key = true)
    (N : Nat) (reads : Fin N → Bool) (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hinj : Function.Injective f)
    (fetch read : Bool) :
    (List.replicate (k + 1) (none : Option P)).length ≤ other.length ∧
    (List.replicate (key / 64 + 1) (0 : Nat)).length ≤ words.length ∧
    readCount (scanReads (N := N)) ≤ readCount reads ∧
    stepCycles fetch read ≤ sharedStepCycles fetch read := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · exact metadata_slots_unbeatable k other p hslot
  · exact cardinality_words_unbeatable key words hword
  · exact scan_unbeatable N reads f hdet hinj
  · exact harvard_unbeatable_step fetch read

/-- The operation bounds hold together: write cost, hash join, and graph
traversal. -/
theorem architecture_operation_bounds
    (s final : Nat → Nat) (ws : List (Nat × Nat))
    (hwrite : applyWrites s ws = final) (hne : final ≠ s)
    (N M : Nat) (hN : 2 ≤ N) (hM : 3 ≤ M)
    (V : Nat) (hV : 1 ≤ V) (es : List Unit)
    (hfrontier : frontier V 1 es = V) :
    1 ≤ ws.length ∧ N + M < N * M ∧ V - 1 ≤ es.length := by
  refine ⟨?_, ?_, ?_⟩
  · exact write_cost_lower s final ws hwrite hne
  · exact hash_join_strict N M hN hM
  · exact bfs_edges_lower V hV es hfrontier

/-- The distributed bounds hold together: rounds for a chain and replicas
for durability. -/
theorem architecture_distributed_bounds
    (k r : Nat) (hreach : ReachesIn r (chainTo k) 0 k)
    (f R : Nat) (hR : f < R) :
    k ≤ r ∧ f + 1 ≤ R := by
  refine ⟨?_, ?_⟩
  · exact chainTo_rounds_lower k r hreach
  · exact replication_cost_lower R f hR

/-- The search bound holds with the sort bound. -/
theorem architecture_search_bounds
    (t : Tree) (N : Nat) (hN : N ≤ leafCount t)
    (u : Tree) (M : Nat) (hM : fact M ≤ leafCount u) :
    N ≤ 2 ^ treeDepth t ∧ fact M ≤ 2 ^ treeDepth u := by
  refine ⟨?_, ?_⟩
  · exact search_depth_lower t N hN
  · exact sort_depth_lower u M hM

end ArchitectureProver
