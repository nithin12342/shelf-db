-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Operation bounds: point lookup, insert, delete, update, aggregate,
-- filter, window, and top-k.
--
-- The read bound is a sensitivity argument. If an operation's answer
-- changes when one unread element changes, then that element must be
-- read. The write bound is the definition of a write list: zero writes
-- leave the state unchanged, so a state change needs at least one write.

import ArchitectureUnbeatable

namespace ArchitectureProver

/-! ## 1. Sensitivity: a dependent operation reads every element -/

/-- An operation that is sensitive to every unread element must read every
element. `reads i = false` means the algorithm never reads position `i`. -/
theorem must_read_sensitive {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hsens : ∀ i, reads i = false →
      ∃ x y, (∀ j, j ≠ i → x j = y j) ∧ f x ≠ f y)
    (i : Fin N) : reads i = true := by
  cases hri : reads i with
  | true => rfl
  | false =>
      exfalso
      obtain ⟨x, y, hxy, hne⟩ := hsens i hri
      have hagree : ∀ j, reads j = true → x j = y j := by
        intro j hj
        have hji : j ≠ i := by
          intro h
          rw [h, hri] at hj
          exact Bool.noConfusion hj
        exact hxy j hji
      exact hne (hdet x y hagree)

/-- The read count of a sensitive operation is exactly `N`. -/
theorem sensitive_read_count {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hsens : ∀ i, reads i = false →
      ∃ x y, (∀ j, j ≠ i → x j = y j) ∧ f x ≠ f y) :
    readCount reads = N := by
  unfold readCount
  have h : (List.finRange N).filter (fun i => reads i) = List.finRange N := by
    apply List.filter_eq_self.mpr
    intro i _
    exact must_read_sensitive reads f hdet hsens i
  rw [h, List.length_finRange]

/-! ## 2. Point lookup reads its key -/

/-- A correct point lookup must read the key that it serves. -/
theorem lookup_reads_key {N : Nat} (reads : Fin N → Bool) (key : Fin N)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hcorr : ∀ x, f x = x key) : reads key = true := by
  cases hr : reads key with
  | true => rfl
  | false =>
      exfalso
      let x : Fin N → Nat := fun _ => 0
      let y : Fin N → Nat := fun j => if j = key then 1 else 0
      have hagree : ∀ j, reads j = true → x j = y j := by
        intro j hj
        have hjk : j ≠ key := by
          intro h
          rw [h, hr] at hj
          exact Bool.noConfusion hj
        simp [x, y, hjk]
      have heq : f x = f y := hdet x y hagree
      have hx : f x = 0 := by simpa [x] using hcorr x
      have hy : f y = 1 := by simpa [y] using hcorr y
      omega

/-- The point lookup needs at least one read. -/
theorem lookup_time_lower {N : Nat} (reads : Fin N → Bool) (key : Fin N)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hcorr : ∀ x, f x = x key) : 1 ≤ readCount reads := by
  have hk := lookup_reads_key reads key f hdet hcorr
  unfold readCount
  have hmem : key ∈ (List.finRange N).filter (fun i => reads i) := by
    apply List.mem_filter.mpr
    exact ⟨List.mem_finRange key, hk⟩
  exact List.length_pos_of_mem hmem

/-! ## 3. Writes: insert, delete, and update -/

/-- Set one position of a state. -/
def setAt (s : Nat → Nat) (p v : Nat) : Nat → Nat :=
  fun j => if j = p then v else s j

/-- Apply a list of writes in order. -/
def applyWrites (s : Nat → Nat) : List (Nat × Nat) → (Nat → Nat)
  | [] => s
  | (p, v) :: rest => applyWrites (setAt s p v) rest

theorem applyWrites_nil (s : Nat → Nat) : applyWrites s [] = s := rfl

theorem applyWrites_one (s : Nat → Nat) (p v : Nat) :
    applyWrites s [(p, v)] = setAt s p v := rfl

