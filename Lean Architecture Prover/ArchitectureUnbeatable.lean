-- Timestamp: 2026-12-22_19-50-45 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Unbeatability: for an operation with a proven lower bound, a structure
-- that meets the bound is at least as good as every other structure.
-- No architecture can do better. This is the strongest true form of
-- "beats every architecture". A strict win is impossible when the bound
-- is tight, because every optimal architecture ties it.

import ArchitectureOptimality

namespace ArchitectureProver

/-! ## 1. Generic unbeatability -/

/-- If `lower` is a lower bound and `ours` meets it, then `ours` is at most
any other cost. -/
theorem meets_lower_bound_dominates (ours lower theirs : Nat)
    (hTheirs : lower ≤ theirs) (hOurs : ours = lower) : ours ≤ theirs := by
  omega

/-! ## 2. Metadata layer -/

/-- The direct metadata allocation has no larger size than any slot table
that serves key `k`. This covers every architecture, not one opponent. -/
theorem metadata_slots_unbeatable {P : Type} (k : Nat) (other : List (Option P))
    (p : P) (h : other[k]? = some p) :
    (List.replicate (k + 1) (none : Option P)).length ≤ other.length := by
  rw [direct_slot_space_tight]
  exact direct_slot_space_lower other k p h

/-- The bit-plane allocation has no more words than any structure that
stores key `k`. -/
theorem cardinality_words_unbeatable (k : Nat) (other : List Nat)
    (h : containsWord other k = true) :
    (List.replicate (k / 64 + 1) (0 : Nat)).length ≤ other.length := by
  rw [cardinality_space_tight]
  exact cardinality_space_lower other k h

/-! ## 3. Sequential scan -/

/-- The sequential scan reads no more words than any correct algorithm, on
any architecture. The bound is the information limit. -/
theorem scan_unbeatable (N : Nat) (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hinj : Function.Injective f) :
    readCount (scanReads (N := N)) ≤ readCount reads := by
  rw [scan_read_count, read_count_eq reads f hdet hinj]
  omega
/-! ## 4. Modified Harvard against von Neumann -/

/-- One modified Harvard step is never worse than one von Neumann step. -/
theorem harvard_unbeatable_step (fetch read : Bool) :
    stepCycles fetch read ≤ sharedStepCycles fetch read :=
  harvard_not_slower_than_shared fetch read

/-- A distributed node pays its local step cost plus the message cost. -/
def nodeCost (fetch read : Bool) (messages : Nat) : Cost :=
  stepCycles fetch read + messages

/-- More messages never lower the node cost. -/
theorem node_cost_mono_messages (fetch read : Bool) (m1 m2 : Nat) (h : m1 ≤ m2) :
    nodeCost fetch read m1 ≤ nodeCost fetch read m2 := by
  unfold nodeCost
  exact Nat.add_le_add_left h _

/-- A node that needs knowledge from another node needs at least one
message. This is the distributed lower bound. -/
theorem distributed_node_lower {msgs : List (Nat × Nat)} {a b : Nat}
    (hne : a ≠ b) (h : Reaches msgs a b) : 1 ≤ msgs.length :=
  reaches_needs_message hne h

end ArchitectureProver
