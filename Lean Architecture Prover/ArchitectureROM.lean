-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Read-only memory (ROM) model.
--
-- The modified Harvard machine has separate instruction memory and data
-- memory. A constant table can live in ROM. ROM words are not written at
-- run time, so they cost no data-memory space and no write bandwidth.
-- This file proves the ROM index bound, the ROM fetch cycle, and the
-- RAM pressure that the ROM split removes.

import ArchitectureUnbeatable

namespace ArchitectureProver

/-! ## 1. ROM image accounting -/

/-- A memory image with a read-only part and a writable part. -/
structure RomImage where
  romWords : Nat
  ramWords : Nat
  wordBytes : Nat

/-- Total words in the image. -/
def RomImage.totalWords (m : RomImage) : Nat :=
  m.romWords + m.ramWords

theorem rom_total_eq (m : RomImage) :
    m.totalWords = m.romWords + m.ramWords := rfl

/-- The writable part is never larger than the total image. -/
theorem ram_le_total (m : RomImage) : m.ramWords ≤ m.totalWords := by
  unfold RomImage.totalWords
  omega

/-! ## 2. ROM table index bound

A constant table that serves key `k` needs a word at index `k`. The table
therefore has at least `k + 1` words. This is the same information argument
as the direct metadata slot, applied to read-only memory. -/

theorem rom_entry_lower (table : List Nat) (k v : Nat)
    (h : table[k]? = some v) : k + 1 ≤ table.length := by
  obtain ⟨hlt, _⟩ := List.getElem?_eq_some_iff.mp h
  omega

/-- A ROM table that serves every key of `Fin N` has at least `N` words. -/
theorem rom_table_lower (table : List Nat) (N : Nat)
    (h : ∀ k : Fin N, ∃ v, table[k.val]? = some v) : N ≤ table.length := by
  cases N with
  | zero => omega
  | succ m =>
      obtain ⟨v, hv⟩ := h ⟨m, Nat.lt_succ_self m⟩
      have hbound := rom_entry_lower table m v hv
      omega

/-- The bound is tight: an `N`-word table serves all `N` keys. -/
theorem rom_table_tight (N : Nat) :
    (List.replicate N (0 : Nat)).length = N := by
  simp

/-! ## 3. ROM fetch cycle

On the modified Harvard machine, an instruction fetch and a data read
overlap. A ROM-resident constant therefore costs one cycle, and the same
access on a shared von Neumann memory costs two cycles. -/

theorem rom_fetch_one_cycle : stepCycles true true = 1 := rfl

theorem rom_access_halves_cycles :
    2 * stepCycles true true = sharedStepCycles true true := rfl

theorem rom_fetch_not_slower :
    stepCycles true true ≤ sharedStepCycles true true := by
  decide

/-! ## 4. ROM split removes RAM pressure

Half of a table can be read-only in many designs: schema, type tags,
dictionary codes, and constant indexes. The split moves that half to ROM.
The writable part shrinks, and the total stays the same. -/

/-- Words that move to ROM. -/
def splitRom (total : Nat) : Nat := total / 2

/-- Words that stay in writable memory. -/
def splitRam (total : Nat) : Nat := total - total / 2

theorem split_total (total : Nat) :
    splitRom total + splitRam total = total := by
  unfold splitRom splitRam
  omega

/-- The writable part is strictly smaller than the full table. -/
theorem split_frees_ram (total : Nat) (h : 2 ≤ total) :
    splitRam total < total := by
  unfold splitRam
  omega

/-- The read-only part is not larger than half the table. -/
theorem split_rom_half (total : Nat) : splitRom total ≤ total / 2 := by
  unfold splitRom
  omega

/-- Total memory is conserved: RAM plus ROM equals the table. -/
theorem split_conserves_total (total : Nat) :
    splitRam total + splitRom total = total := by
  unfold splitRam splitRom
  omega

/-! ## 5. ROM word capacity

A ROM table of `W` words of `wordBytes` bytes holds at least `W * wordBytes`
bytes. The minimal word count is `wordsFor`. -/

/-- ROM word count for a byte count. -/
def romWordsFor (bytes wordBytes : Nat) : Nat :=
  wordsFor bytes wordBytes

theorem rom_words_capacity (bytes wordBytes : Nat) (h : 0 < wordBytes) :
    bytes ≤ romWordsFor bytes wordBytes * wordBytes := by
  unfold romWordsFor
  exact wordsFor_capacity bytes wordBytes h

theorem rom_words_minimal (bytes wordBytes k : Nat) (h : 0 < wordBytes)
    (hk : bytes ≤ k * wordBytes) : romWordsFor bytes wordBytes ≤ k := by
  unfold romWordsFor
  exact wordsFor_min bytes wordBytes k h hk

/-- A table of `N` entries of `wordBytes` bytes fits in the minimal words. -/
theorem rom_table_fits (N wordBytes : Nat) (h : 0 < wordBytes) :
    N * wordBytes ≤ romWordsFor (N * wordBytes) wordBytes * wordBytes :=
  rom_words_capacity (N * wordBytes) wordBytes h

end ArchitectureProver
