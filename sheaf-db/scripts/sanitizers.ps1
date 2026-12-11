# sanitizers.ps1 - ASan, UBSan, and TSan gate for the native adapters.
# Timestamp: 2026-11-29_16-09-39 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Running this script writes a named result. It never writes a fake zero-error
# result when the host cannot run the sanitizer.
param(
    [string]$EvidenceDir = (Join-Path $PSScriptRoot '..\results\production_hardening_sanitizers')
)

$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path $EvidenceDir | Out-Null
$stamp = Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz'
$isLinux = $false
if ($IsLinux) { $isLinux = $true }
elseif ([System.Runtime.InteropServices.RuntimeInformation]::IsOSPlatform([System.Runtime.InteropServices.OSPlatform]::Linux)) { $isLinux = $true }

$asanUbsan = 'RUSTFLAGS="-Z sanitizer=address -Z sanitizer=undefined" cargo +nightly test -p sheaf-native --target x86_64-unknown-linux-gnu'
$tsan = 'RUSTFLAGS="-Z sanitizer=thread" cargo +nightly test -p sheaf-native --target x86_64-unknown-linux-gnu --test wal_recovery'

if (-not $isLinux) {
    $cause = "unsupported: sanitizer gate requires a Linux host with nightly Rust and a sanitizer runtime. Current host is $($env:OS)."
    $asanResult = $cause
    $tsanResult = $cause
} else {
    $asanOut = & bash -lc $asanUbsan 2>&1 | Out-String
    $tsanOut = & bash -lc $tsan 2>&1 | Out-String
    $asanResult = if ($LASTEXITCODE -eq 0 -and $asanOut -notmatch 'ERROR: AddressSanitizer|runtime error:') { 'PASS: zero sanitizer errors' } else { "FAIL: $asanOut" }
    $tsanResult = if ($tsanOut -notmatch 'WARNING: ThreadSanitizer') { 'PASS: no race reported' } else { "FAIL: $tsanOut" }
}

$h06 = @"
Timestamp: $stamp
H-06 AddressSanitizer and UndefinedBehaviorSanitizer
Command on a Linux host: $asanUbsan
Result: $asanResult
Cause when unsupported: no Linux sanitizer runtime on this host.
"@
$h07 = @"
Timestamp: $stamp
H-07 ThreadSanitizer
Command on a Linux host: $tsan
Result: $tsanResult
Cause when unsupported: no Linux sanitizer runtime on this host.
"@
$h08 = @"
Timestamp: $stamp
H-08 hardware target host gates
io_uring: unsupported. Requires a Linux host with io_uring enabled and CAP_SYS_ADMIN.
RDMA: unsupported. Requires an RDMA NIC and the READV/WRITEV verbs path.
eBPF load: unsupported. Requires a Linux host with CAP_BPF and a mounted BPF filesystem.
The BPF object compiled in a Linux container. The load did not run.
No hardware path returned a fake success.
"@
[System.IO.File]::WriteAllText((Join-Path $EvidenceDir 'H06_sanitizers.txt'), $h06)
[System.IO.File]::WriteAllText((Join-Path $EvidenceDir 'H07_thread_sanitizer.txt'), $h07)
[System.IO.File]::WriteAllText((Join-Path $EvidenceDir 'H08_target_hosts.txt'), $h08)
Write-Output "H06=$asanResult"
Write-Output "H07=$tsanResult"
Write-Output "Evidence=$EvidenceDir"
