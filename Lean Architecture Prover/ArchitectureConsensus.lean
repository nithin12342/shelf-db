-- Timestamp: 2026-12-22_20-07-58 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Distributed bounds: silent faults, quorum intersection, replication
-- durability, and message rounds.
--
-- A node learns another node's value only through a message. A silent node
-- cannot be learned. Two majorities of `N` nodes intersect, so a majority
-- write is visible to a majority read. Durability under `f` faults needs
-- `f + 1` copies. A chain of `k` hops needs at least `k` message rounds.

import ArchitectureUnbeatable

namespace ArchitectureProver

/-! ## 1. A silent node cannot be learned -/

/-- If node `f` sends no message, no other node learns a value from `f`. -/
theorem silent_node_unknown {msgs : List (Nat × Nat)} {f b : Nat}
    (hsilent : ∀ e, e ∈ msgs → e.1 ≠ f) (h : Reaches msgs f b) : b = f := by
  induction h with
  | same => rfl
  | step hprev hm ih => exact absurd ih (hsilent _ hm)

/-- A fault that stops all messages from `f` blocks knowledge of `f`. -/
theorem fault_needs_message {msgs : List (Nat × Nat)} {f b : Nat}
    (hne : b ≠ f) (hsilent : ∀ e, e ∈ msgs → e.1 ≠ f) :
    ¬ Reaches msgs f b := by
  intro h
  exact hne (silent_node_unknown hsilent h)

/-! ## 2. Quorum intersection -/

/-- Two counts that each hold more than half of `N` nodes sum to more than
`N`. -/
theorem quorum_arith (N a b : Nat) (ha : N < 2 * a) (hb : N < 2 * b) :
    N < a + b := by omega

/-- If two node sets cover `N + inter` nodes together and their sizes sum to
more than `N`, then `inter` is at least one. -/
theorem quorum_intersection (N a b inter : Nat)
    (hcover : N < a + b) (hunion : a + b = N + inter) : 1 ≤ inter := by
  omega

/-- A majority read quorum and a majority write quorum share at least one
node. -/
theorem quorum_intersection_majority (N a b inter : Nat)
    (ha : N < 2 * a) (hb : N < 2 * b) (hunion : a + b = N + inter) :
    1 ≤ inter :=
  quorum_intersection N a b inter (quorum_arith N a b ha hb) hunion

/-! ## 3. Replication durability -/

/-- `f + 1` copies leave one live copy after `f` faults. -/
theorem one_copy_survives (f : Nat) : f + 1 - f = 1 := by
  rw [Nat.add_comm, Nat.add_sub_cancel]

/-- `R` copies with `R ≤ f` faults can lose every copy. -/
theorem replica_erased (R f : Nat) (h : R ≤ f) : R - f = 0 :=
  Nat.sub_eq_zero_of_le h

/-- Durability needs at least `f + 1` replicas. -/
theorem replication_cost_lower (R f : Nat) (h : f < R) : f + 1 ≤ R := by
  omega

/-! ## 4. Message rounds -/

/-- Knowledge of node `b` from node `a` after `r` rounds of messages. -/
inductive ReachesIn : Nat → List (Nat × Nat) → Nat → Nat → Prop
  | here (r : Nat) (msgs : List (Nat × Nat)) (a : Nat) : ReachesIn r msgs a a
  | step {r : Nat} {msgs : List (Nat × Nat)} {a x b : Nat} :
      ReachesIn r msgs a x → (x, b) ∈ msgs → ReachesIn (r + 1) msgs a b

/-- Every non-trivial knowledge fact takes at least one round. -/
theorem reaches_in_positive {r : Nat} {msgs : List (Nat × Nat)} {a b : Nat}
    (h : ReachesIn r msgs a b) (hne : a ≠ b) : 1 ≤ r := by
  induction h with
  | here => exact absurd rfl hne
  | step _ _ _ => omega

/-- Zero rounds cannot move knowledge to a different node. -/
theorem zero_rounds_no_new_knowledge {msgs : List (Nat × Nat)} {a b : Nat}
    (hne : a ≠ b) (h : ReachesIn 0 msgs a b) : False := by
  have hpos := reaches_in_positive h hne
  omega

/-- Rounds add to the transitive closure. -/
theorem reachesIn_implies_reaches {r : Nat} {msgs : List (Nat × Nat)} {a b : Nat}
    (h : ReachesIn r msgs a b) : Reaches msgs a b := by
  induction h with
  | here => exact Reaches.same _ _
  | step _ hm ih => exact Reaches.step ih hm

