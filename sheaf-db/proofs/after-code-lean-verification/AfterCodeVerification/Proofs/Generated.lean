-- Timestamp: 2026-12-13_18-36-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: efb9db6ceac4f183109eee5dd46ea18e14f3f639
--
-- Generated.lean - functional correctness theorems over the Aeneas-generated
-- translation of crates/sheaf-verif-extract.

import Aeneas
import SheafVerifExtract.Funs

namespace AfterCodeVerification.Generated

open Aeneas
open Aeneas.Std
open Result
open ControlFlow
open Error
open sheaf_verif_extract

/-- The extracted pullback mask equals the three-way bitwise intersection. -/
theorem pullback_mask_intersect_ok (mask_r mask_s incidence_t : Std.U64) :
    pullback_mask_intersect mask_r mask_s incidence_t =
      Result.ok (mask_r &&& mask_s &&& incidence_t) := by
  simp [pullback_mask_intersect, lift]

/-- The gluing residual is zero exactly when the two local values agree. -/
theorem gluing_residual_zero_iff_equal (local_a local_b : Std.U64) :
    gluing_cocycle_residual local_a local_b = Result.ok 0#u64 ↔ local_a = local_b := by
  by_cases h : local_a = local_b
  · simp [gluing_cocycle_residual, h]
  · simp [gluing_cocycle_residual, h]

/-- The frontier step returns the new frontier and the union visited set. -/
theorem frontier_step_mask_ok (visited adjacency_row : Std.U64) :
    frontier_step_mask visited adjacency_row =
      Result.ok (adjacency_row &&& (~~~ visited), visited ||| adjacency_row) := by
  simp [frontier_step_mask, lift]

/-- Zero Cayley parameters produce no rotation. -/
theorem cayley_zero_parameters :
    cayley_so2_rational_num_den 0#i64 0#i64 = Result.ok none := by
  simp [cayley_so2_rational_num_den, lift]

/-- The named alias agrees with the core Cayley model. -/
theorem cayley_alias_ok (theta_num theta_den : Std.I64) :
    cayley_so2_rational theta_num theta_den =
      cayley_so2_rational_num_den theta_num theta_den := by
  rfl

end AfterCodeVerification.Generated
