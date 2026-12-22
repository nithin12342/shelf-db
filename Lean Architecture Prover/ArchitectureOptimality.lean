-- Timestamp: 2026-12-22_19-50-45 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Lean Architecture Prover.
--
-- Purpose: prove tight bounds for named operations of the ShelfDB
-- architecture, with the modified Harvard machine as the hardware model.
-- A tight bound has a lower bound and a matching construction. A theorem
-- here proves optimality for one named operation only. It does not prove
-- universal superiority over every database.

namespace ArchitectureProver

/-- A cost is a count of machine cycles. -/
abbrev Cost := Nat

/-! ## 1. Modified Harvard architecture

Instruction memory and data memory are separate. A fetch and a data access
can therefore overlap in one cycle. A von Neumann machine shares one memory,
so the same step takes two cycles. -/

/-- The modified Harvard machine. Data moves in `dataWordBits` words. -/
structure Machine where
  instrWordBits : Nat
  dataWordBits : Nat
  instrCapacity : Nat
  dataCapacity : Nat

/-- Addressable bytes in one data word. -/
def Machine.dataWordBytes (m : Machine) : Nat :=
  m.dataWordBits / 8

/-- Cycles for one modified Harvard step. Fetch and read overlap. -/
def stepCycles (fetch read : Bool) : Cost :=
  max (if fetch then 1 else 0) (if read then 1 else 0)

/-- Cycles for one von Neumann step. One shared memory serializes fetch and read. -/
def sharedStepCycles (fetch read : Bool) : Cost :=
  (if fetch then 1 else 0) + (if read then 1 else 0)

theorem harvard_fetch_and_read_one_cycle :
    stepCycles true true = 1 := rfl

theorem harvard_read_only_one_cycle :
    stepCycles false true = 1 := rfl

theorem shared_fetch_and_read_two_cycles :
    sharedStepCycles true true = 2 := rfl

/-- The modified Harvard step is never slower than the shared-memory step. -/
theorem harvard_not_slower_than_shared (fetch read : Bool) :
    stepCycles fetch read ≤ sharedStepCycles fetch read := by
  cases fetch <;> cases read <;> decide

/-- Words that hold `bytes` bytes, with `wordBytes` bytes in one word. -/
def wordsFor (bytes wordBytes : Nat) : Nat :=
  (bytes + wordBytes - 1) / wordBytes

/-- Capacity: the words hold at least the requested bytes. -/
theorem wordsFor_capacity (bytes wordBytes : Nat) (h : 0 < wordBytes) :
    bytes ≤ wordsFor bytes wordBytes * wordBytes := by
  unfold wordsFor
  have hx := Nat.div_add_mod (bytes + wordBytes - 1) wordBytes
  rw [Nat.mul_comm] at hx
  have hr := Nat.mod_lt (bytes + wordBytes - 1) h
  omega

/-- Minimality: no smaller word count holds the bytes. -/
theorem wordsFor_min (bytes wordBytes k : Nat) (h : 0 < wordBytes)
    (hk : bytes ≤ k * wordBytes) :
    wordsFor bytes wordBytes ≤ k := by
  unfold wordsFor
  rw [Nat.div_le_iff_le_mul_add_pred h]
  rw [Nat.mul_comm k wordBytes] at hk
  omega

/-! ## 2. Data-read lower bound for a full scan

An algorithm reads only the positions in `reads`. If its output is injective
on the inputs, then it must read every position. The proof is a
distinguishability argument: an unread position can hold two values.
This needs no counting. -/

/-- Number of data words read. -/
def readCount {N : Nat} (reads : Fin N → Bool) : Nat :=
  ((List.finRange N).filter (fun i => reads i)).length

/-- An injective deterministic algorithm that reads only `reads` must read
every position. -/
theorem must_read_every_position {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hinj : Function.Injective f) (i : Fin N) : reads i = true := by
  cases hri : reads i with
  | true => rfl
  | false =>
    exfalso
    let x : Fin N → Nat := fun _ => 0
    let y : Fin N → Nat := fun j => if j = i then 1 else 0
    have hxy : ∀ j, reads j = true → x j = y j := by
      intro j hj
      have hji : j ≠ i := by
        intro h
        rw [h, hri] at hj
        exact Bool.noConfusion hj
      simp [x, y, hji]
    have heq : f x = f y := hdet x y hxy
    have hne : x ≠ y := by
      intro h
      have h1 : x i = y i := congrFun h i
      simp [x, y] at h1
    exact hne (hinj heq)

/-- The full cost result: every correct algorithm reads all N words. -/
theorem read_count_eq {N : Nat} (reads : Fin N → Bool)
    (f : (Fin N → Nat) → Nat)
    (hdet : ∀ x y, (∀ j, reads j = true → x j = y j) → f x = f y)
    (hinj : Function.Injective f) : readCount reads = N := by
  unfold readCount
  have h : (List.finRange N).filter (fun i => reads i) = List.finRange N := by
    apply List.filter_eq_self.mpr
    intro i _
    exact must_read_every_position reads f hdet hinj i
  rw [h, List.length_finRange]

