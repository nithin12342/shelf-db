-- Timestamp: 2026-12-20_00-00-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: bbcaf14837a34c6c795dfc842a4db92575c851d0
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
  rfl

/-- The gluing residual is zero exactly when the two local values agree. -/
theorem gluing_residual_zero_iff_equal (local_a local_b : Std.U64) :
    gluing_cocycle_residual local_a local_b = Result.ok (0 : Std.U64) ↔ local_a = local_b := by
  by_cases h : local_a = local_b
  · simp [gluing_cocycle_residual, h]
  · simp [gluing_cocycle_residual, h]
    intro hEq
    have h10 : (1 : Std.U64) = 0 := by injection hEq
    exact Nat.succ_ne_zero 0 h10

/-- The frontier step returns the new frontier and the union visited set. -/
theorem frontier_step_mask_ok (visited adjacency_row : Std.U64) :
    frontier_step_mask visited adjacency_row =
      Result.ok (adjacency_row &&& (~~~ visited), visited ||| adjacency_row) := by
  rfl

/-- Zero Cayley parameters produce no rotation. -/
theorem cayley_zero_parameters :
    cayley_so2_rational_num_den (0 : Std.I64) (0 : Std.I64) = Result.ok none := by
  rfl

/-- The named alias agrees with the core Cayley model. -/
theorem cayley_alias_ok (theta_num theta_den : Std.I64) :
    cayley_so2_rational theta_num theta_den =
      cayley_so2_rational_num_den theta_num theta_den := by
  rfl

end AfterCodeVerification.Generated
