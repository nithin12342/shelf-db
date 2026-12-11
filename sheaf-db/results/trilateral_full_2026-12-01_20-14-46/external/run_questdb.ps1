# QuestDB canonical six-query run.
# Timestamp: 2026-12-01_21-55-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
#
# One container at a time, 1 CPU, 2 GB memory. Rows come from quotes.csv, which
# holds no header, so the table is created with named typed columns first.
# QuestDB reports its own execution time in the /exec response.
$ErrorActionPreference = 'Continue'
$root = 'C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db'
$run = Join-Path $root 'results\trilateral_full_2026-12-01_20-14-46'
$out = Join-Path $run 'external\QUESTDB'
$csvPath = Join-Path $run 'data\quotes.csv'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$log = Join-Path $out 'run.log'
if (Test-Path $log) { Remove-Item $log }
$base = 'http://localhost:9001'

$queries = [ordered]@{
  'window'               = 'SELECT i/60 AS bucket, avg(price), sum(size) FROM quotes GROUP BY bucket ORDER BY bucket'
  'slice'                = 'SELECT avg(price), sum(size) FROM quotes WHERE i >= 900 AND i < 4500'
  'point'                = 'SELECT price, size FROM quotes WHERE i = 2535'
  'scan'                 = 'SELECT avg(price) FROM quotes'
  'single-groupby-1-1-1' = 'SELECT i/60 AS bucket, avg(price) FROM quotes WHERE i >= 0 AND i < 3600 GROUP BY bucket ORDER BY bucket'
  'lastpoint'            = 'SELECT i, price, size FROM quotes ORDER BY i DESC LIMIT 1'
}

function Write-Log([string]$text) {
  $text | Tee-Object -FilePath $log -Append
}

function Invoke-Quest([string]$sql) {
  $encoded = [uri]::EscapeDataString($sql)
  return Invoke-RestMethod -Uri "$base/exec?query=$encoded&timings=true" -TimeoutSec 600
}

Write-Log "START=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker rm -f sheaf_tri5_qd 2>$null | Out-Null
docker run -d --name sheaf_tri5_qd --cpus=1 --memory=2g --pids-limit=128 -p 9001:9000 questdb/questdb:latest 2>&1 | Select-Object -Last 1 | ForEach-Object { Write-Log $_ }

# Wait for the HTTP endpoint instead of a fixed sleep.
$ready = $false
for ($try = 0; $try -lt 60; $try++) {
  Start-Sleep -Seconds 2
  $code = curl.exe -s -o NUL -w "%{http_code}" "$base/exec?query=select%201" 2>$null
  if ($code -eq '200') { $ready = $true; break }
}
if (-not $ready) { Write-Log 'FATAL: QuestDB did not answer'; exit 1 }
Write-Log "READY_AT=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
Write-Log "LIMITS=$(docker inspect sheaf_tri5_qd --format '{{.HostConfig.NanoCpus}} {{.HostConfig.Memory}} {{.HostConfig.PidsLimit}}')"

Invoke-Quest 'CREATE TABLE quotes (i LONG, price DOUBLE, size LONG)' | Out-Null
$load = [System.Diagnostics.Stopwatch]::StartNew()
$import = & curl.exe -s -S -F "data=@$csvPath" "$base/imp?name=quotes" 2>&1
$load.Stop()
Write-Log "IMPORT_ROWS=$((($import | Out-String) -split "`n" | Select-String 'Rows imported') -join '')"
Write-Log "LOAD_US=$([math]::Round($load.Elapsed.TotalMilliseconds * 1000, 1))"

$identity = Invoke-Quest 'SELECT count() AS n, sum(price) AS p, sum(size) AS s FROM quotes'
Write-Log "IDENTITY=$($identity.dataset[0] -join '|')"
if ($identity.dataset[0][0] -ne 100000) { Write-Log 'FATAL: row count mismatch'; docker rm -f sheaf_tri5_qd | Out-Null; exit 1 }

$records = @()
foreach ($name in $queries.Keys) {
  $sql = $queries[$name]
  $samples = @()
  $last = $null
  for ($pass = 0; $pass -le 5; $pass++) {
    $response = Invoke-Quest $sql
    if ($response.error) { Write-Log "FATAL $name : $($response.error)"; docker rm -f sheaf_tri5_qd | Out-Null; exit 1 }
    $last = $response
    # QuestDB reports nanoseconds under timings.execute.
    $ms = [double]$response.timings.execute / 1000000.0
    if ($pass -gt 0) { $samples += $ms }
    Write-Log "$name pass=$pass execute_ms=$([math]::Round($ms, 3)) compiler_ms=$([math]::Round([double]$response.timings.compiler / 1000000.0, 3)) count=$($response.count)"
  }
  $sorted = $samples | Sort-Object
  $median = $sorted[[int][math]::Floor($sorted.Count / 2)]
  # Dump the full result so the values are checked by the verifier.
  $encoded = [uri]::EscapeDataString($sql)
  $target = Join-Path $out "questdb_$name.csv"
  & curl.exe -s -S -o $target "$base/exp?query=$encoded" | Out-Null
  $records += [pscustomobject]@{
    query = $name
    sql = $sql
    execute_ms = $sorted
    median_ms = $median
    min_ms = $sorted[0]
    output_rows = [int]$last.count
    columns = ($last.columns.name -join '|')
  }
}
$records | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $out 'queries.json')
$records | Select-Object query, median_ms, min_ms, output_rows, columns | Format-Table -AutoSize | Out-String | ForEach-Object { Write-Log $_ }

Write-Log "STOP=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker stop sheaf_tri5_qd 2>$null | Out-Null
docker rm sheaf_tri5_qd 2>$null | Out-Null
