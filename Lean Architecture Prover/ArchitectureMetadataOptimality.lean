-- Timestamp: 2026-12-23_14-10-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Pure metadata layer optimality proofs for ShelfDB.
--
-- Comparison class: deterministic slot-based metadata layouts over dense keys
-- `0 .. bound` with `Placement` entries.
-- Excluded assumptions: no caches, SIMD lanes, DMA transfers, branch
-- prediction, clock cycles, memory bandwidth, or hardware machine models.
-- Only `ArchitectureMetadata` and `ArchitectureCostModels` are imported.
--
-- This module proves tight two-sided bounds (lower bound + matching direct
-- construction) for resolve slot reads, update slot writes, slot count,
-- explicit sparse fallback, and declared placement-bit space.

import ArchitectureMetadata
import ArchitectureCostModels

namespace ArchitectureProver

/-- Abstract trace of slot accesses performed by one metadata operation. -/
structure MetadataTrace where
  slotReads : List Nat
  slotWrites : List Nat
  deriving DecidableEq, Repr

/-- Two slot tables agree on every key listed in `keys`. -/
def SlotsAgreeOn (s1 s2 : List (Option MetadataEntry)) (keys : List Nat) : Prop :=
  ∀ k, k ∈ keys → s1[k]? = s2[k]?

/-- A deterministic slot-based resolver paired with its access trace.
Soundness requires identical outcomes when two indices share the same bound
and agree on every slot listed in the trace's `slotReads`. -/
structure SlotResolver where
  run : DirectIndex → Nat → ResolveOutcome
  trace : DirectIndex → Nat → MetadataTrace
  sound : ∀ idx1 idx2 key,
    idx1.bound = idx2.bound →
    SlotsAgreeOn idx1.slots idx2.slots (trace idx1 key).slotReads →
    run idx1 key = run idx2 key

/-- Trace of the ShelfDB direct metadata resolver: exactly one slot read. -/
def directResolveTrace (_idx : DirectIndex) (key : Nat) : MetadataTrace :=
  { slotReads := [key], slotWrites := [] }

/-- `resolveDirect` wrapped as a sound `SlotResolver`. -/
def directSlotResolver : SlotResolver where
  run := resolveDirect
  trace := directResolveTrace
  sound := by
    intro idx1 idx2 key hbound hagree
    unfold resolveDirect
    rw [hbound]
    by_cases hk : key < idx2.bound
    · simp only [hk, ite_true]
      have hslot : idx1.slots[key]? = idx2.slots[key]? :=
        hagree key (by simp [directResolveTrace])
      rw [hslot]
    · simp only [hk, ite_false]

/-- Lower bound on resolve slot reads by distinguishability.
If a sound resolver returns a filled entry for `idx` at a dense key `key`,
and the same index with slot `key` cleared returns a different outcome,
then the resolver must read at least one slot. -/
theorem metadata_resolve_reads_lower (r : SlotResolver) (idx : DirectIndex)
    (key : Nat) (e : MetadataEntry)
    (hfilled : r.run idx key = ResolveOutcome.direct e)
    (hempty : r.run { bound := idx.bound, slots := idx.slots.set key none } key ≠
      ResolveOutcome.direct e) :
    1 ≤ (r.trace idx key).slotReads.length := by
  cases hlist : (r.trace idx key).slotReads with
  | nil =>
      have hagree : SlotsAgreeOn idx.slots (idx.slots.set key none)
          (r.trace idx key).slotReads := by
        intro k hk
        rw [hlist] at hk
        cases hk
      have heq := r.sound idx { bound := idx.bound, slots := idx.slots.set key none } key rfl hagree
      rw [hfilled] at heq
      exact absurd heq.symm hempty
  | cons _ _ =>
      simp

/-- Operational tight bound: the direct metadata resolver reads exactly one slot. -/
theorem metadata_resolve_reads_tight (idx : DirectIndex) (key : Nat) :
    (directSlotResolver.trace idx key).slotReads.length = 1 := rfl

/-- `TimeM` step accounting matching the direct resolve trace length. -/
def directResolveTimeM (idx : DirectIndex) (key : Nat) : TimeM ResolveOutcome :=
  TimeM.step (resolveDirect idx key) (directResolveTrace idx key).slotReads.length

theorem directResolveTimeM_eq_one (idx : DirectIndex) (key : Nat) :
    (directResolveTimeM idx key).time = 1 := rfl

