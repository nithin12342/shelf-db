# Conversation record: Linux kernel bypass verification

Timestamp: 2026-12-22 13:48:16 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Commit before start: 72721bb235f85fe4ed0b6558638d6f8553d58445.
Commit after end: b3cfc56a7810971ea21e04498041ef6e4bb36df4.
Top commit: b3cfc56a7810971ea21e04498041ef6e4bb36df4.

## Objective

Answer whether the combined stack, sequential memory layout, universal sheaf complexity verification, Linux kernel bypass, and maximum hardware speed are done. Verify with the installed binary. Where Linux is not verified on Windows, build and execute the Rust binary in a Linux environment.

## Modified files

1. `sheaf-db/crates/sheaf-app/src/bin/shelfdb_all.rs` and `linux.rs`. Objective: expose the io_uring capability through the installed binary.
2. `sheaf-db/crates/sheaf-app/tests/t_installed_binary.rs`. Objective: add the Windows kernel bypass gate test.
3. `sheaf-db/native/wal-c/src/registered_buffers.c`. Objective: define GNU source for Linux io_uring constants.
4. `docs/conversations/finish-all-plans-execution_2026-12-22_11-15-40/mass_execution_results/cases.csv`. Objective: append Windows and Linux kernel bypass cases.
5. `docs/conversations/linux-kernel-bypass-verification_2026-12-22_13-48-16/`. Objective: hold the answer report, Linux verification log, and reproducible build scripts.

## Result

1. Combined language stack and sequential memory layout are verified by the installed Windows binary.
2. Linux io_uring capability is verified in WSL Ubuntu 22.04 with available true and reason Linux kernel io_uring interface.
3. The Rust io_uring ring wrapper reports that ring submission is not linked. The C write ahead log is compiled with the Linux io_uring define.
4. Full complexity verification for hundreds of operations is not done. The Lean audit records 89 rows, 32 complete, and 57 unquantifiable.
5. Maximum theoretical hardware speed is not proven.
6. Full Windows workspace passed with 184 ok result lines and zero failed targets.
7. No push occurred. Central instructions require explicit user approval before a push.
