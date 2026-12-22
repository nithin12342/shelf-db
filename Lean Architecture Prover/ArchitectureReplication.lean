-- Timestamp: 2026-12-22_21-08-09 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
--
-- Write-ahead log and replication proofs for the ShelfDB architecture.
--
-- A log entry sets one position to one value. Replay applies entries in
-- order. Replaying a concatenated log equals replaying the two parts in
-- sequence. A bounded replay stops at the first invalid entry, so a torn
-- tail leaves the last valid state unchanged. Durability needs more
-- replicas than faults.

import ArchitectureOperations

namespace ArchitectureProver

/-- A write-ahead log delta: a position and a value. -/
abbrev Delta := Nat × Nat

/-- Apply one delta to a state. -/
def applyDelta (s : Nat → Nat) (d : Delta) : Nat → Nat :=
  setAt s d.1 d.2

/-- Replay a log from a starting state. -/
def replay (s : Nat → Nat) (log : List Delta) : Nat → Nat :=
  applyWrites s log

theorem replay_nil (s : Nat → Nat) : replay s [] = s := rfl

theorem replay_cons (s : Nat → Nat) (d : Delta) (log : List Delta) :
    replay s (d :: log) = replay (applyDelta s d) log := rfl

/-- Replay of a concatenated log equals sequential replay of both parts. -/
theorem replay_append (s : Nat → Nat) (l1 l2 : List Delta) :
    replay s (l1 ++ l2) = replay (replay s l1) l2 := by
  induction l1 generalizing s with
  | nil => rfl
  | cons d ds ih =>
      simp only [List.cons_append, replay_cons]
      exact ih (applyDelta s d)

/-- Setting the same position twice to the same value is idempotent. -/
theorem setAt_idem (s : Nat → Nat) (p v : Nat) :
    setAt (setAt s p v) p v = setAt s p v := by
  funext j
  by_cases h : j = p <;> simp [setAt, h]

/-- Repeating the same delta does not change the replayed state. -/
theorem replay_repeat_same (s : Nat → Nat) (p v : Nat) :
    replay s [(p, v), (p, v)] = replay s [(p, v)] := by
  unfold replay
  simp only [applyWrites]
  exact setAt_idem s p v

/-- A delta is valid when its position is below the log bound. -/
def validDelta (limit : Nat) (d : Delta) : Bool :=
  d.1 < limit

/-- Bounded replay stops at the first invalid delta. -/
def replayValid (limit : Nat) : (Nat → Nat) → List Delta → (Nat → Nat)
  | s, [] => s
  | s, d :: rest =>
      if validDelta limit d then replayValid limit (applyDelta s d) rest else s

theorem replayValid_nil (limit : Nat) (s : Nat → Nat) :
    replayValid limit s [] = s := rfl

/-- An invalid delta leaves the state unchanged. -/
theorem replayValid_invalid_stops (limit : Nat) (s : Nat → Nat) (d : Delta)
    (rest : List Delta) (hinv : validDelta limit d = false) :
    replayValid limit s (d :: rest) = s := by
  simp [replayValid, hinv]

/-- A log whose entries are all valid replays exactly. -/
theorem replayValid_all_valid (limit : Nat) (s : Nat → Nat) (log : List Delta)
    (h : ∀ d ∈ log, validDelta limit d = true) :
    replayValid limit s log = replay s log := by
  induction log generalizing s with
  | nil => rfl
  | cons d ds ih =>
      have hd : validDelta limit d = true := h d (by simp)
      have hds : ∀ e ∈ ds, validDelta limit e = true := by
        intro e he
        exact h e (by simp [he])
      simp only [replayValid, hd, ite_true, replay_cons]
      exact ih (applyDelta s d) hds

/-- Valid replay distributes over concatenation. -/
theorem replayValid_append_of_all_valid (limit : Nat) (s : Nat → Nat)
    (l1 l2 : List Delta) (h : ∀ d ∈ l1, validDelta limit d = true) :
    replayValid limit s (l1 ++ l2) =
      replayValid limit (replayValid limit s l1) l2 := by
  induction l1 generalizing s with
  | nil => rfl
  | cons d ds ih =>
      have hd : validDelta limit d = true := h d (by simp)
      have hds : ∀ e ∈ ds, validDelta limit e = true := by
        intro e he
        exact h e (by simp [he])
      simp only [List.cons_append, replayValid, hd, ite_true]
      exact ih (applyDelta s d) hds

/-- An invalid tail does not change the replayed state. -/
theorem replayValid_ignores_invalid_tail (limit : Nat) (s : Nat → Nat)
    (pref : List Delta) (bad : Delta) (tail : List Delta)
    (hpref : ∀ d ∈ pref, validDelta limit d = true)
    (hbad : validDelta limit bad = false) :
    replayValid limit s (pref ++ bad :: tail) = replayValid limit s pref := by
  rw [replayValid_append_of_all_valid limit s pref (bad :: tail) hpref]
  simp [replayValid, hbad]

/-- Copies that remain after `faults` faults. -/
def survivors (replicas faults : Nat) : Nat :=
  replicas - faults

/-- Durability keeps at least one live copy. -/
theorem survivors_positive (replicas faults : Nat) (h : faults < replicas) :
    1 ≤ survivors replicas faults := by
  unfold survivors
  omega

/-- When faults reach the replica count, no copy remains. -/
theorem survivors_zero_when_all_fault (replicas faults : Nat)
    (h : replicas ≤ faults) : survivors replicas faults = 0 := by
  unfold survivors
  exact Nat.sub_eq_zero_of_le h

/-- A concrete two-entry log. -/
def sampleLog : List Delta := [(0, 10), (1, 20)]

theorem sample_replay_value_zero :
    replay (fun _ => 0) sampleLog 0 = 10 := by
  simp [replay, applyWrites, setAt, sampleLog]

theorem sample_replay_value_one :
    replay (fun _ => 0) sampleLog 1 = 20 := by
  simp [replay, applyWrites, setAt, sampleLog]

theorem sample_replay_append :
    replay (fun _ => 0) (sampleLog ++ [(2, 30)]) =
      replay (replay (fun _ => 0) sampleLog) [(2, 30)] :=
  replay_append (fun _ => 0) sampleLog [(2, 30)]

end ArchitectureProver
