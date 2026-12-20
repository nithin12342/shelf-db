# Full tick pair evidence: Kdb+ versus ShelfDB

Timestamp: 2026-12-20_16-44-45, local time 16:44:45 +05:30 (Asia/Kolkata).
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Top commit at writing: `1d5d498624f31bc648561f4f4180c553484cd214`.
Observed start: 2026-12-20T16:43:40+05:30.
Observed end: 2026-12-20T16:44:37+05:30.

## 1. Result

ShelfDB measured four tick queries on a full 100,000-row deterministic series.
Kdb+ did not run. The license file is present, but PyKX and q are unavailable.
Record `unsupported` for Kdb+. Do not report a Kdb+ margin.

## 2. Data set

The driver generated 100,000 deterministic rows in `tick.csv`. File size is
1,988,890 bytes. Fingerprint is `307d3fe453f22d44`. This is the complete
generated series for this pair, not a sample of a larger series.

## 3. Measured ShelfDB times

Table 1 answers this question: what ShelfDB measured on each tick query. Rows
are queries. Columns are the query, the scanned rows, the output rows, the CSV
load time in microseconds, the query time in microseconds, and the status.

| Query | Scanned rows (count) | Output rows (count) | CSV load time (microseconds) | Query time (microseconds) | Status |
|---|---:|---:|---:|---:|---|
| window | 100,000 | 1,667 | 404,977 | 10,782,302 | Pass |
| slice | 100,000 | 1 | 370,941 | 9,421,268 | Pass |
| point | 100,000 | 1 | 375,020 | 9,348,161 | Pass |
| scan | 100,000 | 1 | 331,955 | 8,863,678 | Pass |

The backend source was `cpp23` native. No fallback occurred.

## 4. Kdb+ blocker

The exact cause from the evidence JSON is this text.

`PyKX unavailable; license file present at C:\Users\thela\.kx\kc.lic (434 bytes); no q executable on PATH; python: Python exited 9009: Python was not found; python3: Python exited 9009: Python was not found.`

## 5. Gates

1. One engine path ran at a time. PASS.
2. The full 100,000-row generated series was used. PASS.
3. ShelfDB used the production tick path. PASS.
4. The Kdb+ path is recorded as unsupported with its named cause. PASS.
5. Two tests passed, including a byte-for-byte comparison of two generated runs. PASS.
6. The evidence JSON names the remote, branch, commit, times, and hardware. PASS.

## 6. Evidence files

- `results/full_kdb_pair_2026-12-20_16-43-39/FULL_KDB_SHELFB_PAIR_2026-12-20_16-44-45.json`
- `sheaf-db/crates/sheaf-trilateral/src/bin/full_kdb_driver.rs`

## 7. Warnings and cautions

- **CAUTION:** ShelfDB time covers the full 100,000-row bulk TQL program. Do
  not compare it with the 379.8 microsecond hot-path number in
  `docs/reports/KDB_TIMESERIES_COMPARISON_2026-10-27.md`.
- **CAUTION:** No Kdb+ margin exists. Do not invent one.
- **NOTE:** Python entries in PATH are Microsoft Store shortcuts. They exit
  with code 9009. The license file exists, but no usable interpreter or q
  executable exists.