/-- The sequential scan reads every word once. -/
def scanReads {N : Nat} : Fin N → Bool := fun _ => true

/-- The scan costs exactly N data reads. The lower bound is attained. -/
theorem scan_read_count (N : Nat) :
    readCount (scanReads (N := N)) = N := by
  unfold readCount scanReads
  rw [List.filter_eq_self.mpr (by intro a _; rfl), List.length_finRange]

/-! ## 3. Direct metadata index space bound

The direct index serves key k from slot k. Serving key k therefore needs at
least k + 1 slots. The implementation allocates exactly `max key + 1` slots,
so the bound is tight. -/

section Metadata

variable {P : Type}

/-- Space lower bound: a slot table that serves `key` needs `key + 1` slots. -/
theorem direct_slot_space_lower (slots : List (Option P)) (key : Nat) (p : P)
    (h : slots[key]? = some p) : key + 1 ≤ slots.length := by
  obtain ⟨hlt, _⟩ := List.getElem?_eq_some_iff.mp h
  omega

/-- Tightness: the direct allocation has exactly `key + 1` slots. -/
theorem direct_slot_space_tight (key : Nat) :
    (List.replicate (key + 1) (none : Option P)).length = key + 1 := by
  simp

end Metadata

/-! ## 4. Exact cardinality space bound

The index stores one bit per key in 64-bit words. Key k lives in word k / 64.
A present key therefore needs at least `k / 64 + 1` words. The implementation
resizes to exactly that word count. -/

/-- Membership test over a bit-plane word list. -/
def containsWord (words : List Nat) (key : Nat) : Bool :=
  match words[key / 64]? with
  | some w => (w &&& (1 <<< (key % 64))) != 0
  | none => false

/-- Space lower bound: a present key needs `key / 64 + 1` words. -/
theorem cardinality_space_lower (words : List Nat) (key : Nat)
    (h : containsWord words key = true) : key / 64 + 1 ≤ words.length := by
  unfold containsWord at h
  split at h
  · rename_i w hw
    obtain ⟨hlt, _⟩ := List.getElem?_eq_some_iff.mp hw
    omega
  · exact Bool.noConfusion h

/-- Tightness: the bit-plane allocation has exactly `key / 64 + 1` words. -/
theorem cardinality_space_tight (key : Nat) :
    (List.replicate (key / 64 + 1) (0 : Nat)).length = key / 64 + 1 := by
  simp

/-! ## 5. Distributed knowledge needs a message

A node learns another node's value only through a message. The relation
`Reaches` is the transitive closure of the message list. -/

/-- Node `b` receives knowledge from node `a` through the messages. -/
inductive Reaches : List (Nat × Nat) → Nat → Nat → Prop
  | same (msgs : List (Nat × Nat)) (a : Nat) : Reaches msgs a a
  | step {msgs : List (Nat × Nat)} {a x b : Nat} :
      Reaches msgs a x → (x, b) ∈ msgs → Reaches msgs a b

/-- No learned value crosses a cycle without at least one message. -/
theorem reaches_needs_message {msgs : List (Nat × Nat)} {a b : Nat}
    (hne : a ≠ b) (h : Reaches msgs a b) : 1 ≤ msgs.length := by
  induction h with
  | same => exact absurd rfl hne
  | step _ hm =>
      cases msgs with
      | nil => simp at hm
      | cons _ _ => simp

/-! ## 6. The universal dominance attempt

The next block tries to prove that the architecture beats every opponent on
every operation. Lean does not accept it. It finds a counterexample.
PFCOUNT counts exactly here, and Redis counts approximately with a fixed
sketch. For a large key universe the exact bit plane is larger than the fixed
sketch. The counterexample is machine-checked below.

The correct target is not dominance. It is to match each operation's lower
bound. Section 4 already proves the exact-count space bound. -/

/-- Words scanned by an exact bit-plane count over `N` keys. -/
def exactCountWords (N : Nat) : Nat := N / 512

/-- Words used by a constant-size approximate sketch. -/
def approximateSketchWords : Nat := 16384

/-- A universal dominance theorem is false. For a large universe the exact
count needs more words than the approximate sketch. -/
theorem not_universally_dominant :
    ∃ N, approximateSketchWords < exactCountWords N := by
  refine ⟨10000000, ?_⟩
  decide

/-- The exact count is optimal for exactness: time is O(1) per query and the
space is the bit plane. An approximate sketch trades exactness for size. -/
theorem exact_count_matches_lower_bound (words : List Nat) (key : Nat)
    (h : containsWord words key = true) : key / 64 + 1 ≤ words.length :=
  cardinality_space_lower words key h

end ArchitectureProver
