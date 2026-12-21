-- Timestamp: 2026-12-21_09-29-08 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: dc858d9ee9ec55a18e3926028ba6fd8c94215012
--
-- Contracts.lean - production contracts beyond the 7 extracted helpers (F29).
-- Each definition mirrors one pure function in
-- crates/sheaf-verif-extract/src/production_contracts.rs.

namespace AfterCodeVerification.Contracts

/-- A request is valid when the language is tql and the query fits the limit. -/
def requestValid (isTql : Bool) (queryLen maxRequestBytes : Nat) : Bool :=
  decide (queryLen <= maxRequestBytes) && isTql

/-- A fiber plan fits when its step count is at most the work budget. -/
def planFits (stepCount maxWork : Nat) : Bool :=
  decide (stepCount <= maxWork)

/-- A WAL frame sequence is next when it equals lastApplied + 1. -/
def walSequenceNext (frameSeq lastApplied : Nat) : Bool :=
  frameSeq == lastApplied + 1

/-- Every cell has at least one owner in the cover. -/
def coverComplete (owners : List Nat) : Bool :=
  owners.all (fun count => decide (count > 0))

/-- Two local values agree when they are equal. -/
def gluingResidual (a b : Nat) : Nat :=
  if a == b then 0 else 1

/-- A tile fits a tier when its byte length is at most the tier capacity. -/
def tileFits (tileBytes capacityBytes : Nat) : Bool :=
  decide (tileBytes <= capacityBytes)

/-- A list of tile lengths covers a segment when their sum reaches it. -/
def tilesCover (segmentBytes : Nat) (tiles : List Nat) : Bool :=
  decide (segmentBytes <= tiles.sum)

end AfterCodeVerification.Contracts
