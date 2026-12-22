-- Timestamp: 2026-12-22_21-08-09 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Sharding, gluing, and fan-out proofs for the ShelfDB architecture.
--
-- A cover assigns each cell to one or more shards. If every pair of shards
-- agrees on every overlap cell, then the cover has a global section and no
-- conflict. The global section is unique on every cell of the cover. A
-- four-shard fan-out returns the same filtered rows as the unsharded query.

import ArchitectureSpine

namespace ArchitectureProver

/-- A section maps a cell identifier to an optional value. -/
abbrev Section := Nat → Option Nat

/-- A shard owns a list of cells and a local section. -/
structure Shard where
  cells : List Nat
  values : Section

/-- Two shards agree on every cell that both own. -/
def AgreeOnOverlap (a b : Shard) : Prop :=
  ∀ c, c ∈ a.cells → c ∈ b.cells → a.values c = b.values c

/-- Every pair of shards in a cover agrees on overlaps. -/
def PairwiseAgree (cover : List Shard) : Prop :=
  ∀ a ∈ cover, ∀ b ∈ cover, AgreeOnOverlap a b

/-- The cover includes every cell of the target list. -/
def CoverComplete (cover : List Shard) (allCells : List Nat) : Prop :=
  ∀ c ∈ allCells, ∃ s ∈ cover, c ∈ s.cells

/-- A global section agrees with every shard on its owned cells. -/
def GlobalSection (cover : List Shard) (g : Section) : Prop :=
  ∀ s ∈ cover, ∀ c ∈ s.cells, g c = s.values c

/-- Resolve a cell by taking the first shard that owns it. -/
def resolveGlobal : List Shard → Nat → Option Nat
  | [], _ => none
  | s :: rest, c => if c ∈ s.cells then s.values c else resolveGlobal rest c

/-- Pairwise agreement makes the first-shard resolution match every shard
that owns the cell. -/
theorem resolveGlobal_eq_of_mem (cover : List Shard) (hagree : PairwiseAgree cover)
    (s : Shard) (hs : s ∈ cover) (c : Nat) (hc : c ∈ s.cells) :
    resolveGlobal cover c = s.values c := by
  induction cover with
  | nil => cases hs
  | cons hd tl ih =>
      unfold resolveGlobal
      by_cases hc_hd : c ∈ hd.cells
      · simp only [hc_hd, ite_true]
        rcases List.mem_cons.mp hs with hs_eq | hstl
        · subst hs_eq
          rfl
        · exact hagree hd (by simp) s (List.mem_cons_of_mem hd hstl)
            c hc_hd hc
      · simp only [hc_hd, ite_false]
        rcases List.mem_cons.mp hs with hs_eq | hstl
        · subst hs_eq
          exact absurd hc hc_hd
        · have hagree_tl : PairwiseAgree tl := by
            intro a ha b hb
            exact hagree a (List.mem_cons_of_mem hd ha)
              b (List.mem_cons_of_mem hd hb)
          exact ih hagree_tl hstl

/-- A pairwise-agreeing cover has a global section. -/
theorem gluing_exists (cover : List Shard) (hagree : PairwiseAgree cover) :
    GlobalSection cover (resolveGlobal cover) := by
  intro s hs c hc
  exact resolveGlobal_eq_of_mem cover hagree s hs c hc

/-- A global section is unique on every cell of the universe. -/
theorem gluing_unique (cover : List Shard) (allCells : List Nat)
    (hcover : CoverComplete cover allCells)
    (g1 g2 : Section)
    (h1 : GlobalSection cover g1) (h2 : GlobalSection cover g2) :
    ∀ c ∈ allCells, g1 c = g2 c := by
  intro c hc
  obtain ⟨s, hs, hcs⟩ := hcover c hc
  rw [h1 s hs c hcs, h2 s hs c hcs]

/-- A cover has a conflict when two shards disagree on an overlap cell. -/
def HasConflict (cover : List Shard) : Prop :=
  ∃ a ∈ cover, ∃ b ∈ cover, ∃ c,
    c ∈ a.cells ∧ c ∈ b.cells ∧ a.values c ≠ b.values c

theorem no_conflicts_of_pairwise (cover : List Shard) (h : PairwiseAgree cover) :
    ¬ HasConflict cover := by
  intro hc
  rcases hc with ⟨a, ha, b, hb, c, hca, hcb, hne⟩
  exact hne (h a ha b hb c hca hcb)

theorem pairwise_of_no_conflicts (cover : List Shard) (h : ¬ HasConflict cover) :
    PairwiseAgree cover := by
  intro a ha b hb c hca hcb
  by_cases heq : a.values c = b.values c
  · exact heq
  · exfalso
    exact h ⟨a, ha, b, hb, c, hca, hcb, heq⟩

/-- Rows of a shard list cover the global row list and stay inside it. -/
def ShardRows (rows : List (Nat × Nat)) (shards : List (List (Nat × Nat))) : Prop :=
  (∀ r ∈ rows, ∃ sh ∈ shards, r ∈ sh) ∧
  (∀ sh ∈ shards, ∀ r ∈ sh, r ∈ rows)

