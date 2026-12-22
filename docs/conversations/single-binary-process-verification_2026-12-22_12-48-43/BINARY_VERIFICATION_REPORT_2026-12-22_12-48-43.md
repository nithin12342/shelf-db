# Single binary process verification 2026-12-22_12-48-43

Timestamp: 2026-12-22 12:48:43 +05:30.
Remote: origin https://github.com/nithin12342/shelf-db.git.
Branch: combined-stack-feature-improvement.
Base top commit: a0ab9928185ed31ce9034ae814c58ab5d87f323e.
Installed binary: `sheaf-db/target/install/shelfdb_all.exe`.
Binary SHA-256: 0E331C1CBF05D4B13B234243A9F08B545F4924420806B6CE8EA5B278CB8269D0.

Result: The complete application now builds as one native binary, installs locally, and passes every feature from seven separate operating system processes. No fallback is activated. Native math, native storage, and native write ahead log tiers are linked.

Table 1 answers this question: what did each installed binary command return? Rows are commands. Columns are the command, the observed JSON summary, and the status.

| Command | Observed JSON summary | Status |
|---|---|---|
| `native` | kernel true, storage true, WAL true, source cpp23, fallback false | PASS |
| `meta` | 100 rows, 101 slots, 100 resolved, fallback false | PASS |
| `seq` | 68874 bytes moved to memory, five tier reports | PASS |
| `dist` | quorum, HLC, LWW, two phase commit, hash, idempotency, backpressure, aggregation, gossip all pass | PASS |
| `pipeline` | 64 byte work item, 32 byte manifest, zero arena growth, equal to oracle | PASS |
| `cluster` | three nodes, two TCP claims, agreed value 100 | PASS |
| `sqlite` | nine SQLite equivalence cases pass | PASS |

1. The binary was built with the GNU Rust toolchain and native tiers linked.
2. The C++23 kernel used g++ because the Zig C++ driver lacks standard headers on this host.
3. The WAL C tier used gcc. The storage tier used Zig.
4. The linker used `-l stdc++` because the native kernel build emits `-nostdlib++`.
5. The process level test `t_installed_binary.rs` spawned seven separate processes and parsed each JSON result.
6. The full workspace test then passed with 184 passing test result lines and zero failed targets.

Table 2 answers this question: which commands produced the process evidence? Rows are commands. Columns are the command and the observed result.

| Command | Observed result |
|---|---|
| `cargo +stable-x86_64-pc-windows-gnu build -p sheaf-app --release --bin shelfdb_all` | Finished release profile |
| `target/install/shelfdb_all.exe native` | fallback_activated false, spectral_source cpp23 |
| `target/install/shelfdb_all.exe meta` | resolved 100 of 100 keys |
| `target/install/shelfdb_all.exe seq` | storage_to_ram_bytes 68874 |
| `target/install/shelfdb_all.exe dist` | aggregate_sum 470564.0, all booleans true |
| `target/install/shelfdb_all.exe pipeline` | equal_to_oracle true, work_item_bytes 64 |
| `target/install/shelfdb_all.exe cluster` | agreed_value 100 |
| `target/install/shelfdb_all.exe sqlite` | cases 9 |
| `cargo +stable-x86_64-pc-windows-gnu test -p sheaf-app --test t_installed_binary -- --nocapture` | 7 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-gnu test --workspace` | 184 ok result lines, 0 failed targets |

WARNING: Do not run this binary with `SHEAF_NATIVE_DISABLE=1` if the claim is no fallback. That environment forces the Rust fallback tiers.

NOTE: The raw process log is `docs/conversations/finish-all-plans-execution_2026-12-22_11-15-40/mass_execution_results/logs/installed_binary_commands.log`.

NOTE: No push occurred. Central instructions require explicit user approval before a push.
