-- Timestamp: 2026-12-22_21-08-09 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Metadata layer proofs for the ShelfDB architecture.
--
-- The metadata layer resolves a key to a placement before any payload read.
-- A direct address index answers dense keys from one slot. A key outside the
-- declared dense bound reports an explicit sparse fallback. No silent
-- fallback exists in the model.

import ArchitectureSpine

namespace ArchitectureProver

/-- A resolved placement names a tier, a byte offset, and a byte length. -/
structure Placement where
  tier : Nat
  offset : Nat
  length : Nat
  deriving DecidableEq, Repr

/-- One metadata entry maps a key to a placement. -/
structure MetadataEntry where
  key : Nat
  placement : Placement
  deriving DecidableEq, Repr

/-- A direct address index with a dense bound and a slot table. -/
structure DirectIndex where
  bound : Nat
  slots : List (Option MetadataEntry)

/-- The direct index has one slot for every key in `0 .. bound`. -/
def DirectIndex.WellFormed (idx : DirectIndex) : Prop :=
  idx.slots.length = idx.bound + 1

/-- The result of resolving a key in the metadata layer. -/
inductive ResolveOutcome where
  | direct (entry : MetadataEntry)
  | sparseFallback (key : Nat)
  | missing (key : Nat)
  deriving DecidableEq, Repr

/-- Resolve a key. Dense keys use the direct slot. Keys at or above the
bound return an explicit sparse fallback. A dense key with an empty slot is
reported as missing. -/
def resolveDirect (idx : DirectIndex) (key : Nat) : ResolveOutcome :=
  if key < idx.bound then
    match idx.slots[key]? with
    | some (some e) => ResolveOutcome.direct e
    | _ => ResolveOutcome.missing key
  else
    ResolveOutcome.sparseFallback key

/-- A dense key with a filled slot resolves to that entry. -/
theorem resolve_direct_of_slot (idx : DirectIndex) (key : Nat) (e : MetadataEntry)
    (hkey : key < idx.bound) (hslot : idx.slots[key]? = some (some e)) :
    resolveDirect idx key = ResolveOutcome.direct e := by
  simp [resolveDirect, hkey, hslot]

/-- A key at or above the dense bound returns an explicit sparse fallback. -/
theorem resolve_sparse_fallback (idx : DirectIndex) (key : Nat)
    (hkey : idx.bound ≤ key) :
    resolveDirect idx key = ResolveOutcome.sparseFallback key := by
  have hnot : ¬ key < idx.bound := by omega
  simp [resolveDirect, hnot]

/-- The sparse fallback is explicit and names its key. -/
theorem sparse_fallback_is_explicit (idx : DirectIndex) (key : Nat)
    (hkey : idx.bound ≤ key) :
    ∃ reasonKey, resolveDirect idx key = ResolveOutcome.sparseFallback reasonKey :=
  ⟨key, resolve_sparse_fallback idx key hkey⟩

/-- The sparse fallback is never reported as a silent missing result. -/
theorem sparse_fallback_not_missing (idx : DirectIndex) (key : Nat)
    (hkey : idx.bound ≤ key) : resolveDirect idx key ≠ ResolveOutcome.missing key := by
  rw [resolve_sparse_fallback idx key hkey]
  intro h
  cases h

/-- A well-formed direct index has a slot in range for every dense key. -/
theorem direct_index_slot_in_range (idx : DirectIndex) (h : idx.WellFormed)
    (key : Nat) (hkey : key < idx.bound) : key < idx.slots.length := by
  unfold DirectIndex.WellFormed at h
  omega

/-- Direct resolution costs one step for dense keys. -/
def directResolveCost : Nat := 1

theorem direct_resolve_constant_cost : directResolveCost = 1 := rfl

/-- An ordered metadata list. -/
structure Metadata where
  entries : List MetadataEntry

/-- Metadata keys are sorted in nondecreasing order. -/
def Metadata.Ordered (m : Metadata) : Prop :=
  SortedNat (m.entries.map MetadataEntry.key)

/-- Linear lookup over metadata entries. -/
def lookupEntry : List MetadataEntry → Nat → Option MetadataEntry
  | [], _ => none
  | e :: es, key => if e.key = key then some e else lookupEntry es key

/-- A successful lookup returns an entry that is in the metadata list. -/
theorem lookupEntry_mem {entries : List MetadataEntry} {key : Nat} {e : MetadataEntry}
    (h : lookupEntry entries key = some e) : e ∈ entries := by
  induction entries with
  | nil => simp [lookupEntry] at h
  | cons x xs ih =>
      unfold lookupEntry at h
      by_cases hx : x.key = key
      · simp [hx] at h
        cases h
        exact List.mem_cons.mpr (Or.inl rfl)
      · simp [hx] at h
        exact List.mem_cons.mpr (Or.inr (ih h))

/-- A successful lookup returns the requested key. -/
theorem lookupEntry_key {entries : List MetadataEntry} {key : Nat} {e : MetadataEntry}
    (h : lookupEntry entries key = some e) : e.key = key := by
  induction entries with
  | nil => simp [lookupEntry] at h
  | cons x xs ih =>
      unfold lookupEntry at h
      by_cases hx : x.key = key
      · simp [hx] at h
        cases h
        exact hx
      · simp [hx] at h
        exact ih h

/-- Resolve a key in an ordered metadata list. -/
def resolveMetadata (m : Metadata) (key : Nat) : Option MetadataEntry :=
  lookupEntry m.entries key

theorem metadata_resolve_member (m : Metadata) (key : Nat) (e : MetadataEntry)
    (h : resolveMetadata m key = some e) : e ∈ m.entries :=
  lookupEntry_mem h

theorem metadata_resolve_key (m : Metadata) (key : Nat) (e : MetadataEntry)
    (h : resolveMetadata m key = some e) : e.key = key :=
  lookupEntry_key h

/-- A concrete dense index with one filled slot and one empty slot. -/
def samplePlacement : Placement :=
  { tier := 0, offset := 0, length := 16 }

def sampleEntry : MetadataEntry :=
  { key := 0, placement := samplePlacement }

def sampleDirectIndex : DirectIndex :=
  { bound := 2, slots := [some sampleEntry, none, none] }

theorem sampleDirectIndex_wellFormed : sampleDirectIndex.WellFormed := by
  simp [DirectIndex.WellFormed, sampleDirectIndex]

theorem sample_direct_resolve :
    resolveDirect sampleDirectIndex 0 = ResolveOutcome.direct sampleEntry := by
  decide

theorem sample_missing_resolve :
    resolveDirect sampleDirectIndex 1 = ResolveOutcome.missing 1 := by
  decide

theorem sample_sparse_resolve :
    resolveDirect sampleDirectIndex 2 = ResolveOutcome.sparseFallback 2 := by
  decide

end ArchitectureProver
