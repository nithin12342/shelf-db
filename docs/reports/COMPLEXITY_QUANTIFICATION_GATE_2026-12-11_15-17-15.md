# Quantification gate G1

Timestamp: 2026-12-11_15-17-15 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Base commit: `8b47073add33856dfcc95dee2eb41e3b47f2e682`.

## 1. Result

Gate G1 does not pass. The source `complexity.txt` holds 89 operation rows. Only 32 rows state both the classical complexity and the ShelfDB complexity completely. The other 57 rows have a truncated ShelfDB cell. The missing text is not present elsewhere in the bundle. I do not invent a complexity value. Each of those 57 operations is `unsupported` with the named cause `source complexity cell truncated`.

## 2. Table 1, gate state

Each row is one gate. The last column gives the evidence.

| Gate | Requirement | State | Evidence |
|---|---|---|---|
| G1a | Parse all 89 rows | pass | 89 rows extracted |
| G1b | State both complexities for every row | fail | 32 complete, 57 truncated |
| G1c | Mark missing values as unsupported | pass | 57 rows named in the verdict register |
| G1d | Recover missing values from other bundle files | fail | No alternative complexity table found |

The complete row list is in `COMPLEXITY_OPERATION_VERDICTS_2026-12-11_14-47-58.md`. Each truncated row carries the cause in its remark column.

## 3. Recoverable summary claims

Three claims remain complete in the summary section of `complexity.txt`. These are not enough to close G1.

| Core shift | Source line | Stated bound |
|---|---:|---|
| Relational and graph joins | 275 | O(\|X_U\| / 512 + K) |
| Morphism and linear transforms | 278 | O(1) per stalk |
| Time-series and streaming ingestion | 281 | O(1) append, O(N / 16) downsample |

## 4. Named cause for each unsupported row

Every one of the 57 unsupported rows shares one cause. A `|` character inside a LaTeX expression broke the Markdown table cell. The source file drops the remainder of the expression. The operation name and the classical complexity remain. The ShelfDB complexity does not. No proof gate can use a missing value.

## 5. Consequence for the next gates

1. G2 experiments can still run for the 32 complete rows and for the three recoverable summary claims.
2. G3 cannot assert a Lean bound for an operation whose reference bound is missing. The bound must come from the new architecture model, not from the damaged file.
3. G4 can measure only operations with a declared model and a running opponent.
4. G5 stays blocked for every unsupported row.

## 6. Warnings and notes

- **CAUTION:** Do not treat an unsupported row as a loss. The cause is a source defect, not a measured result.
- **NOTE:** I did not edit `complexity.txt`. It is historical evidence inside the extracted ZIP.
- **NOTE:** No push was made.
