# Complexity and speed completion report 2026-12-22_15-03-42

Timestamp: 2026-12-22 15:03:42 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit: 8dd235a877948d67c167f0e955800f77f73dde9c.
Old installed binary deleted: `sheaf-db/target/install/shelfdb_all.exe`.
New installed binary SHA-256: A13C0C83E73AF93D05850AC7C270160497330ED09CE2E40D0E377432A5C1D9F6.

Result: The installed binary now has `complexity` and `speed` commands. 220 real operations pass against CSV oracles. Hardware floors are measured on this host. The sanitized complexity inventory has 89 rows. Full verification of all 89 rows is not complete because 60 rows are model only and 28 rows are unimplemented. Maximum theoretical hardware speed is not proven; measured floors and gaps are reported.

Table 1 answers this question: what did the new binary commands return? Rows are commands. Columns are the command, the observed result, and the status.

| Command | Observed result | Status |
|---|---|---|
| `complexity` | 220 operations, 220 verified, 326533000 ns total, 1484240 ns per operation | PASS |
| `complexity` scan scaling | 1000 rows 19172200 ns, 10000 rows 231652800 ns, ratio 12.0827 | Measured |
| `speed` copy floor | 9.872 GB/s single thread over 50331648 bytes | Measured |
| `speed` file read floor | 3.205 GB/s sequential read over 50331648 bytes | Measured |
| `speed` durable write floor | 791950 ns p50 fsync over 4096 bytes | Measured |
| `speed` production scan | floor 24390.538 ns, full 10000 row insert plus SUM 250461500 ns, gap 10268.798 times | Measured |

1. The complexity corpus ran 100 customer id point filters, 100 customer balance point filters, 10 bulk aggregate scans, and 10 bulk range filters.
2. Every expected value came from real frozen CSV rows inside the production command. No constant produced an expected result.
3. The speed command measures hardware floors on this host. The production scan basis is 10000 bulk inserts plus the SUM aggregate. It is not a pure scan of a prebuilt segment.
4. The repaired complexity inventory is `docs/reports/COMPLEXITY_SANITIZATION_2026-12-22_14-49-00.md`. It contains 89 rows, 6 appended rows, 60 MODEL rows, 1 MEASURED row, and 28 UNIMPLEMENTED rows.
5. Ten process level tests passed against the new installed binary. The full native workspace test reported 186 passing test result lines and zero failed targets.

Table 2 answers this question: what is the status of the 89 complexity rows? Rows are status classes. Columns are the class, the row count, and the meaning.

| Class | Row count | Meaning |
|---|---:|---|
| MODEL | 60 | Lean or model inequality only. Not measured wall time. |
| MEASURED | 1 | Real execution evidence exists in committed reports. |
| UNIMPLEMENTED | 28 | The referenced operation is absent from production code. |

WARNING: Do not report full time complexity verification for all 89 rows. 28 rows are absent from production code and 60 rows are model only.

WARNING: Do not report maximum theoretical hardware speed. The binary reports measured floors and measured gaps on this host only.

NOTE: Raw logs are in `docs/conversations/complete-complexity-speed_2026-12-22_14-49-00/logs/`.

NOTE: No push occurred. Central instructions require explicit user approval before a push.