/-- Apply a list of `(key, value)` metadata slot writes sequentially. -/
def applySlotWrites :
    List (Option MetadataEntry) → List (Nat × Option MetadataEntry) →
    List (Option MetadataEntry)
  | slots, [] => slots
  | slots, (k, v) :: rest => applySlotWrites (slots.set k v) rest

/-- Zero slot writes leave the metadata slot table unchanged. -/
theorem applySlotWrites_nil (slots : List (Option MetadataEntry)) :
    applySlotWrites slots [] = slots := rfl

/-- Lower bound on update slot writes: any write list that changes the slot
table must contain at least one write. -/
theorem metadata_update_writes_lower
    (slots : List (Option MetadataEntry))
    (ws : List (Nat × Option MetadataEntry))
    (hchg : applySlotWrites slots ws ≠ slots) :
    1 ≤ ws.length := by
  cases ws with
  | nil => exact absurd rfl hchg
  | cons _ _ => simp

/-- Direct metadata update writes one slot at `key`. -/
def updateDirect (idx : DirectIndex) (key : Nat) (entry : Option MetadataEntry) :
    DirectIndex :=
  { bound := idx.bound, slots := idx.slots.set key entry }

/-- Trace of the direct metadata update: exactly one slot write. -/
def directUpdateTrace (_idx : DirectIndex) (key : Nat) : MetadataTrace :=
  { slotReads := [], slotWrites := [key] }

/-- Operational tight bound: the direct metadata update writes exactly one slot. -/
theorem metadata_update_writes_tight (idx : DirectIndex) (key : Nat) :
    (directUpdateTrace idx key).slotWrites.length = 1 := rfl

/-- Applying a single-entry write list produces the exact same slot table
as `updateDirect`. -/
theorem updateDirect_eq_single_apply (idx : DirectIndex) (key : Nat)
    (entry : Option MetadataEntry) :
    (updateDirect idx key entry).slots = applySlotWrites idx.slots [(key, entry)] := rfl

/-- Updating one slot preserves `DirectIndex.WellFormed`. -/
theorem updateDirect_wellFormed (idx : DirectIndex) (key : Nat)
    (entry : Option MetadataEntry) (hwf : idx.WellFormed) :
    (updateDirect idx key entry).WellFormed := by
  unfold DirectIndex.WellFormed updateDirect at *
  simp [hwf]

/-- Lower bound on slot count: any slot table that serves dense key `k`
must hold at least `k + 1` slots. -/
theorem metadata_slots_lower (slots : List (Option MetadataEntry)) (k : Nat)
    (hserves : k < slots.length) :
    k + 1 ≤ slots.length := by
  omega

/-- Tight bound on slot count: a well-formed direct index holds exactly
`bound + 1` slots. -/
theorem metadata_slots_tight (idx : DirectIndex) (hwf : idx.WellFormed) :
    idx.slots.length = idx.bound + 1 := hwf

/-- Explicit sparse fallback: keys at or above `bound` return an explicit
`sparseFallback` and are never reported as `missing`. -/
theorem metadata_fallback_explicit (idx : DirectIndex) (key : Nat)
    (hkey : idx.bound ≤ key) :
    (∃ reasonKey, resolveDirect idx key = ResolveOutcome.sparseFallback reasonKey) ∧
    resolveDirect idx key ≠ ResolveOutcome.missing key :=
  ⟨sparse_fallback_is_explicit idx key hkey,
   sparse_fallback_not_missing idx key hkey⟩

/-- Space used by a direct metadata table in declared placement bits.
`placementBits` is an explicit model parameter, not a hardware assumption. -/
def metadataSpaceBits (idx : DirectIndex) (placementBits : Nat) : Nat :=
  idx.slots.length * placementBits

/-- Space accounting in the `SpaceM` monad for a direct metadata table. -/
def directSpaceM (idx : DirectIndex) (placementBits : Nat) : SpaceM DirectIndex :=
  SpaceM.account idx idx.slots.length (metadataSpaceBits idx placementBits)

/-- Parameterized space bound: a well-formed direct index uses at least
`(bound + 1) * placementBits` declared bits, and attains equality. -/
theorem metadata_space_bound (idx : DirectIndex) (placementBits : Nat)
    (hwf : idx.WellFormed) :
    (idx.bound + 1) * placementBits ≤ metadataSpaceBits idx placementBits ∧
    (directSpaceM idx placementBits).serializedBits =
      (idx.bound + 1) * placementBits := by
  unfold DirectIndex.WellFormed at hwf
  simp [metadataSpaceBits, directSpaceM, SpaceM.account, hwf]

