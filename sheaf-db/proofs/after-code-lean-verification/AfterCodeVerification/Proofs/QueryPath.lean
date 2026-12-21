-- Timestamp: 2026-12-21_09-29-08 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
--
-- Proofs/QueryPath.lean - query validation and lowering contracts (F29).

import AfterCodeVerification.Contracts

namespace AfterCodeVerification.Proofs.QueryPath

open AfterCodeVerification.Contracts

/-- A SQL language request is never valid. -/
theorem sql_request_not_valid (queryLen maxRequestBytes : Nat) :
    requestValid false queryLen maxRequestBytes = false := by
  simp [requestValid]

/-- A TQL request is valid exactly when the query fits the limit. -/
theorem tql_request_valid_iff (queryLen maxRequestBytes : Nat) :
    requestValid true queryLen maxRequestBytes = true ↔ queryLen <= maxRequestBytes := by
  simp [requestValid]

/-- A plan within the work budget passes the lowering gate. -/
theorem plan_within_budget_passes (stepCount maxWork : Nat) :
    stepCount <= maxWork → planFits stepCount maxWork = true := by
  intro h
  simp [planFits, h]

/-- A plan over the work budget fails the lowering gate. -/
theorem plan_over_budget_fails (stepCount maxWork : Nat) :
    stepCount > maxWork → planFits stepCount maxWork = false := by
  intro h
  have hnot : ¬ stepCount <= maxWork := Nat.not_le_of_gt h
  simp [planFits, hnot]

end AfterCodeVerification.Proofs.QueryPath