/-- Zero writes leave the state unchanged. A correct insert, delete, or
update changes the state, so it cannot use zero writes. -/
theorem write_needed (s final : Nat → Nat) (ws : List (Nat × Nat))
    (h : applyWrites s ws = final) (hne : final ≠ s) : ws ≠ [] := by
  intro hnil
  rw [hnil, applyWrites_nil] at h
  exact hne h.symm

/-- A state change needs at least one write. -/
theorem write_cost_lower (s final : Nat → Nat) (ws : List (Nat × Nat))
    (h : applyWrites s ws = final) (hne : final ≠ s) : 1 ≤ ws.length := by
  cases ws with
  | nil => exact absurd rfl (write_needed s final [] h hne)
  | cons _ _ => simp

/-- One write is enough: the tightness side of the bound. -/
theorem one_write_tight (_s : Nat → Nat) (p v : Nat) :
    ([(p, v)] : List (Nat × Nat)).length = 1 := rfl

theorem setAt_self (s : Nat → Nat) (p v : Nat) : setAt s p v p = v := by
  simp [setAt]

theorem setAt_ne (s : Nat → Nat) (p v j : Nat) (h : j ≠ p) :
    setAt s p v j = s j := by
  simp [setAt, h]

/-- An append changes the state at a fresh position and needs one write. -/
theorem append_needs_one_write (s : Nat → Nat) (p v : Nat) (hnew : s p ≠ v) :
    applyWrites s [(p, v)] ≠ s := by
  intro h
  have hpoint : applyWrites s [(p, v)] p = s p := by rw [h]
  rw [applyWrites_one, setAt_self] at hpoint
  exact hnew hpoint.symm

/-- A delete changes a present value and needs one write. -/
theorem delete_needs_one_write (s : Nat → Nat) (p old tomb : Nat)
    (hpresent : s p = old) (hchange : old ≠ tomb) :
    applyWrites s [(p, tomb)] ≠ s := by
  apply append_needs_one_write
  rw [hpresent]
  exact hchange

/-! ## 4. Metadata write touches one word -/

/-- The word touched by a bit-plane write for `key`. -/
def touchedWords (key : Nat) : List Nat := [key / 64]

theorem touchedWords_length (key : Nat) : (touchedWords key).length = 1 := rfl

/-- A metadata write touches one word for every nonempty table. -/
theorem metadata_write_constant (key N : Nat) (h : 1 ≤ N) :
    (touchedWords key).length ≤ N := by
  rw [touchedWords_length]
  exact h

/-- One metadata write is smaller than a full scan of two or more words. -/
theorem metadata_write_smaller_than_scan (key N : Nat) (h : 2 ≤ N) :
    (touchedWords key).length < N := by
  rw [touchedWords_length]
  omega

/-! ## 5. Aggregate, filter, window, and top-k read every row -/

/-- An aggregate that depends on every row reads every row. -/
theorem aggregate_reads_all {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hsens : ∀ i, reads i = false →
      ∃ x y, (∀ j, j ≠ i → x j = y j) ∧ f x ≠ f y) :
    readCount reads = N :=
  sensitive_read_count reads f hdet hsens

/-- A filter that keeps a row based on that row reads every row. -/
theorem filter_reads_all {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hsens : ∀ i, reads i = false →
      ∃ x y, (∀ j, j ≠ i → x j = y j) ∧ f x ≠ f y) :
    readCount reads = N :=
  sensitive_read_count reads f hdet hsens

/-- A window value that depends on every partition row reads every row. -/
theorem window_reads_all {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hsens : ∀ i, reads i = false →
      ∃ x y, (∀ j, j ≠ i → x j = y j) ∧ f x ≠ f y) :
    readCount reads = N :=
  sensitive_read_count reads f hdet hsens

/-- Top-k over all rows reads every row. -/
theorem topk_reads_all {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hsens : ∀ i, reads i = false →
      ∃ x y, (∀ j, j ≠ i → x j = y j) ∧ f x ≠ f y) :
    readCount reads = N :=
  sensitive_read_count reads f hdet hsens

end ArchitectureProver