/-- Master theorem for the pure metadata layer optimality model.
Combines dense correctness, explicit sparse fallback, resolve lower and tight
read bounds, update lower and tight write bounds, slot count lower and tight
bounds, and parameterized placement-bit space accounting.
Contains zero hardware predicates. -/
theorem metadata_layer_optimal_master
    (idx : DirectIndex) (denseKey sparseKey : Nat) (e : MetadataEntry)
    (placementBits : Nat)
    (hwf : idx.WellFormed)
    (hdense : denseKey < idx.bound)
    (hslot : idx.slots[denseKey]? = some (some e))
    (hsparse : idx.bound ≤ sparseKey)
    (ws : List (Nat × Option MetadataEntry))
    (hchg : applySlotWrites idx.slots ws ≠ idx.slots) :
    -- 1. Dense resolution correctness.
    resolveDirect idx denseKey = ResolveOutcome.direct e ∧
    -- 2. Explicit sparse fallback (never silent missing).
    ((∃ rk, resolveDirect idx sparseKey = ResolveOutcome.sparseFallback rk) ∧
      resolveDirect idx sparseKey ≠ ResolveOutcome.missing sparseKey) ∧
    -- 3. Resolve read lower bound and tight direct construction.
    (1 ≤ (directSlotResolver.trace idx denseKey).slotReads.length ∧
      (directSlotResolver.trace idx denseKey).slotReads.length = 1) ∧
    -- 4. Update write lower bound and tight direct construction.
    (1 ≤ ws.length ∧
      (directUpdateTrace idx denseKey).slotWrites.length = 1 ∧
      (updateDirect idx denseKey (some e)).WellFormed) ∧
    -- 5. Slot count lower bound and tight well-formed count.
    (denseKey + 1 ≤ idx.slots.length ∧ idx.slots.length = idx.bound + 1) ∧
    -- 6. Parameterized space bound in declared placement bits.
    ((idx.bound + 1) * placementBits ≤ metadataSpaceBits idx placementBits ∧
      (directSpaceM idx placementBits).serializedBits =
        (idx.bound + 1) * placementBits) := by
  refine ⟨resolve_direct_of_slot idx denseKey e hdense hslot,
          metadata_fallback_explicit idx sparseKey hsparse,
          ⟨?_, metadata_resolve_reads_tight idx denseKey⟩,
          ⟨metadata_update_writes_lower idx.slots ws hchg,
           metadata_update_writes_tight idx denseKey,
           updateDirect_wellFormed idx denseKey (some e) hwf⟩,
          ⟨metadata_slots_lower idx.slots denseKey (direct_index_slot_in_range idx hwf denseKey hdense),
           metadata_slots_tight idx hwf⟩,
          metadata_space_bound idx placementBits hwf⟩
  have hfilled : directSlotResolver.run idx denseKey = ResolveOutcome.direct e :=
    resolve_direct_of_slot idx denseKey e hdense hslot
  have hempty : directSlotResolver.run
      { bound := idx.bound, slots := idx.slots.set denseKey none } denseKey ≠
      ResolveOutcome.direct e := by
    have hget : (idx.slots.set denseKey none)[denseKey]? = some none := by
      have hlen : denseKey < idx.slots.length := direct_index_slot_in_range idx hwf denseKey hdense
      simp [hlen]
    simp [directSlotResolver, resolveDirect, hdense, hget]
  exact metadata_resolve_reads_lower directSlotResolver idx denseKey e hfilled hempty

/-- Concrete witness using `sampleDirectIndex` and `sampleEntry` with a
declared 64-bit placement parameter. -/
theorem metadata_optimality_sample :
    sampleDirectIndex.WellFormed ∧
    resolveDirect sampleDirectIndex 0 = ResolveOutcome.direct sampleEntry ∧
    resolveDirect sampleDirectIndex 2 = ResolveOutcome.sparseFallback 2 ∧
    (directSlotResolver.trace sampleDirectIndex 0).slotReads.length = 1 ∧
    (directUpdateTrace sampleDirectIndex 1).slotWrites.length = 1 ∧
    metadataSpaceBits sampleDirectIndex 64 = 192 := by
  refine ⟨sampleDirectIndex_wellFormed,
          sample_direct_resolve,
          sample_sparse_resolve,
          rfl,
          rfl,
          ?_⟩
  decide

end ArchitectureProver
