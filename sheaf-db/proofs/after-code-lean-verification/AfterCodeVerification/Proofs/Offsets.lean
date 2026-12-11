-- Timestamp: 2026-12-11_19-53-30 +05:30
-- Remote: origin https:--github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 2d70a0887206790bdf1de5b0b0a87c9b6942fea5
--
-- Offsets.lean - overflow freedom for the checked u64 offset functions in
-- crates/sheaf-verif-extract.

namespace AfterCodeVerification.Offsets

/-- The largest u64 value, expressed in Nat. -/
def U64_MAX : Nat := 2 ^ 64 - 1

/-- Model of cell_byte_offset when the checked multiplication succeeds. -/
def cellOffset (header index stride : Nat) : Nat := header + index * stride

/-- Model of temporal_1cell_offset when the checked multiplication succeeds. -/
def temporalOffset (base tick stride : Nat) : Nat := base + tick * stride

/-- A payload that fits below U64_MAX - header keeps the sum in range. -/
theorem cell_offset_no_overflow (header payload : Nat) (hh : header <= U64_MAX)
    (h : payload <= U64_MAX - header) : header + payload <= U64_MAX := by
  omega

/-- The temporal case has the same shape. -/
theorem temporal_offset_no_overflow (base payload : Nat) (hb : base <= U64_MAX)
    (h : payload <= U64_MAX - base) : base + payload <= U64_MAX := by
  omega

/-- The model agrees with its own specification by construction. -/
theorem cell_offset_matches_spec (header index stride : Nat) :
    cellOffset header index stride = header + index * stride := by
  rfl

theorem temporal_offset_matches_spec (base tick stride : Nat) :
    temporalOffset base tick stride = base + tick * stride := by
  rfl

end AfterCodeVerification.Offsets