/-- A sharded filter returns the same rows as the unsharded filter. -/
theorem sharded_filter_equals_global (rows : List (Nat × Nat))
    (shards : List (List (Nat × Nat))) (h : ShardRows rows shards)
    (p : (Nat × Nat) → Bool) :
    ∀ r, r ∈ List.filter p rows ↔
      ∃ out ∈ shards.map (List.filter p), r ∈ out := by
  intro r
  constructor
  · intro hr
    have hmem : r ∈ rows ∧ p r = true := List.mem_filter.mp hr
    obtain ⟨sh, hsh, hrsh⟩ := h.1 r hmem.1
    refine ⟨List.filter p sh, ?_, ?_⟩
    · exact List.mem_map.mpr ⟨sh, hsh, rfl⟩
    · exact List.mem_filter.mpr ⟨hrsh, hmem.2⟩
  · rintro ⟨out, houtMem, hrout⟩
    obtain ⟨sh, hsh, houtEq⟩ := List.mem_map.mp houtMem
    subst houtEq
    have hrsh : r ∈ sh ∧ p r = true := List.mem_filter.mp hrout
    exact List.mem_filter.mpr ⟨h.2 sh hsh r hrsh.1, hrsh.2⟩

/-- Four shards return the same filtered rows as the unsharded table. -/
theorem four_shard_fanout
    (rows s0 s1 s2 s3 : List (Nat × Nat)) (p : (Nat × Nat) → Bool)
    (hcover : ∀ r ∈ rows, r ∈ s0 ∨ r ∈ s1 ∨ r ∈ s2 ∨ r ∈ s3)
    (hsub0 : ∀ r ∈ s0, r ∈ rows)
    (hsub1 : ∀ r ∈ s1, r ∈ rows)
    (hsub2 : ∀ r ∈ s2, r ∈ rows)
    (hsub3 : ∀ r ∈ s3, r ∈ rows) :
    ∀ r, r ∈ List.filter p rows ↔
      r ∈ List.filter p s0 ∨ r ∈ List.filter p s1 ∨
      r ∈ List.filter p s2 ∨ r ∈ List.filter p s3 := by
  intro r
  constructor
  · intro hr
    have hmem : r ∈ rows ∧ p r = true := List.mem_filter.mp hr
    rcases hcover r hmem.1 with h0 | h1 | h2 | h3
    · exact Or.inl (List.mem_filter.mpr ⟨h0, hmem.2⟩)
    · exact Or.inr (Or.inl (List.mem_filter.mpr ⟨h1, hmem.2⟩))
    · exact Or.inr (Or.inr (Or.inl (List.mem_filter.mpr ⟨h2, hmem.2⟩)))
    · exact Or.inr (Or.inr (Or.inr (List.mem_filter.mpr ⟨h3, hmem.2⟩)))
  · intro hout
    rcases hout with h0 | h1 | h2 | h3
    · have h := List.mem_filter.mp h0
      exact List.mem_filter.mpr ⟨hsub0 r h.1, h.2⟩
    · have h := List.mem_filter.mp h1
      exact List.mem_filter.mpr ⟨hsub1 r h.1, h.2⟩
    · have h := List.mem_filter.mp h2
      exact List.mem_filter.mpr ⟨hsub2 r h.1, h.2⟩
    · have h := List.mem_filter.mp h3
      exact List.mem_filter.mpr ⟨hsub3 r h.1, h.2⟩

/-- A concrete local section shared by the four sample shards. -/
def sampleValue : Nat → Option Nat
  | 0 => some 10
  | 1 => some 20
  | 2 => some 30
  | 3 => some 40
  | 4 => some 50
  | _ => none

def sampleShard0 : Shard := { cells := [0, 1], values := sampleValue }
def sampleShard1 : Shard := { cells := [1, 2], values := sampleValue }
def sampleShard2 : Shard := { cells := [2, 3], values := sampleValue }
def sampleShard3 : Shard := { cells := [3, 4], values := sampleValue }

def sampleShards : List Shard :=
  [sampleShard0, sampleShard1, sampleShard2, sampleShard3]

theorem sampleShards_pairwise : PairwiseAgree sampleShards := by
  intro a ha b hb c hca hcb
  simp [sampleShards] at ha hb
  rcases ha with rfl | rfl | rfl | rfl <;>
  rcases hb with rfl | rfl | rfl | rfl <;> rfl

theorem sampleShards_complete :
    CoverComplete sampleShards [0, 1, 2, 3, 4] := by
  intro c hc
  simp at hc
  rcases hc with rfl | rfl | rfl | rfl | rfl
  · exact ⟨sampleShard0, by simp [sampleShards], by simp [sampleShard0]⟩
  · exact ⟨sampleShard1, by simp [sampleShards], by simp [sampleShard1]⟩
  · exact ⟨sampleShard1, by simp [sampleShards], by simp [sampleShard1]⟩
  · exact ⟨sampleShard2, by simp [sampleShards], by simp [sampleShard2]⟩
  · exact ⟨sampleShard3, by simp [sampleShards], by simp [sampleShard3]⟩

theorem sampleShards_gluing :
    GlobalSection sampleShards (resolveGlobal sampleShards) :=
  gluing_exists sampleShards sampleShards_pairwise

theorem sampleShards_no_conflicts : ¬ HasConflict sampleShards :=
  no_conflicts_of_pairwise sampleShards sampleShards_pairwise

theorem sampleShards_unique (g1 g2 : Section)
    (h1 : GlobalSection sampleShards g1) (h2 : GlobalSection sampleShards g2) :
    ∀ c ∈ [0, 1, 2, 3, 4], g1 c = g2 c :=
  gluing_unique sampleShards [0, 1, 2, 3, 4] sampleShards_complete g1 g2 h1 h2

end ArchitectureProver
