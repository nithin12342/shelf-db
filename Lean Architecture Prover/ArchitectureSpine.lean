-- Timestamp: 2026-12-22_21-08-09 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Mathematical spine of the ShelfDB architecture.
--
-- This file defines the cellular cell, stalk, segment, sorted offset and
-- index invariants, and the down-closed incidence rule recorded in the
-- consolidated architecture investigation file. It proves the structural
-- invariants and gives a concrete well-formed segment witness.

namespace ArchitectureProver

/-- A byte value. Bytes are natural numbers in the abstract model. -/
abbrev Byte := Nat

/-- A stalk carries a discrete part and a continuous part. -/
structure Stalk where
  discrete : Nat
  continuous : Nat
  deriving DecidableEq, Repr

/-- A cell has a numeric identifier, a stalk, and a boundary list. -/
structure Cell where
  id : Nat
  stalk : Stalk
  boundaries : List Nat
  deriving DecidableEq, Repr

/-- A morphism matches a source discrete dimension and a target continuous
dimension. -/
structure Morphism where
  source : Cell
  target : Cell
  discreteDim : Nat
  continuousDim : Nat
  sourceMatches : source.stalk.discrete = discreteDim
  targetMatches : target.stalk.continuous = continuousDim

/-- The signature pair of a morphism. -/
def Morphism.signature (m : Morphism) : Nat × Nat :=
  (m.discreteDim, m.continuousDim)

/-- A morphism keeps its declared endpoint dimensions. -/
theorem morphism_endpoints (m : Morphism) :
    m.source.stalk.discrete = m.discreteDim ∧
    m.target.stalk.continuous = m.continuousDim :=
  ⟨m.sourceMatches, m.targetMatches⟩

/-- A list of natural numbers is sorted in nondecreasing order. -/
def SortedNat : List Nat → Prop
  | [] => True
  | [_] => True
  | x :: y :: rest => x ≤ y ∧ SortedNat (y :: rest)

theorem sorted_nil : SortedNat [] := trivial

theorem sorted_single (x : Nat) : SortedNat [x] := trivial

theorem sorted_tail {x : Nat} {xs : List Nat} (h : SortedNat (x :: xs)) :
    SortedNat xs := by
  cases xs with
  | nil => trivial
  | cons y ys => exact h.2

/-- In a sorted list, the head is at most every member of the tail. -/
theorem sorted_head_le_mem {x : Nat} {xs : List Nat} (h : SortedNat (x :: xs)) :
    ∀ y, y ∈ xs → x ≤ y := by
  induction xs generalizing x with
  | nil => intro y hy; cases hy
  | cons z zs ih =>
      intro y hy
      have hx : x ≤ z := h.1
      rcases List.mem_cons.mp hy with rfl | hmem
      · exact hx
      · have htail : SortedNat (z :: zs) := h.2
        exact Nat.le_trans hx (ih htail y hmem)

/-- Appending one value at least as large as every member keeps the list
sorted. -/
theorem sorted_append_single {xs : List Nat} {x : Nat}
    (h : SortedNat xs) (hlast : ∀ y ∈ xs, y ≤ x) :
    SortedNat (xs ++ [x]) := by
  induction xs generalizing x with
  | nil => simp [SortedNat]
  | cons y ys ih =>
      cases ys with
      | nil =>
          have hyx : y ≤ x := hlast y (by simp)
          simp only [List.singleton_append, SortedNat]
          exact ⟨hyx, trivial⟩
      | cons z zs =>
          have hyz : y ≤ z := h.1
          have htail : SortedNat (z :: zs) := h.2
          have hlastTail : ∀ w ∈ z :: zs, w ≤ x := by
            intro w hw
            exact hlast w (List.mem_cons_of_mem y hw)
          have hih := ih htail hlastTail
          simp only [List.cons_append, SortedNat]
          exact ⟨hyz, hih⟩

/-- A binary segment stores cells, byte offsets, and an index. -/
structure Segment where
  cells : List Cell
  offsets : List Nat
  index : List Nat

