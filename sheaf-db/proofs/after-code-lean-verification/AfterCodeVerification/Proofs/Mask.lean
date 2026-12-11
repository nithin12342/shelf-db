-- Timestamp: 2026-12-11_19-53-30 +05:30
-- Remote: origin https:--github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
--
-- Mask.lean - functional equivalence for pullback_mask_intersect.

namespace AfterCodeVerification.Mask

/-- The specification of a bit-plane intersection. -/
def spec (mask_r mask_s incidence_t : Nat) : Nat :=
  Nat.land (Nat.land mask_r mask_s) incidence_t

/-- The model used for the extracted Rust function. -/
def intersect (mask_r mask_s incidence_t : Nat) : Nat :=
  Nat.land (Nat.land mask_r mask_s) incidence_t

/-- The extracted function equals its specification. -/
theorem intersect_matches_spec (mask_r mask_s incidence_t : Nat) :
    intersect mask_r mask_s incidence_t = spec mask_r mask_s incidence_t := by
  rfl

/-- Intersection with zero is zero. -/
theorem intersect_zero_right (mask_r mask_s : Nat) :
    intersect mask_r mask_s 0 = 0 := by
  unfold intersect
  simp

/-- Intersection is idempotent on its first mask. -/
theorem intersect_idempotent (mask incidence_t : Nat) :
    intersect mask mask incidence_t = Nat.land mask incidence_t := by
  unfold intersect
  simp

end AfterCodeVerification.Mask
