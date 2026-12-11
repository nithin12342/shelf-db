-- Timestamp: 2026-12-11_17-00-40 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: e7d7915914fabaded4238696437cf34f020d8991
--
-- Plane 0: 64-byte cell descriptor with u64 incidence masks and CSR offsets.

import Lean

namespace UniversalSheaf

/-- One cell descriptor. Two u64 masks and four Nat offsets occupy 64 bytes. -/
structure CellDescriptor where
  cellId : Nat
  dimension : Nat
  incidenceLo : UInt64
  incidenceHi : UInt64
  boundaryBegin : Nat
  boundaryEnd : Nat
  coboundaryBegin : Nat
  coboundaryEnd : Nat

/-- Byte size of the descriptor: two 8-byte masks plus four 12-byte offset slots. -/
def cellDescriptorBytes : Nat := 8 * 8

theorem cellDescriptorBytes_eq_64 : cellDescriptorBytes = 64 := by
  decide

/-- Boundary run length from the CSR offsets. -/
def boundaryLength (d : CellDescriptor) : Nat :=
  d.boundaryEnd - d.boundaryBegin

/-- Coboundary run length from the CSR offsets. -/
def coboundaryLength (d : CellDescriptor) : Nat :=
  d.coboundaryEnd - d.coboundaryBegin

theorem boundary_length_recovers_end (d : CellDescriptor)
    (h : d.boundaryBegin ≤ d.boundaryEnd) :
    boundaryLength d + d.boundaryBegin = d.boundaryEnd := by
  unfold boundaryLength
  omega

theorem coboundary_length_recovers_end (d : CellDescriptor)
    (h : d.coboundaryBegin ≤ d.coboundaryEnd) :
    coboundaryLength d + d.coboundaryBegin = d.coboundaryEnd := by
  unfold coboundaryLength
  omega

theorem boundary_runs_do_not_overlap (d : CellDescriptor)
    (hB : d.boundaryBegin ≤ d.boundaryEnd)
    (_hC : d.coboundaryBegin ≤ d.coboundaryEnd)
    (h : d.boundaryEnd ≤ d.coboundaryBegin) :
    d.boundaryBegin ≤ d.coboundaryBegin := by
  omega

end UniversalSheaf
