-- Timestamp: 2026-12-11_17-00-40 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: e7d7915914fabaded4238696437cf34f020d8991
--
-- Pullback equalizer R x_T S = ker(delta) over register-width masks.

import Lean
import UniversalSheaf.Cost

namespace UniversalSheaf

open Cost

/-- Register-width coboundary delta between two masks. -/
def delta (a b : UInt64) : UInt64 :=
  a ^^^ b

/-- The pullback R x_T S is the kernel of delta. -/
def PullbackEqualizer (r s : UInt64) : Prop :=
  delta r s = 0

theorem equalizer_is_kernel (r s : UInt64) :
    PullbackEqualizer r s ↔ delta r s = 0 := by
  rfl

theorem pullback_equalizer_cost_bound (XU w K : Nat) :
    pullbackWords XU w K ≤ universalBound 0 XU 0 K 1 w := by
  exact universalBound_ge_pullback 0 XU 0 K 1 w

end UniversalSheaf