/-- The offset list is sorted and has one entry per cell. -/
def OffsetsWellFormed (s : Segment) : Prop :=
  SortedNat s.offsets ∧ s.offsets.length = s.cells.length

/-- The index list is sorted and has one entry per cell. -/
def IndexWellFormed (s : Segment) : Prop :=
  SortedNat s.index ∧ s.index.length = s.cells.length

/-- A segment is well formed when offsets and index match the cells. -/
def SegmentWellFormed (s : Segment) : Prop :=
  OffsetsWellFormed s ∧ IndexWellFormed s

theorem segment_offsets_sorted (s : Segment) (h : SegmentWellFormed s) :
    SortedNat s.offsets := h.1.1

theorem segment_offsets_length (s : Segment) (h : SegmentWellFormed s) :
    s.offsets.length = s.cells.length := h.1.2

theorem segment_index_sorted (s : Segment) (h : SegmentWellFormed s) :
    SortedNat s.index := h.2.1

theorem segment_index_length (s : Segment) (h : SegmentWellFormed s) :
    s.index.length = s.cells.length := h.2.2

/-- Find a cell by identifier. -/
def findCell : List Cell → Nat → Option Cell
  | [], _ => none
  | c :: cs, id => if c.id = id then some c else findCell cs id

/-- A successful lookup returns a cell in the segment. -/
theorem findCell_mem {cells : List Cell} {id : Nat} {c : Cell}
    (h : findCell cells id = some c) : c ∈ cells := by
  induction cells with
  | nil => simp [findCell] at h
  | cons d ds ih =>
      unfold findCell at h
      by_cases heq : d.id = id
      · simp [heq] at h
        subst h
        exact List.mem_cons.mpr (Or.inl rfl)
      · simp [heq] at h
        exact List.mem_cons.mpr (Or.inr (ih h))

/-- Boundary lookup for a cell identifier. -/
def boundariesOf (cells : List Cell) (id : Nat) : List Nat :=
  match findCell cells id with
  | some c => c.boundaries
  | none => []

/-- The boundary list round-trips through lookup. -/
theorem boundaries_roundtrip (cells : List Cell) (id : Nat) (c : Cell)
    (h : findCell cells id = some c) :
    boundariesOf cells id = c.boundaries := by
  unfold boundariesOf
  rw [h]

/-- A topology is down closed when every boundary id is at most the cell id. -/
def IncidenceDownClosed (cells : List Cell) : Prop :=
  ∀ c ∈ cells, ∀ b ∈ c.boundaries, b ≤ c.id

theorem incidence_member_le {cells : List Cell} (h : IncidenceDownClosed cells)
    {c : Cell} (hc : c ∈ cells) {b : Nat} (hb : b ∈ c.boundaries) : b ≤ c.id :=
  h c hc b hb

/-- A concrete segment with three cells, sorted offsets, and sorted index. -/
def sampleSegment : Segment :=
  { cells :=
      [ { id := 0, stalk := { discrete := 1, continuous := 2 }, boundaries := [] }
      , { id := 1, stalk := { discrete := 2, continuous := 3 }, boundaries := [0] }
      , { id := 2, stalk := { discrete := 3, continuous := 4 }, boundaries := [0, 1] } ]
    offsets := [0, 16, 32]
    index := [0, 1, 2] }

theorem sampleSegment_wellFormed : SegmentWellFormed sampleSegment := by
  refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩⟩
  · simp [sampleSegment, SortedNat]
  · decide
  · simp [sampleSegment, SortedNat]
  · decide

theorem sampleSegment_downClosed : IncidenceDownClosed sampleSegment.cells := by
  simp [IncidenceDownClosed, sampleSegment]

theorem sampleSegment_offsets_sorted : SortedNat sampleSegment.offsets :=
  segment_offsets_sorted sampleSegment sampleSegment_wellFormed

theorem sampleSegment_index_length : sampleSegment.index.length = 3 := by
  decide

end ArchitectureProver
