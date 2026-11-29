# ShelfDB side of the same-environment trilateral run.
# Timestamp: 2026-11-29_18-07-30 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
$ErrorActionPreference = 'Stop'
$root = (Get-Location).Path
$run = Join-Path $root 'results\trilateral_same_env_2026-11-29_18-07-30'
$outDir = Join-Path $run 'SHELFB'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$db = Join-Path $root 'data\shelf_synthetic'
$binaries = @{
  pure_rust = Join-Path $run '..\trilateral_2026-11-29_17-12-16\bin\shelfb_pure_rust.exe'
  multistack = Join-Path $run '..\trilateral_2026-11-29_17-12-16\bin\shelfb_multistack.exe'
}
$queries = @{
  Q01 = 'SELECT c_name FROM customer WHERE c_id = 42'
  Q03 = 'SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5'
  Q09 = 'SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20'
  Q10 = 'SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000'
}
$csv = Join-Path $outDir 'timing.csv'
"variant,query,mode,elapsed_us,wall_us,rows,checksum,backends" | Set-Content $csv
foreach ($v in $binaries.Keys | Sort-Object) {
  $exe = (Resolve-Path $binaries[$v]).Path
  foreach ($k in $queries.Keys | Sort-Object) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $sqlText = & $exe --db $db sql $queries[$k] 2>$null
    $sw.Stop()
    $sqlWall = [math]::Round($sw.Elapsed.TotalMilliseconds * 1000, 0)
    $doc = $sqlText | ConvertFrom-Json
    if (-not $doc.ok) { "$v,$k,sql_error,0,0,0,$($doc.error),$($doc.backends -join ';')" | Add-Content $csv; continue }
    $res = $doc.results[0]
    $tql = $res.tql
    $tqlPath = Join-Path $outDir "${v}_${k}_rendered.tql"
    $tql | Set-Content $tqlPath
    $sw2 = [System.Diagnostics.Stopwatch]::StartNew()
    $tqlText = & $exe --db $db tql-file $tqlPath 2>$null
    $sw2.Stop()
    $dqlWall = [math]::Round($sw2.Elapsed.TotalMilliseconds * 1000, 0)
    $doc2 = $tqlText | ConvertFrom-Json
    $res2 = $doc2.results[0]
    $sh1 = ($res.rows | ConvertTo-Json -Compress -Depth 6).GetHashCode()
    $sh2 = ($res2.rows | ConvertTo-Json -Compress -Depth 6).GetHashCode()
    "$v,$k,sql,$($res.stats.elapsed_us),$sqlWall,$($res.rows.Count),$sh1,$($doc.backends -join ';')" | Add-Content $csv
    "$v,$k,dql,$($res2.stats.elapsed_us),$dqlWall,$($res2.rows.Count),$sh2,$($doc2.backends -join ';')" | Add-Content $csv
  }
}
"done=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
Get-Content $csv
