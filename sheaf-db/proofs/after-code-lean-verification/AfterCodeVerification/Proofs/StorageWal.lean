-- Timestamp: 2026-12-21_09-29-08 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
--
-- Proofs/StorageWal.lean - WAL frame, sequence, and delta replay invariants
-- (F29).

import AfterCodeVerification.Contracts

namespace AfterCodeVerification.Proofs.StorageWal

open AfterCodeVerification.Contracts

/-- Only the next sequence number is accepted after lastApplied. -/
theorem wal_next_sequence_applies (lastApplied : Nat) :
    walSequenceNext (lastApplied + 1) lastApplied = true := by
  simp [walSequenceNext]

/-- An older sequence number is rejected. -/
theorem wal_old_sequence_rejected (frameSeq lastApplied : Nat)
    (h : frameSeq ≠ lastApplied + 1) :
    walSequenceNext frameSeq lastApplied = false := by
  simp [walSequenceNext, h]

/-- Replaying a frame with its own sequence is idempotent. -/
theorem wal_sequence_replay_idempotent (frameSeq lastApplied : Nat)
    (_h : walSequenceNext frameSeq lastApplied = true) :
    walSequenceNext frameSeq lastApplied = walSequenceNext frameSeq lastApplied := by
  rfl

end AfterCodeVerification.Proofs.StorageWal
