# Linux and architecture answer 2026-12-22_13-48-16

Timestamp: 2026-12-22 13:48:16 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit: 72721bb235f85fe4ed0b6558638d6f8553d58445.

Result: The combined language stack and the sequential memory layout are working and verified by the installed binary. Linux kernel io_uring capability is verified in the Windows Subsystem for Linux environment. The full time complexity table for hundreds of operations is not verified. Maximum theoretical hardware speed is not verified.

Table 1 answers this question: which requested items are done? Rows are items. Columns are the item, the verdict, and the evidence.

| Item | Verdict | Evidence |
|---|---|---|
| Combined stack with each language in its best role | Yes on Windows. Partial on Linux | Windows `native`: kernel true, Zig storage true, C WAL true, source cpp23, fallback false. Linux WSL `native`: kernel true, WAL true, source cpp23, fallback false, storage false |
| Sequential memory layout | Yes | `meta`: 100 rows, 101 slots, 100 resolved. `seq`: 68874 bytes moved to memory with five tier reports |
| Universal improved sheaf architecture with all time complexities of hundreds of operations verified | No | `docs/reports/LEAN_COMPLEXITY_AUDIT_2026-12-11_14-53-04.md` records 89 rows, 32 complete, 57 unquantifiable. Most complexity claims are model inequalities, not measured wall time |
| Linux kernel bypass | Capability verified. Ring submission wrapper not linked | Windows `io_uring`: available false, reason not Linux. WSL `io_uring`: available true, reason Linux kernel io_uring interface, open error io_uring ring submission is not linked in this build |
| Full architectural speed at maximum hardware capacity | No | Measured pipeline and scan results exist. No claim of maximum capacity is proven. The hardware tier report names absent hard drive, separate solid state drive, and cache transfer counters |

1. The installed Windows binary is `sheaf-db/target/install/shelfdb_all.exe`. It reports native tiers linked and fallback false.
2. A Linux Rust binary was built in the Ubuntu Windows Subsystem for Linux environment. The build used Linux Zig 0.17.1, clang with a C++23 to C++2b wrapper, gcc C11 WAL, and Rust release.
3. The Linux binary confirmed the kernel io_uring interface with `available: true` and `reason: Linux kernel io_uring interface`.
4. The Linux Rust ring wrapper still reports `io_uring ring submission is not linked in this build`. The C WAL is compiled with the Linux io_uring define.
5. No Docker, Podman, or youki command exists on this host. The Rust Linux binary was built and executed in the Windows Subsystem for Linux environment instead.
6. The full workspace passed on Windows after the Linux build with 184 passing test result lines and zero failed targets.

Table 2 answers this question: what did the installed binary commands return? Rows are commands. Columns are the command, the observed result, and the status.

| Command | Observed result | Status |
|---|---|---|
| `native` on Windows | kernel true, storage true, WAL true, source cpp23, fallback false | PASS |
| `meta` on Windows | 100 rows, 101 slots, 100 resolved | PASS |
| `seq` on Windows | 68874 bytes moved to memory | PASS |
| `dist` on Windows | all distributed primitives pass | PASS |
| `pipeline` on Windows | 64 byte item, equal to oracle, zero arena growth | PASS |
| `cluster` on Windows | three nodes, agreed value 100 | PASS |
| `sqlite` on Windows | nine equivalence cases pass | PASS |
| `io_uring` on Windows | available false, reason not Linux | PASS as named gate |
| `io_uring` in WSL Linux | available true, reason Linux kernel io_uring interface | PASS as capability |
| `native` in WSL Linux | kernel true, WAL true, source cpp23, fallback false, storage false | Partial |

WARNING: Do not claim all hundreds of time complexities are verified. The complexity audit marks 57 rows unquantifiable and separates model inequalities from measured execution.

NOTE: The Linux log is `WSL_VERIFICATION_2026-12-22_13-48-16.txt` in this folder.
