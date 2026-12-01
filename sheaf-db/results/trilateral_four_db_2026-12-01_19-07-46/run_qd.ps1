# QuestDB trilateral run. Timestamp: 2026-12-01_19-21-22 +05:30.
$ErrorActionPreference='Continue'
$base='C:\Users\thela\OneDrive\Desktop\folder\shelf-db'
$root=Join-Path $base 'sheaf-db'
$run=Join-Path $root 'results\trilateral_four_db_2026-12-01_19-07-46\QUESTDB'
$gen=Join-Path $base 'tools_work\tsbs\generated'
New-Item -ItemType Directory -Force -Path $run | Out-Null
"START=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker rm -f sheaf_tri4_qd 2>$null | Out-Null
docker run -d --name sheaf_tri4_qd --cpus=1 --memory=2g --pids-limit=128 -p 9009:9009 -p 9000:9000 questdb/questdb:latest 2>&1 | Select-Object -Last 1
Start-Sleep -Seconds 12
"LIMITS=$(docker inspect sheaf_tri4_qd --format '{{.HostConfig.NanoCpus}} {{.HostConfig.Memory}} {{.HostConfig.PidsLimit}}')"
$loader=Join-Path $base 'tools_work\tsbs\tsbs-master\bin\tsbs_load_questdb.exe'
$data=Join-Path $gen 'data_influx.txt'
& $loader --file $data --workers=1 2>$null | Select-Object -Last 4
$bin=Join-Path $base 'tools_work\tsbs\tsbs-master\bin\tsbs_run_queries_questdb.exe'
$csv=Join-Path $run 'timing.csv'
"query,batch_ms,batch" | Set-Content $csv
foreach ($pair in @(@('single-groupby-1-1-1','queries_questdb_single-groupby-1-1-1.txt'),@('lastpoint','queries_questdb_lastpoint.txt'))) {
  $id=$pair[0]; $f=Join-Path $gen $pair[1]
  for ($pass=0;$pass -le 3;$pass++) {
    $tag=if($pass -eq 0){'warmup'}else{"pass$pass"}
    $sw=[System.Diagnostics.Stopwatch]::StartNew()
    & $bin --file $f --workers=1 --max-queries=50 --print-interval=0 --results-file="$run\${id}_${tag}.json" 2>$null | Out-Null
    $sw.Stop()
    if($pass -gt 0){"$id,$([math]::Round($sw.Elapsed.TotalMilliseconds,0)),50" | Add-Content $csv}
  }
}
Get-Content $csv
"STOP=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker stop sheaf_tri4_qd 2>$null | Out-Null
docker rm sheaf_tri4_qd 2>$null | Out-Null
