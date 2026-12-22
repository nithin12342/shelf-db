-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Graph traversal and time-series bounds.
--
-- A full graph traversal must visit every vertex, and one edge adds at most
-- one new vertex to the reached set. A traversal of `V` vertices therefore
-- needs at least `V - 1` edge steps and `V` vertex reads.
--
-- A time-series append writes one word. A contiguous range read touches
-- exactly one position per returned point.

import ArchitectureOperations

namespace ArchitectureProver

/-! ## 1. Traversal reads every vertex -/

/-- A traversal that reports every vertex of a `V`-vertex graph reads every
vertex. The distinguishing value at each vertex is its label. -/
theorem bfs_vertices_all {V : Nat} (visited : Fin V → Bool)
    (f : (Fin V → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, visited j = true → x j = y j) → f x = f y)
    (hinj : Function.Injective f) : readCount visited = V :=
  read_count_eq visited f hdet hinj

/-! ## 2. One edge adds at most one vertex -/

/-- The reached vertex count after a list of edges. Each edge adds at most
one new vertex, and the count never passes the graph size `limit`. -/
def frontier (limit : Nat) : Nat → List Unit → Nat
  | n, [] => n
  | n, _ :: rest => frontier limit (min limit (n + 1)) rest

/-- After `E` edges, at most `start + E` vertices are reached. -/
theorem frontier_le (limit n : Nat) (es : List Unit) :
    frontier limit n es ≤ n + es.length := by
  induction es generalizing n with
  | nil => simp [frontier]
  | cons _ rest ih =>
      simp only [frontier, List.length_cons]
      have hmin : min limit (n + 1) ≤ n + 1 := Nat.min_le_right _ _
      have hrec := ih (min limit (n + 1))
      omega

/-- A connected traversal from one vertex to `V` vertices needs at least
`V - 1` edges. -/
theorem bfs_edges_lower (V : Nat) (hV : 1 ≤ V) (es : List Unit)
    (h : frontier V 1 es = V) : V - 1 ≤ es.length := by
  have hbound := frontier_le V 1 es
  omega

/-- A chain of `k` edges reaches `k` new vertices from any start. -/
theorem frontier_chain (start k : Nat) :
    frontier (start + k) start (List.replicate k ()) = start + k := by
  induction k generalizing start with
  | zero => simp [frontier]
  | succ m ih =>
      rw [List.replicate_succ]
      simp only [frontier]
      have hmin : min (start + (m + 1)) (start + 1) = start + 1 := by
        exact Nat.min_eq_right (by omega)
      rw [hmin]
      have hih := ih (start + 1)
      have heq : start + 1 + m = start + (m + 1) := by omega
      rw [heq] at hih
      exact hih

/-- The bound is tight: a chain of `k` edges reaches `k + 1` vertices. -/
theorem bfs_edges_tight (k : Nat) :
    frontier (k + 1) 1 (List.replicate k ()) = k + 1 := by
  have h := frontier_chain 1 k
  have heq : 1 + k = k + 1 := by omega
  rw [heq] at h
  exact h

/-! ## 3. Time-series append -/

/-- A time-series append is one write at one position. -/
theorem ts_append_one_write (s : Nat → Nat) (pos v : Nat) :
    applyWrites s [(pos, v)] = setAt s pos v := rfl

/-- A sequence of `k` appends makes `k` writes, one per point. -/
def appendWrites (positions : List Nat) : List (Nat × Nat) :=
  positions.map (fun p => (p, 0))

theorem append_writes_count (positions : List Nat) :
    (appendWrites positions).length = positions.length := by
  unfold appendWrites
  rw [List.length_map]

/-! ## 4. Time-series range read -/

/-- Positions in a contiguous range. -/
def rangePositions (start endIdx : Nat) : List Nat :=
  (List.range (endIdx - start)).map (fun i => start + i)

/-- A range of length `R` touches exactly `R` positions. -/
theorem rangePositions_length (start endIdx : Nat) :
    (rangePositions start endIdx).length = endIdx - start := by
  unfold rangePositions
  rw [List.length_map, List.length_range]

/-- A range inside a table of `total` points returns at most `total` points. -/
theorem range_within_table (start endIdx total : Nat)
    (hstart : start ≤ endIdx) (hend : endIdx ≤ total) :
    endIdx - start ≤ total := by
  omega

/-- The range read count is the output size: no extra words are read. -/
theorem range_reads_exact (start endIdx : Nat) :
    (rangePositions start endIdx).length = endIdx - start :=
  rangePositions_length start endIdx

end ArchitectureProver
