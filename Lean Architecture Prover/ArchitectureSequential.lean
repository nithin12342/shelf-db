-- Timestamp: 2026-12-22_21-08-09 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Sequential byte arena proofs for the ShelfDB architecture.
--
-- The arena holds payload bytes in one contiguous buffer. Metadata entries
-- carry an offset and a length. The proofs show that appending bytes keeps
-- existing slices unchanged, and that appending an entry at the layout end
-- keeps the layout contiguous.

import ArchitectureMetadata

namespace ArchitectureProver

/-- One entry in the sequential arena. -/
structure ArenaEntry where
  key : Nat
  offset : Nat
  length : Nat
  deriving DecidableEq, Repr

/-- A sequential byte arena with one byte buffer and ordered metadata. -/
structure Arena where
  bytes : List Byte
  entries : List ArenaEntry

/-- Extend the byte buffer of an arena without moving any entry. -/
def Arena.appendBytes (a : Arena) (more : List Byte) : Arena :=
  { bytes := a.bytes ++ more, entries := a.entries }

/-- The byte slice named by an arena entry. -/
def Arena.slice (a : Arena) (e : ArenaEntry) : List Byte :=
  (a.bytes.drop e.offset).take e.length

/-- Every metadata entry fits inside the byte buffer. -/
def Arena.InBounds (a : Arena) : Prop :=
  ∀ e ∈ a.entries, e.offset + e.length ≤ a.bytes.length

/-- Metadata keys are sorted in nondecreasing order. -/
def Arena.KeysOrdered (a : Arena) : Prop :=
  SortedNat (a.entries.map ArenaEntry.key)

/-- Entries form a contiguous layout from a start byte position. -/
def ContiguousFrom (start : Nat) : List ArenaEntry → Prop
  | [] => True
  | e :: rest => e.offset = start ∧ ContiguousFrom (e.offset + e.length) rest

/-- The byte position after a layout. -/
def layoutEnd (start : Nat) : List ArenaEntry → Nat
  | [] => start
  | e :: rest => layoutEnd (e.offset + e.length) rest

/-- Appending bytes leaves every existing slice unchanged. -/
theorem arena_append_bytes_slice (a : Arena) (more : List Byte) (e : ArenaEntry)
    (h : e.offset + e.length ≤ a.bytes.length) :
    (Arena.appendBytes a more).slice e = a.slice e := by
  unfold Arena.slice Arena.appendBytes
  have hdrop : (a.bytes ++ more).drop e.offset = a.bytes.drop e.offset ++ more :=
    List.drop_append_of_le_length (by omega)
  rw [hdrop]
  rw [List.take_append_of_le_length]
  rw [List.length_drop]
  omega

/-- Appending bytes keeps every entry in bounds. -/
theorem arena_append_bytes_inBounds (a : Arena) (more : List Byte) (h : a.InBounds) :
    (Arena.appendBytes a more).InBounds := by
  intro e he
  unfold Arena.appendBytes at he
  have hmem : e ∈ a.entries := he
  have hbound := h e hmem
  unfold Arena.appendBytes
  simp only [List.length_append]
  omega

/-- Appending an entry at the layout end keeps the layout contiguous. -/
theorem layoutEnd_append_single (start : Nat) (es : List ArenaEntry) (e : ArenaEntry) :
    layoutEnd start (es ++ [e]) = e.offset + e.length := by
  induction es generalizing start with
  | nil => simp [layoutEnd]
  | cons x xs ih =>
      simp only [List.cons_append, layoutEnd]
      exact ih (x.offset + x.length)

/-- Appending an entry at the layout end extends a contiguous layout. -/
theorem contiguousFrom_append (start : Nat) (es : List ArenaEntry) (e : ArenaEntry)
    (h : ContiguousFrom start es) (hoff : e.offset = layoutEnd start es) :
    ContiguousFrom start (es ++ [e]) := by
  induction es generalizing start with
  | nil =>
      simp [ContiguousFrom] at h ⊢
      exact hoff
  | cons x xs ih =>
      rcases h with ⟨hx, hrest⟩
      simp only [List.cons_append, ContiguousFrom]
      refine ⟨hx, ?_⟩
      exact ih (x.offset + x.length) hrest hoff

/-- Extend an arena with one metadata entry. -/
def Arena.appendEntry (a : Arena) (e : ArenaEntry) : Arena :=
  { bytes := a.bytes, entries := a.entries ++ [e] }

/-- Appending an entry keeps every entry in bounds when the new entry fits. -/
theorem arena_append_entry_inBounds (a : Arena) (e : ArenaEntry)
    (hinb : a.InBounds) (he : e.offset + e.length ≤ a.bytes.length) :
    (a.appendEntry e).InBounds := by
  intro x hx
  unfold Arena.appendEntry at hx
  rw [List.mem_append] at hx
  rcases hx with hx | hx
  · exact hinb x hx
  · simp at hx
    subst hx
    exact he

/-- Appending a key at least as large as every existing key keeps metadata
ordered. -/
theorem arena_append_entry_keysOrdered (a : Arena) (e : ArenaEntry)
    (hkeys : a.KeysOrdered)
    (hlast : ∀ y ∈ a.entries.map ArenaEntry.key, y ≤ e.key) :
    (a.appendEntry e).KeysOrdered := by
  unfold Arena.KeysOrdered at hkeys ⊢
  unfold Arena.appendEntry
  rw [List.map_append]
  simp only [List.map_cons, List.map_nil]
  exact sorted_append_single hkeys hlast

/-- A concrete arena with two contiguous entries. -/
def sampleArena : Arena :=
  { bytes := [1, 2, 3, 4, 5, 6, 7, 8]
    entries :=
      [ { key := 10, offset := 0, length := 4 }
      , { key := 20, offset := 4, length := 4 } ] }

def sampleFirstEntry : ArenaEntry :=
  { key := 10, offset := 0, length := 4 }

theorem sampleArena_inBounds : sampleArena.InBounds := by
  intro e he
  simp [sampleArena] at he
  rcases he with rfl | rfl <;> decide

theorem sampleArena_ordered : sampleArena.KeysOrdered := by
  simp [Arena.KeysOrdered, sampleArena, SortedNat]

theorem sampleArena_contiguous : ContiguousFrom 0 sampleArena.entries := by
  simp [sampleArena, ContiguousFrom]

theorem sampleArena_slice_first :
    sampleArena.slice sampleFirstEntry = [1, 2, 3, 4] := by
  simp [Arena.slice, sampleArena, sampleFirstEntry]

theorem sampleArena_append_preserves_slice :
    (Arena.appendBytes sampleArena [9, 10]).slice sampleFirstEntry = [1, 2, 3, 4] := by
  have h := arena_append_bytes_slice sampleArena [9, 10] sampleFirstEntry (by decide)
  rw [h]
  exact sampleArena_slice_first

end ArchitectureProver
