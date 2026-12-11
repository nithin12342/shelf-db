# TimescaleDB canonical six-query run.
# Timestamp: 2026-12-01_21-05-00 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 6ea90aff935e27a96cd2d465e8ffc7a64694c89c
#
# One container at a time, 1 CPU, 2 GB memory. Rows come from quotes.csv,
# which the Rust harness exported from the persisted ShelfDB table.
$ErrorActionPreference = 'Continue'
$base = 'C:\Users\thela\OneDrive\Desktop\folder\shelf-db'
$root = Join-Path $base 'sheaf-db'
$run = Join-Path $root 'results\trilateral_full_2026-12-01_20-14-46'
$out = Join-Path $run 'external\TIMESCALEDB'
$csvPath = Join-Path $run 'data\quotes.csv'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$psql = 'C:\Program Files\PostgreSQL\18\bin\psql.exe'
if (-not (Test-Path $psql)) { throw "psql not found at $psql" }

$queries = [ordered]@{
  'window'               = 'SELECT i / 60 AS bucket, AVG(price), SUM(size) FROM quotes GROUP BY 1 ORDER BY 1'
  'slice'                = 'SELECT AVG(price), SUM(size) FROM quotes WHERE i >= 900 AND i < 4500'
  'point'                = 'SELECT price, size FROM quotes WHERE i = 2535'
  'scan'                 = 'SELECT AVG(price) FROM quotes'
  'single-groupby-1-1-1' = 'SELECT i / 60 AS bucket, AVG(price) FROM quotes WHERE i >= 0 AND i < 3600 GROUP BY 1 ORDER BY 1'
  'lastpoint'            = 'SELECT i, price, size FROM quotes ORDER BY i DESC LIMIT 1'
}

"START=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')" | Tee-Object -FilePath (Join-Path $out 'run.log')
docker rm -f sheaf_tri5_ts 2>$null | Out-Null
docker run -d --name sheaf_tri5_ts --cpus=1 --memory=2g --pids-limit=128 -e POSTGRES_PASSWORD=benchmark -p 55436:5432 timescale/timescaledb:latest-pg16 2>$null | Select-Object -Last 1 | Tee-Object -FilePath (Join-Path $out 'run.log') -Append
Start-Sleep -Seconds 15
"LIMITS=$(docker inspect sheaf_tri5_ts --format '{{.HostConfig.NanoCpus}} {{.HostConfig.Memory}} {{.HostConfig.PidsLimit}}')" | Tee-Object -FilePath (Join-Path $out 'run.log') -Append

$env:PGPASSWORD = 'benchmark'
& $psql -h localhost -p 55436 -U postgres -d postgres -q -c "CREATE TABLE quotes (i BIGINT, price DOUBLE PRECISION, size BIGINT);" 2>&1 | Select-Object -Last 2
$load = [System.Diagnostics.Stopwatch]::StartNew()
& $psql -h localhost -p 55436 -U postgres -d postgres -q -c "\copy quotes FROM '$($csvPath.Replace('\','/'))' WITH (FORMAT csv)" 2>&1 | Select-Object -Last 2
& $psql -h localhost -p 55436 -U postgres -d postgres -q -c "VACUUM ANALYZE quotes;" 2>&1 | Select-Object -Last 2
$load.Stop()
"LOAD_US=$($load.Elapsed.TotalMilliseconds * 1000)" | Tee-Object -FilePath (Join-Path $out 'run.log') -Append

$identity = (& $psql -h localhost -p 55436 -U postgres -d postgres -t -A -c "SELECT COUNT(*), SUM(price), SUM(size) FROM quotes;") -join ' '
"IDENTITY=$identity" | Tee-Object -FilePath (Join-Path $out 'run.log') -Append

$records = @()
foreach ($name in $queries.Keys) {
  $sql = $queries[$name]
  $samples = @()
  for ($pass = 0; $pass -le 5; $pass++) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $text = (& $psql -h localhost -p 55436 -U postgres -d postgres -t -A -c "EXPLAIN (ANALYZE, TIMING OFF, COSTS OFF) $sql;") -join "`n"
    $sw.Stop()
    $match = [regex]::Match($text, 'Execution Time: ([0-9.]+) ms')
    if (-not $match.Success) { throw "no execution time for $name : $text" }
    $ms = [double]$match.Groups[1].Value
    if ($pass -gt 0) { $samples += $ms }
    $clientMs = [math]::Round($sw.Elapsed.TotalMilliseconds, 1)
    "$name pass=$pass server_ms=$ms client_ms=$clientMs" | Tee-Object -FilePath (Join-Path $out 'run.log') -Append
  }
  $rows = (& $psql -h localhost -p 55436 -U postgres -d postgres -t -A -c "WITH q AS ($sql) SELECT COUNT(*) FROM q;") -join ''
  # Dump the full result so the verifier checks the values, not just the count.
  $target = Join-Path $out "timescaledb_$name.csv"
  $copy = "\copy ($sql) TO '$($target.Replace('\','/'))' WITH (FORMAT csv, HEADER true)"
  & $psql -h localhost -p 55436 -U postgres -d postgres -q -c $copy 2>&1 | Select-Object -Last 2
  $sorted = $samples | Sort-Object
  $records += [pscustomobject]@{
    query = $name
    sql = $sql
    server_ms = $sorted
    median_ms = $sorted[[int][math]::Floor($sorted.Count / 2)]
    min_ms = $sorted[0]
    output_rows = [int]$rows
  }
}
$records | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $out 'queries.json')
$records | Select-Object query, median_ms, min_ms, output_rows | Format-Table -AutoSize | Out-String | Tee-Object -FilePath (Join-Path $out 'run.log') -Append

"STOP=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')" | Tee-Object -FilePath (Join-Path $out 'run.log') -Append
docker stop sheaf_tri5_ts 2>$null | Out-Null
docker rm sheaf_tri5_ts 2>$null | Out-Null
