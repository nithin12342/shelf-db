# MongoDB canonical six-query run.
# Timestamp: 2026-12-01_21-58-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
#
# One container at a time, 1 CPU, 2 GB memory. Rows come from quotes.csv, which
# holds no header, so mongoimport names and types the three columns.
$ErrorActionPreference = 'Continue'
$root = 'C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db'
$run = Join-Path $root 'results\trilateral_full_2026-12-01_20-14-46'
$out = Join-Path $run 'external\MONGODB'
$csvPath = Join-Path $run 'data\quotes.csv'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$log = Join-Path $out 'run.log'
if (Test-Path $log) { Remove-Item $log }

function Write-Log([string]$text) {
  $text | Tee-Object -FilePath $log -Append
}

Write-Log "START=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker rm -f sheaf_tri5_mongo 2>$null | Out-Null
docker run -d --name sheaf_tri5_mongo --cpus=1 --memory=2g --pids-limit=128 -p 27017:27017 mongo:7 --quiet 2>&1 | Select-Object -Last 1 | ForEach-Object { Write-Log $_ }

# Wait until mongosh answers.
$ready = $false
for ($try = 0; $try -lt 60; $try++) {
  Start-Sleep -Seconds 2
  $probe = docker exec sheaf_tri5_mongo mongosh --quiet --eval "db.runCommand({ping:1}).ok" 2>$null
  if (($probe | Out-String).Trim() -eq '1') { $ready = $true; break }
}
if (-not $ready) { Write-Log 'FATAL: MongoDB did not answer'; exit 1 }
Write-Log "READY_AT=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
Write-Log "LIMITS=$(docker inspect sheaf_tri5_mongo --format '{{.HostConfig.NanoCpus}} {{.HostConfig.Memory}} {{.HostConfig.PidsLimit}}')"

docker cp $csvPath sheaf_tri5_mongo:/tmp/quotes.csv | Out-Null
$load = [System.Diagnostics.Stopwatch]::StartNew()
$import = docker exec sheaf_tri5_mongo mongoimport --db bench --collection quotes --type csv --columnsHaveTypes --fields "i.int64(),price.double(),size.int64()" --file /tmp/quotes.csv --numInsertionWorkers 1 2>&1
$load.Stop()
Write-Log "IMPORT=$(($import | Out-String).Trim() -replace "`n", ' ')"
Write-Log "LOAD_US=$([math]::Round($load.Elapsed.TotalMilliseconds * 1000, 1))"

docker cp (Join-Path $run 'external\mongo_bench.js') sheaf_tri5_mongo:/tmp/bench.js | Out-Null
$bench = docker exec sheaf_tri5_mongo mongosh "mongodb://localhost:27017/bench" --quiet --file /tmp/bench.js 2>&1
$lines = $bench -split "`n" | ForEach-Object { $_.TrimEnd() }
$lines | Set-Content (Join-Path $out 'mongosh.out')

$identityLine = $lines | Where-Object { $_ -like '@@IDENTITY@@*' }
Write-Log "IDENTITY=$($identityLine -replace '@@IDENTITY@@', '')"

$records = @()
$current = $null
$buffer = @()
foreach ($line in $lines) {
  if ($line -like '@@BEGIN@@*') {
    $current = $line -replace '@@BEGIN@@', ''
    $buffer = @()
  } elseif ($line -like '@@END@@*') {
    $name = $line -replace '@@END@@', ''
    if ($name -ne $current) { Write-Log "FATAL: block marker mismatch $name"; exit 1 }
    $target = Join-Path $out "mongodb_$name.csv"
    $buffer | Set-Content $target
    $current = $null
  } elseif ($line -like '@@META@@*') {
    $meta = ($line -replace '@@META@@', '') | ConvertFrom-Json
    $sorted = $meta.times | Sort-Object
    $records += [pscustomobject]@{
      query = $meta.name
      execution_ms = $sorted
      median_ms = $sorted[[int][math]::Floor($sorted.Count / 2)]
      min_ms = $sorted[0]
      output_rows = [int]$meta.rows
      expected_rows = [int]$meta.expected
      docs_examined = [int]$meta.docs
      keys_examined = [int]$meta.keys
    }
    Write-Log "$($meta.name): rows=$($meta.rows) times=$($meta.times -join ',')"
  } elseif ($current -ne $null) {
    $buffer += $line
  }
}

if (-not ($lines | Where-Object { $_ -eq '@@DONE@@' })) { Write-Log 'FATAL: the benchmark script did not finish'; exit 1 }

$bad = $records | Where-Object { $_.output_rows -ne $_.expected_rows }
if ($bad) { Write-Log "FATAL: wrong row count for $($bad.query -join ',')"; exit 1 }

$records | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $out 'queries.json')
$records | Select-Object query, median_ms, min_ms, output_rows, docs_examined | Format-Table -AutoSize | Out-String | ForEach-Object { Write-Log $_ }

Write-Log "STOP=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker stop sheaf_tri5_mongo 2>$null | Out-Null
docker rm sheaf_tri5_mongo 2>$null | Out-Null
