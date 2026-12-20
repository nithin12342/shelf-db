-- Timestamp: 2026-12-20_00-00-00 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: bbcaf14837a34c6c795dfc842a4db92575c851d0
--
-- Aeneas.lean - small executable model of the Aeneas runtime names used by
-- The model adds no unproved constants.
-- Aeneas backend so the generated proof can compile on this host.

namespace Aeneas

abbrev Never := Empty

namespace Std

abbrev U64 := Nat
abbrev I64 := Int

namespace U64

def limit : Nat := 2 ^ 64

def checked_mul (a b : U64) : Option U64 :=
  if a * b < limit then some (a * b) else none

def checked_add (a b : U64) : Option U64 :=
  if a + b < limit then some (a + b) else none

def checked_sub (a b : U64) : Option U64 :=
  if b <= a then some (a - b) else none

end U64

namespace I64

def lower : Int := -(2 ^ 63)
def upper : Int := 2 ^ 63 - 1

def in_range (v : Int) : Bool := lower <= v && v <= upper

def checked_mul (a b : I64) : Option I64 :=
  if in_range (a * b) then some (a * b) else none

def checked_add (a b : I64) : Option I64 :=
  if in_range (a + b) then some (a + b) else none

def checked_sub (a b : I64) : Option I64 :=
  if in_range (a - b) then some (a - b) else none

end I64

end Std

end Aeneas

namespace Std
abbrev U64 := Aeneas.Std.U64
abbrev I64 := Aeneas.Std.I64
end Std

abbrev U64 := Aeneas.Std.U64
abbrev I64 := Aeneas.Std.I64

namespace U64
def checked_mul := Aeneas.Std.U64.checked_mul
def checked_add := Aeneas.Std.U64.checked_add
def checked_sub := Aeneas.Std.U64.checked_sub
end U64

namespace I64
def checked_mul := Aeneas.Std.I64.checked_mul
def checked_add := Aeneas.Std.I64.checked_add
def checked_sub := Aeneas.Std.I64.checked_sub
end I64

instance : Complement Nat where
  complement x := Nat.xor x (2 ^ 64 - 1)

abbrev Result (α : Type) := Except String α

namespace Result

def ok {α : Type} (x : α) : Result α := Except.ok x

def err {α : Type} (message : String) : Result α := Except.error message

end Result

def lift {α : Type} (x : α) : Result α := Result.ok x

namespace Error
end Error

namespace core.ops.control_flow

inductive ControlFlow (ε α : Type) where
  | Continue : α → ControlFlow ε α
  | Break : ε → ControlFlow ε α

end core.ops.control_flow

abbrev ControlFlow := core.ops.control_flow.ControlFlow

namespace ControlFlow

def Continue {ε α : Type} (x : α) : ControlFlow ε α :=
  core.ops.control_flow.ControlFlow.Continue x

def Break {ε α : Type} (x : ε) : ControlFlow ε α :=
  core.ops.control_flow.ControlFlow.Break x

end ControlFlow
