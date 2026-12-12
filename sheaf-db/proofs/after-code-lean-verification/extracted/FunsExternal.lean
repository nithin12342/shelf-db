-- Timestamp: 2026-12-12_11-27-07 +05:30
-- Remote: origin https://github.com/nithin12342/shelf-db.git
-- Branch: combined-stack-feature-improvement
-- Base commit: 917d27382936a58e7c95dd98f1be8340af934e66
--
-- FunsExternal.lean - explicit models for the two Rust core operations that
-- Aeneas marks as external. These are definitions, not axioms.

module
public import Aeneas
public import SheafVerifExtract.Types
@[expose] public section
open Aeneas Aeneas.Std Result ControlFlow Error
set_option linter.dupNamespace false
set_option linter.hashCommand false
set_option linter.unusedVariables false
set_option linter.style.whitespace false
set_option linter.style.setOption false
set_option linter.style.longLine false
set_option linter.internalConstructors false

set_option maxHeartbeats 1000000
set_option maxRecDepth 2048
open sheaf_verif_extract

/-- Rust `?` on Option. `some` continues; `none` breaks with a residual. -/
@[rust_fun
  "core::option::{core::ops::try_trait::Try<core::option::Option<@T>>}::branch"]
def core.option.Option.Insts.CoreOpsTry_traitTry.branch
  {T : Type _} (value : Option T) :
  Result (core.ops.control_flow.ControlFlow (Option Never) T) :=
  match value with
  | some v => ok (core.ops.control_flow.ControlFlow.Continue v)
  | none => ok (core.ops.control_flow.ControlFlow.Break none)

/-- Convert a `None` residual into an `Option T` result. -/
@[rust_fun
  "core::option::{core::ops::try_trait::FromResidual<core::option::Option<!>> for core::option::Option<T>}::from_residual"]
def core.option.Option.Insts.CoreOpsTry_traitFromResidualOptionNever.from_residual
  (T : Type _) (residual : Option Never) : Result (Option T) :=
  match residual with
  | none => ok none
