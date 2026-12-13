import Lake
open Lake DSL

require aeneas from "/root/verif-tools/aeneas/backends/lean"

package after_code_verification {}

@[default_target] lean_lib «AfterCodeVerification»

@[default_target] lean_lib SheafVerifExtract.Types {
  srcDir := "extracted"
}

@[default_target] lean_lib SheafVerifExtract.FunsExternal {
  srcDir := "extracted"
}

@[default_target] lean_lib SheafVerifExtract.Funs {
  srcDir := "extracted"
}

@[default_target] lean_lib «SheafVerifExtract» {
  srcDir := "extracted"
}
