-- Timestamp: 2026-12-21_09-29-08 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
--
-- Proofs/TierPlacement.lean - tile budget and tier placement invariants (F29).

import AfterCodeVerification.Contracts

namespace AfterCodeVerification.Proofs.TierPlacement

open AfterCodeVerification.Contracts

/-- A tile the size of the capacity fits that tier. -/
theorem tile_equal_capacity_fits (capacity : Nat) :
    tileFits capacity capacity = true := by
  simp [tileFits]

/-- A tile over capacity does not fit the tier. -/
theorem tile_over_capacity_rejected (tileBytes capacity : Nat)
    (h : tileBytes > capacity) :
    tileFits tileBytes capacity = false := by
  have hnot : ¬ tileBytes <= capacity := Nat.not_le_of_gt h
  simp [tileFits, hnot]

/-- Two tiles each of size capacity cover a segment of double capacity. -/
theorem two_equal_tiles_cover (capacity : Nat) :
    tilesCover (capacity + capacity) [capacity, capacity] = true := by
  simp [tilesCover]

/-- A tile list totalling less than the segment leaves a gap. -/
theorem short_tiles_leave_gap (segmentBytes : Nat) (tiles : List Nat)
    (h : tiles.sum < segmentBytes) :
    tilesCover segmentBytes tiles = false := by
  have hnot : ¬ segmentBytes <= tiles.sum := Nat.not_le_of_lt h
  simp [tilesCover, hnot]

end AfterCodeVerification.Proofs.TierPlacement
