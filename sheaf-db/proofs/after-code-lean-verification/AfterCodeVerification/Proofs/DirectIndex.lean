-- Timestamp: 2026-12-21_13-14-30 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 9720512439a2f13cc2d7fe19ba09d6e3fcd52ece
--
-- Proofs/DirectIndex.lean - finite model of DenseMetadataIndex in
-- sheaf-db/crates/sheaf-runtime/src/checklist/sequential_layout.rs.
-- Dense keys use one direct address slot. Sparse keys use the named fallback.

namespace AfterCodeVerification.Proofs.DirectIndex

/-- A small payload set. The constructors are distinct values. -/
inductive Payload where
  | alpha
  | beta
  | gamma
  | delta
deriving DecidableEq, Repr

/-- Largest key that gets a direct address slot. -/
def MAX_DIRECT_SLOTS : Nat := 3

/-- Direct slot table. Slot k holds the payload for key k, or none. -/
def slots : List (Option Payload) :=
  [some Payload.alpha, none, some Payload.gamma, some Payload.delta]

/-- Sparse fallback map. It holds only keys above the direct bound. -/
def fallbackLookup : Nat → Option Payload
  | 10 => some Payload.beta
  | 11 => some Payload.alpha
  | _ => none

/-- Named cause of the fallback. The fallback is never silent. -/
def fallbackReason : Option String :=
  some "largest key 11 exceeds the declared direct address bound 3"

/-- Direct slot lookup. Key k reads slot k when the slot exists. -/
def directSlot (k : Nat) : Option Payload :=
  match (slots.drop k).head? with
  | some slot => slot
  | none => none

/-- Resolve a key. A key above the bound uses only the fallback path. -/
def resolve (k : Nat) : Option Payload :=
  if k ≤ MAX_DIRECT_SLOTS then directSlot k else fallbackLookup k

/-- True when a key must use the fallback path. -/
def usesFallback (k : Nat) : Bool :=
  decide (MAX_DIRECT_SLOTS < k)

/-- Statement 1: a key maps to at most one direct slot. -/
theorem direct_slot_unique (k : Nat) (p q : Payload)
    (hp : directSlot k = some p) (hq : directSlot k = some q) : p = q := by
  rw [hp] at hq
  exact Option.some.inj hq

/-- A present key resolves to the payload stored in its direct slot. -/
theorem present_key_resolves_stored (k : Nat) (p : Payload)
    (hbound : k ≤ MAX_DIRECT_SLOTS) (hslot : directSlot k = some p) :
    resolve k = some p := by
  simp [resolve, hbound, hslot]

/-- Statement 2: key 0 is present and resolves to its stored payload. -/
theorem present_key_resolves_alpha : resolve 0 = some Payload.alpha := by
  decide

/-- Statement 2: key 2 is present and resolves to its stored payload. -/
theorem present_key_resolves_gamma : resolve 2 = some Payload.gamma := by
  decide

/-- An absent key below the bound resolves to none. -/
theorem absent_key_resolves_none (k : Nat)
    (hbound : k ≤ MAX_DIRECT_SLOTS) (hslot : directSlot k = none) :
    resolve k = none := by
  simp [resolve, hbound, hslot]

/-- Statement 3: key 1 has no direct slot and resolves to none. -/
theorem absent_key_one_resolves_none : resolve 1 = none := by
  decide

/-- Statement 4: key 10 is above the bound, so it uses the fallback path. -/
theorem above_bound_uses_fallback : usesFallback 10 = true := by
  decide

/-- Statement 4: a key above the bound never reads a direct slot. -/
theorem above_bound_resolves_fallback_only (k : Nat)
    (h : MAX_DIRECT_SLOTS < k) : resolve k = fallbackLookup k := by
  by_cases hle : k ≤ MAX_DIRECT_SLOTS
  · exact absurd hle (Nat.not_le_of_gt h)
  · simp [resolve, hle]

/-- Statement 4: key 10 resolves through the fallback, not a direct slot. -/
theorem above_bound_resolves_beta : resolve 10 = some Payload.beta := by
  decide

/-- Statement 4: an absent fallback key gives none, not a fake success. -/
theorem above_bound_absent_is_none : resolve 12 = none := by
  decide

/-- Statement 4: a fallback miss is reported as none. -/
theorem fallback_miss_is_none (k : Nat) (h : MAX_DIRECT_SLOTS < k)
    (hmiss : fallbackLookup k = none) : resolve k = none := by
  rw [above_bound_resolves_fallback_only k h, hmiss]

/-- Statement 4: the fallback has a named cause. -/
theorem fallback_is_named :
    fallbackReason = some "largest key 11 exceeds the declared direct address bound 3" := by
  rfl

end AfterCodeVerification.Proofs.DirectIndex
