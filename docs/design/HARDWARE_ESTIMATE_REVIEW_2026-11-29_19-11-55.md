# Hardware review of the exhaustive benchmark time table

**Timestamp:** 2026-11-29 19:11:55 +05:30 (UTC+05:30).
**Probe window:** 2026-11-29 19:13:27 +05:30 to 2026-11-29 19:14:39 +05:30.
**Remote:** `origin https://github.com/nithin12342/shelf-db.git`.
**Branch:** `combined-stack-feature-improvement`.
**Top commit:** `08de36634fa108bddc24085fabf7f97ac9ac7d7a`.

## 1. Answer

The table is not a hardware time constraint on this host. Measured compute and memory throughput exceed the need of every named data size. The binding resources are random access memory headroom, free disk space, and setup time.

The table totals are wrong. The rows add to **64 pairs**, not 59. The rows add to **33.1 hours**, not 32.1 hours. Every row product is correct. Only the total row is wrong.

The recorded hardware limits in this repository describe a different machine. I did not use them as measurements of this host.

## 2. Hardware basis, measured on this host

Rows = component. Columns = what the host reported at probe time.

| Component | Reported value | Source |
|---|---|---|
| Processor | AMD Ryzen 3 7320U, 4 cores, 8 threads, 2401 MHz | `Win32_Processor` |
| Cache | L2 2048 KiB, L3 4096 KiB | `Win32_Processor` |
| Memory | 8 GiB, two Samsung 4 GiB modules at 5500 | `Win32_PhysicalMemory` |
| Free memory | 363 MiB at 19:11 | `Win32_OperatingSystem` |
| Page file | 19.3 GiB virtual, peak use 5158 MiB | `Win32_PageFileUsage` |
| Storage | SOLIDIGM SSDPFINW512GZL, 512 GB, NVMe bus, Healthy | `Get-PhysicalDisk` |
| Free disk | 80.4 GiB on C after probe cleanup | `Get-Volume` |
| Firmware (ROM) | Lenovo BIOS KSCN26WW, 14 April 2023 | `Win32_BIOS` |
| Operating system | Windows 11 Home, build 26200 | `Win32_OperatingSystem` |
| Toolchains | Rust 1.98, GCC 16.2 MinGW, Java 24, Docker 29.9.3 | version commands |
| Absent tool | clang | version command |

## 3. Measured throughput

All numbers below come from two runs of `flops_probe.exe`, two steady runs of `nvme_probe.exe`, and one run of `fsync_probe.exe`.

Rows = measurement. Columns = run 1, run 2, and the unit.

| Measurement | Run 1 | Run 2 | Unit |
|---|---|---|---|
| FP64 fused multiply-add | 26.439 | 25.669 | GFLOP/s |
| FP32 fused multiply-add | 61.339 | 58.900 | GFLOP/s |
| Streaming read, 256 MiB | 14.458 | 13.800 | GB/s |
| Balance, FP64 | 1.829 | 1.860 | FLOP/byte |
| Balance, FP32 | 4.243 | 4.268 | FLOP/byte |
| NVMe unbuffered write, 512 MiB | 0.953 | 1.043 | GB/s |
| NVMe unbuffered read, 512 MiB | 1.227 | 1.207 | GB/s |

The first NVMe write run was a cold outlier at 0.033 GB/s. I did not use it as a steady result. The first read run measured 1.109 GB/s.

Rows = durability case. Columns = measured value and unit.

| Durability case | Measured | Unit |
|---|---|---|
| 4 KiB buffered write plus `FlushFileBuffers`, 1000 operations | 0.6898 | ms per operation |

The processor supports Advanced Vector Extensions 2 and fused multiply-add. It does not support Advanced Vector Extensions 512. Any recorded claim that uses Advanced Vector Extensions 512 does not describe this host.

## 4. Hardware basis recorded in the repository, not used here

`docs/design/VON_NEUMANN_LIMITS.md` and `docs/design/VON_NEUMANN_LIMITS_STORAGE.md` name an Intel Core i7-1165G7 with 16 GiB of double data rate type 4 memory, 12 MiB of level three cache, and a 512 GB Kingston solid state drive. They record 2.92 FLOP per byte, 11.5 GB/s at one thread, 3.20 GB/s sequential solid state read, and 1.31 ms per durable write.

Those numbers do not apply here. This host reports 8 GiB of memory, 4 MiB of level three cache, and a different solid state drive. I show them only to explain why the table's hardware basis needs a new measurement.

## 5. Audit of the given table

Rows = check. Columns = stated value, computed value, and verdict.

| Check | Stated | Computed | Verdict |
|---|---|---|---|
| Pair count | 59 | 64 | Fail |
| Hour total | 32.1 h | 33.1 h | Fail |
| Row product, archive extraction | 0.3 h | 0.3 h | Pass |
| Row product, small relational | 0.5 h | 0.5 h | Pass |
| Row product, TPC-H scale factor 1 | 12.5 h | 12.5 h | Pass |
| Row product, IMDb | 4.0 h | 4.0 h | Pass |
| Row product, 50 fraud cases | 0.5 h | 0.5 h | Pass |
| Row product, ClickBench | 1.2 h | 1.2 h | Pass |
| Row product, BenchBase TPC-C | 2.8 h | 2.8 h | Pass |
| Row product, YCSB | 4.0 h | 4.0 h | Pass |
| Row product, Kdb time series | 0.7 h | 0.7 h | Pass |
| Row product, TSBS time series | 1.4 h | 1.4 h | Pass |
| Row product, graph and LDBC | 4.0 h | 4.0 h | Pass |
| Row product, IEEE fraud | 0.6 h | 0.6 h | Pass |
| Row product, key value and range | 0.6 h | 0.6 h | Pass |

