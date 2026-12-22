# Find prior Lean complexity proofs 2026-12-22_20-45-06

Timestamp: 2026-12-22 20:45:06 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit before work: b10054d4d363daec6e67fe8ac4fbef3ffe81a0ce.
Top commit after work: recorded in the commit of this file.
Agentic IDE: OpenCode.
No remote push occurred in this session.

## Objective

Find whether any Lean folder other than `Lean Architecture Prover` already
proves architecture time and space complexity dominance or factor separations
against reference database architectures.

## Method

1. Scanned all 968 `.lean` files outside the protected archive, `.lake`, and
   `target` folders.
2. Excluded the 876 files in the two `LoopProofs` copies (602 trivial API-size
   theorems, two copies).
3. Searched the remaining 205 unique files for complexity, lower bound,
   dominance, optimality, separation, asymptotic, quadratic, logarithm, and
   classical terms.
4. Read the candidate proof modules and compared their claims with the 12
   modules in `Lean Architecture Prover`.

## Result

No other Lean folder proves the same full claim. Other folders hold earlier,
narrower proofs: hard-coded fixture counts, tautological cost inequalities,
conditional bounds, or functional and structural contracts. Only
`Lean Architecture Prover` has general lower bounds, explicit reference
architecture models, factor separation theorems, space bounds, a refuted
universal claim, and master conjunction theorems.

## Key evidence

1. `sheaf-db/proofs/universal-sheaf` and its `tools_work` copy are
   byte-identical. `declaredUniversalClassical` is defined equal to
   `universalBound`, and `databaseRowNew` is `universalBound` minus two
   constant steps. The 88 row theorems prove `a + b <= a + b + 1 + 1`.
2. `ComplexityTxt` holds 25 hard-coded rows at N = 1,000,000 with 23 improved
   and 2 lagging (PFCOUNT and graph BFS). `ArchitectureWins` holds the same 25
   rows with all 25 improved after the graph BFS model change.
3. `FullArchitecture/OperationCosts.lean` defines new cost 1 and baseline
   cost 2 by definition.
4. `sheaf-db/proofs` root and `after-code-lean-verification` prove optimizer
   identities, gluing, cohomology, spectral algebra, and code contracts.
5. `QuantileStride` proves 4 conditional cost bounds and no space comparison.
6. `ArrowComplexity` proves one byte fixture: 16,125,000 against 24,000,000.
7. `tools_work/` is gitignored. Only one shell script is tracked there.
8. `Lean Architecture Prover` has 0 `sorry` and 0 `native_decide`.

NOTE: The protected archive stayed excluded from all scans.