/-- Adding edges never removes a known path. -/
theorem reachesIn_mono {r : Nat} {msgs msgs' : List (Nat × Nat)} {a b : Nat}
    (hsub : ∀ e, e ∈ msgs → e ∈ msgs') (h : ReachesIn r msgs a b) :
    ReachesIn r msgs' a b := by
  revert hsub
  induction h with
  | here => intro _; exact ReachesIn.here _ _ _
  | step _ hm ih =>
      intro hsub
      exact ReachesIn.step (ih hsub) (hsub _ hm)

/-! ## 5. A chain of `k` hops needs `k` rounds -/

/-- Edges `(0,1), (1,2), ..., (k-1,k)`. -/
def chainTo : Nat → List (Nat × Nat)
  | 0 => []
  | k + 1 => chainTo k ++ [(k, k + 1)]

theorem chainTo_mono (m k : Nat) (h : m ≤ k) :
    ∀ e, e ∈ chainTo m → e ∈ chainTo k := by
  induction k with
  | zero =>
      have hm : m = 0 := by omega
      subst hm
      intro e he
      exact he
  | succ j ih =>
      by_cases heq : m = j + 1
      · subst heq
        intro e he
        exact he
      · have hle : m ≤ j := by omega
        intro e he
        have hej := ih hle e he
        show e ∈ chainTo j ++ [(j, j + 1)]
        exact List.mem_append.mpr (Or.inl hej)

/-- Every edge in `chainTo k` moves one hop forward. -/
theorem chainTo_step {k a b : Nat} (h : (a, b) ∈ chainTo k) : b = a + 1 := by
  induction k with
  | zero => simp [chainTo] at h
  | succ j ih =>
      show b = a + 1
      rw [chainTo, List.mem_append] at h
      rcases h with hj | hlast
      · exact ih hj
      · simp at hlast
        obtain ⟨rfl, rfl⟩ := hlast
        rfl

/-- Every edge in `chainTo k` advances by one hop. -/
theorem chainTo_edges (k : Nat) :
    ∀ e, e ∈ chainTo k → e.2 = e.1 + 1 := by
  intro e he
  exact chainTo_step he

/-- If every edge advances by one, then `r` rounds advance at most `r` hops. -/
theorem reachesIn_advance {r : Nat} {L : List (Nat × Nat)} {a b : Nat}
    (hedge : ∀ e, e ∈ L → e.2 = e.1 + 1)
    (h : ReachesIn r L a b) : b ≤ a + r := by
  revert hedge
  induction h with
  | here => intro _; omega
  | step hprev hm ih =>
      intro hedge
      have hb := hedge _ hm
      have hprev' := ih hedge
      omega

/-- One chain hop increases the node label by one, so `r` rounds advance at
most `r` hops. -/
theorem chainTo_reaches_step {k r a b : Nat}
    (h : ReachesIn r (chainTo k) a b) : b ≤ a + r :=
  reachesIn_advance (chainTo_edges k) h

/-- A chain of `k` hops needs at least `k` message rounds. -/
theorem chainTo_rounds_lower (k r : Nat) (h : ReachesIn r (chainTo k) 0 k) :
    k ≤ r := by
  have hstep := chainTo_reaches_step h
  omega

/-- The lower bound is tight: `k` rounds reach the end of the chain. -/
theorem chainTo_reaches (k : Nat) : ReachesIn k (chainTo k) 0 k := by
  induction k with
  | zero => exact ReachesIn.here 0 [] 0
  | succ m ih =>
      have hsub : ∀ e, e ∈ chainTo m → e ∈ chainTo (m + 1) :=
        chainTo_mono m (m + 1) (by omega)
      have hm : (m, m + 1) ∈ chainTo (m + 1) := by
        show (m, m + 1) ∈ chainTo m ++ [(m, m + 1)]
        exact List.mem_append.mpr (Or.inr (by simp))
      have ih' : ReachesIn m (chainTo (m + 1)) 0 m :=
        reachesIn_mono hsub ih
      exact ReachesIn.step ih' hm

/-- The two-hop chain from the fault example. -/
def chain2 : List (Nat × Nat) := chainTo 2

theorem chain2_two_rounds : ReachesIn 2 chain2 0 2 :=
  chainTo_reaches 2

theorem chain2_zero_rounds_impossible : ¬ ReachesIn 0 chain2 0 2 := by
  intro h
  exact zero_rounds_no_new_knowledge (by omega) h

end ArchitectureProver
