# Non-PASS Cases Classification: Hardware, Server Setup, and CUDA Tags

Timestamp: 2026-12-23_15-52-00 +05:30.
Remote: `origin https://github.com/nithin12342/shelf-db.git`.
Branch: `combined-stack-feature-improvement`.
Start commit: `7b80ca9178bc66bbc2bb3a2ef7d277b7540de8ff`.
End commit: updated in commit below (see `git log -n 1` for this file).

## 1. Result

This addendum classifies every non-PASS case from the 2026-12-21 233-row ledger (`sheaf-db/results/verification_2026-12-21_08-48-39/cases.csv`) without altering the original historical evidence file.
Fifteen of the 21 cases now pass in WSL2 or Windows GNU. Six cases remain tagged as requiring external hardware, multi-host server setup, CUDA/GPU, or Windows MSVC Build Tools.

## 2. Tagged classification matrix

Table 1 answers this question: which cases now pass locally, and which cases require hardware, server setup, CUDA, or host toolchain support?
Rows are case groups. Columns are the case identifier, subsystem, requirement tag, observed evidence, and current status.

| Case | Subsystem | Requirement tag | Observed evidence | Status |
|---|---|---|---|---|
| `C-212` | `io_uring` (`platform_uring.c`) | None (Linux WSL2 kernel ready) | `IO_URING_OK fd=3 flags=0x0`, `PLATFORM_URING_EXIT=0` | Pass (WSL2) |
| `C-213` | `registered_buffers.c` | None (Linux WSL2 ready) | `REGBUF_EXIT=0` with `-DSHEAF_WAL_URING` | Pass (WSL2) |
| `C-214` | Huge pages (`huge_pages.c`) | Linux root `sysctl` (resets on WSL restart) | `vm.nr_hugepages=16`, `HUGE_ALLOC_OK free_rc=0`, `HUGE_LIVE_EXIT=0` (fix `7b80ca9`) | Pass (WSL2) |
| `C-215` | eBPF (`sheaf_vfs.bpf.c`) | Linux `libbpf-dev` | Installed `libbpf-dev`, `EBPF_CLANG_EXIT=0` (`/tmp/sheaf_vfs.bpf.o`, 1424 bytes) | Pass (WSL2) |
| `C-223`..`C-231` | 9 `t_sqlite_equivalence` tests | None (Windows GNU ready) | `9 passed; 0 failed` (`0.14s`, `SQLITE_EXIT=0`) | Pass (GNU) |
| `C-232` | `sheaf-native math_parity` | None (Windows GNU ready) | `4 passed; 0 failed` (`0.00s`, `MATH_PARITY_EXIT=0`) | Pass (GNU) |
| `C-233` | `sheaf-native rle_parity` | None (Windows GNU ready) | `1 passed; 0 failed` (`0.00s`, `RLE_PARITY_EXIT=0`) | Pass (GNU) |
| `C-217` | HDD tier (`hdd_tier`) | Storage tier config (virtual `ROTA=1` disks visible) | `lsblk` shows `sda..sdd` (`ROTA=1`) in WSL2; no mount config set | `NEEDS_STORAGE_CONFIG` |
| `C-216` | RDMA (`RoceAdapter`) | Hardware: RDMA / RoCE NIC | `ibv_devices` absent on this laptop | `REQUIRES_HARDWARE` |
| `C-218` | CUDA (`probe_host().cuda`) | Hardware + CUDA: NVIDIA GPU + CUDA toolkit | `nvidia-smi` absent; excluded per user instruction | `REQUIRES_CUDA_HARDWARE` |
| `C-219` | `check_boundary_agreement` multi-host | Server setup: multi-host cluster | Single host only; deferred per user instruction | `REQUIRES_SERVER_SETUP` |
| `C-220` | `acquire_distributed_lock` | Server setup: multi-host cluster | Single host only; deferred per user instruction | `REQUIRES_SERVER_SETUP` |
| `C-222` | Default Windows MSVC workspace test | Host toolchain: MSVC Build Tools (`link.exe`) | `link.exe` absent on Windows; GNU target passes | `REQUIRES_MSVC_TOOLCHAIN` |

## 3. Summary counts (233-row effective view)

1. `PASS`: **227** (`212` original + `C-212`, `C-213`, `C-214`, `C-215`, `C-223`..`C-233`).
2. `NEEDS_STORAGE_CONFIG`: **1** (`C-217`).
3. `REQUIRES_HARDWARE`: **1** (`C-216` RDMA NIC).
4. `REQUIRES_CUDA_HARDWARE`: **1** (`C-218` CUDA GPU).
5. `REQUIRES_SERVER_SETUP`: **2** (`C-219`, `C-220` multi-host cluster).
6. `REQUIRES_MSVC_TOOLCHAIN`: **1** (`C-222`).
7. `FAIL`: **0**.
