# TimescaleDB query batch. Timestamp: 2026-11-29_18-47-27 +05:30.
$ErrorActionPreference='Stop'
$root='C:\Users\thela\OneDrive\Desktop\folder\shelf-db'
$out=Join-Path $root 'sheaf-db\results\exhaustive_1h_2026-11-29_18-47-27\TIMESCALE'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$gen=Join-Path $root 'tools_work\tsbs\generated'
$bin=Join-Path $root 'tools_work\tsbs\tsbs-master\bin\tsbs_run_queries_timescaledb.exe'
$q1=Join-Path $gen 'queries_timescaledb_single-groupby-1-1-1.txt'
$q2=Join-Path $gen 'queries_timescaledb_lastpoint.txt'
$csv=Join-Path $out 'timing.csv'
"query,batch_ms,batch" | Set-Content $csv
foreach ($pair in @(@('single-groupby-1-1-1',$q1),@('lastpoint',$q2))) {
  $id=$pair[0]; $file=$pair[1]
  for ($pass=0; $pass -le 3; $pass++) {
    $tag = if ($pass -eq 0) { 'warmup' } else { "pass$pass" }
    $sw=[System.Diagnostics.Stopwatch]::StartNew()
    & $bin --file $file --postgres='sslmode=disable' --hosts=localhost --port=55434 --user=postgres --db-name=postgres --workers=1 --max-queries=50 --print-interval=0 --results-file="$out\${id}_${tag}.json" 2>&1 | Out-Null
    $sw.Stop()
    if ($pass -gt 0) { "$id,$([math]::Round($sw.Elapsed.TotalMilliseconds,0)),50" | Add-Content $csv }
  }
}
"done=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
Get-Content $csv