TPC-H scale factor 1 and YCSB together take 16.5 h. That is 49.8 percent of the corrected 33.1 h.

## 6. Per-family verdict

Rows = workload family. Columns = pair count, hours, the binding resource, and the verdict.

| Workload family | Pairs (count) | Hours (h) | Binding resource | Verdict |
|---|---|---|---|---|
| Archive extraction | 1 | 0.3 | Solid state read | Generous, archive size not named |
| Small relational | 5 | 0.5 | Process setup | Efficient |
| TPC-H scale factor 1 | 5 | 12.5 | Load and setup, not compute | Generous but unverified |
| IMDb 3.6 gigabytes | 8 | 4.0 | Memory headroom | At risk on 8 GiB |
| 50 fraud cases | 5 | 0.5 | Process setup | Efficient |
| ClickBench 100000 rows | 4 | 1.2 | Process setup | Efficient |
| BenchBase TPC-C | 4 | 2.8 | Durable write and Java build | Generous |
| YCSB 100000 operations | 4 | 4.0 | Durable write | Generous |
| Kdb time series | 7 | 0.7 | License gate | Gate, not time |
| TSBS time series | 7 | 1.4 | Missing Tick type | Unsupported cause |
| Graph and LDBC | 5 | 4.0 | Data generation | Generous if pre-generated |
| IEEE fraud 100000 rows | 3 | 0.6 | Process setup | Efficient |
| Key value and range | 6 | 0.6 | Process setup | Efficient |

## 7. Estimate derivation from measured floors

Rule: `floor_seconds = dataset_bytes / measured_bytes_per_second`.

Rows = case. Columns = named input, measured rate, derived floor, and planned time.

| Case | Named input | Measured rate | Derived floor | Planned time |
|---|---|---|---|---|
| IMDb, solid state read | 3.6 GB | 1.21 GB/s | 2.98 s | 1800 s |
| IMDb, memory read | 3.6 GB | 14.1 GB/s | 0.26 s | 1800 s |
| YCSB, durable writes | 100000 operations | 0.6898 ms per operation | 68.98 s | 3600 s |
| One 4 KiB durable write | 4096 bytes | 0.6898 ms per operation | 0.6898 ms | not stated |

The table gives no byte size for TPC-H scale factor 1, ClickBench, IEEE fraud, or LDBC. I did not invent a row width. Make sure that the run team records the loaded byte count before it derives a floor for those cases.

The 1800 s IMDb budget is 604 times the solid state read floor. The 3600 s YCSB budget is 52 times the durable write floor. The gap is setup, toolchain work, query execution, and process management. It is not a hardware floor.

## 8. Constraints that bind

1. **Memory.** The host reports 8 GiB total and 363 MiB free at probe time. A 3.6 GB IMDb copy plus an opponent process plus the operating system leaves little headroom. Use one container at a time, as the plan states.
2. **Disk.** The host reports 80.4 GiB free. Stage one dataset family at a time. Do not stage every named dataset at once.
3. **Cache sizing.** The specification assumes 64 MB domains. This host has 4 MiB of level three cache. That assumption is 16 times too large here.
4. **Unsupported cases.** ScyllaDB cases report unsupported under the 2 GB limit. Several TSBS cases report unsupported until a Tick type exists. The kdb cases pass a license gate. The BenchBase and ClickBench plans name no ShelfDB runner. These are named causes, not time estimates.
5. **Instruction set.** Advanced Vector Extensions 512 is absent. Do not plan a kernel that requires it.

## 9. Probe commands

```
Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, ...
Get-CimInstance Win32_PhysicalMemory | Select-Object Capacity, Speed, ...
Get-PhysicalDisk | Select-Object FriendlyName, MediaType, BusType, ...
Get-CimInstance Win32_BIOS | Select-Object SMBIOSBIOSVersion, ReleaseDate
gcc -O3 -mavx2 -mfma -o flops_probe.exe flops_probe.c; .\flops_probe.exe
gcc -O3 -o nvme_probe.exe nvme_probe.c; .\nvme_probe.exe
gcc -O3 -o fsync_probe.exe fsync_probe.c; .\fsync_probe.exe
```

The probe sources are in `HARDWARE_PROBE_2026-11-29_19-11-55/`. The 512 MiB probe file was removed after the run.

## 10. Warnings, cautions, and notes

CAUTION: Do not treat 33.1 h as a measured duration. It is the corrected sum of estimates. The run team must replace each estimate with a measured load time and a measured query time.

CAUTION: Do not treat the recorded Intel results as results from this host. They describe a different machine.

NOTE: I did not run a database benchmark for this review. I ran hardware probes only. No database pair ran, so no fallback rule applies.

NOTE: I excluded the protected neural-network archive from this reading.
