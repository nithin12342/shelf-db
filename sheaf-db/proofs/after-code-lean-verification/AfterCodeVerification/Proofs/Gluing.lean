-- Timestamp: 2026-12-11_19-53-30 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
--
-- Gluing.lean - functional equivalence for gluing_cocycle_residual.

namespace AfterCodeVerification.Gluing

/-- Local cocycle residual. Zero means the two named values agree. -/
def residual (local_a local_b : Nat) : Nat :=
  if local_a = local_b then 0 else 1

/-- Specification: zero exactly at equal values. -/
def spec (local_a local_b : Nat) : Prop := ((residual local_a local_b = 0) ↔ local_a = local_b)

/-- The extracted model satisfies the specification. -/
theorem residual_zero_iff_equal (local_a local_b : Nat) : spec local_a local_b := by
  unfold spec residual
  by_cases h : local_a = local_b
  · simp [h]
  · simp [h]

/-- Divergent values produce a nonzero residual. -/
theorem divergence_has_nonzero_residual (local_a local_b : Nat) (h : local_a ≠ local_b) :
    residual local_a local_b ≠ 0 := by
  unfold residual
  simp [h]

end AfterCodeVerification.Gluing
