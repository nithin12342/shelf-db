# TimescaleDB trilateral run. Timestamp: 2026-12-01_19-14-33 +05:30.
$ErrorActionPreference='Stop'
$base='C:\Users\thela\OneDrive\Desktop\folder\shelf-db'
$root=Join-Path $base 'sheaf-db'
$run=Join-Path $root 'results\trilateral_four_db_2026-12-01_19-07-46\TIMESCALEDB'
$src=Join-Path $root 'results\exhaustive_1h_2026-11-29_18-47-27'
$gen=Join-Path $base 'tools_work\tsbs\generated'
New-Item -ItemType Directory -Force -Path $run | Out-Null
"START=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker rm -f sheaf_tri4_ts 2>$null | Out-Null
docker run -d --name sheaf_tri4_ts --cpus=1 --memory=2g --pids-limit=128 -e POSTGRES_PASSWORD=benchmark -p 55435:5432 timescale/timescaledb:latest-pg16 2>$null | Select-Object -Last 1
Start-Sleep -Seconds 12
"LIMITS=$(docker inspect sheaf_tri4_ts --format '{{.HostConfig.NanoCpus}} {{.HostConfig.Memory}} {{.HostConfig.PidsLimit}}')"
$env:PGPASSWORD='benchmark'
$psql='C:\Program Files\PostgreSQL\18\bin\psql.exe'
docker exec sheaf_tri4_ts sh -c "sed -i 's/scram-sha-256/trust/' /var/lib/postgresql/data/pg_hba.conf"
docker exec sheaf_tri4_ts psql -U postgres -c "SELECT pg_reload_conf();" 2>$null | Select-Object -Last 1
$schema=@'
CREATE TABLE tags(id SERIAL PRIMARY KEY, hostname TEXT, region TEXT, datacenter TEXT, rack INT, os TEXT, arch TEXT, team TEXT, service INT, service_version INT, service_environment TEXT);
CREATE TABLE cpu(time TIMESTAMPTZ, tags_id INTEGER, usage_user DOUBLE PRECISION, usage_system DOUBLE PRECISION, usage_idle DOUBLE PRECISION, usage_nice DOUBLE PRECISION, usage_iowait DOUBLE PRECISION, usage_irq DOUBLE PRECISION, usage_softirq DOUBLE PRECISION, usage_steal DOUBLE PRECISION, usage_guest DOUBLE PRECISION, usage_guest_nice DOUBLE PRECISION, additional_tags JSONB DEFAULT NULL);
CREATE TABLE cpu_raw(time BIGINT, tags_id INT, usage_user DOUBLE PRECISION, usage_system DOUBLE PRECISION, usage_idle DOUBLE PRECISION, usage_nice DOUBLE PRECISION, usage_iowait DOUBLE PRECISION, usage_irq DOUBLE PRECISION, usage_softirq DOUBLE PRECISION, usage_steal DOUBLE PRECISION, usage_guest DOUBLE PRECISION, usage_guest_nice DOUBLE PRECISION, additional_tags TEXT);
'@ -join "`n"
& $psql -h localhost -p 55435 -U postgres -d postgres -c $schema 2>$null | Select-Object -Last 1
$t=(Join-Path $src 'ts_tags_id.csv').Replace('\','/')
$c=(Join-Path $src 'ts_cpu_id.csv').Replace('\','/')
& $psql -h localhost -p 55435 -U postgres -d postgres -c "\copy tags(id,hostname,region,datacenter,rack,os,arch,team,service,service_version,service_environment) FROM '$t' WITH CSV" 2>$null | Select-Object -Last 1
& $psql -h localhost -p 55435 -U postgres -d postgres -c "\copy cpu_raw FROM '$c' WITH CSV" 2>$null | Select-Object -Last 1
& $psql -h localhost -p 55435 -U postgres -d postgres -c "INSERT INTO cpu SELECT to_timestamp(time/1000000000.0), tags_id, usage_user,usage_system,usage_idle,usage_nice,usage_iowait,usage_irq,usage_softirq,usage_steal,usage_guest,usage_guest_nice,NULL FROM cpu_raw;" 2>$null | Select-Object -Last 1
& $psql -h localhost -p 55435 -U postgres -d postgres -t -c "SELECT (SELECT COUNT(*) FROM tags),(SELECT COUNT(*) FROM cpu);" 2>$null | Select-Object -Last 1
$bin=Join-Path $base 'tools_work\tsbs\tsbs-master\bin\tsbs_run_queries_timescaledb.exe'
$csv=Join-Path $run 'timing.csv'
"query,batch_ms,batch" | Set-Content $csv
foreach ($pair in @(@('single-groupby-1-1-1','queries_timescaledb_single-groupby-1-1-1.txt'),@('lastpoint','queries_timescaledb_lastpoint.txt'))) {
  $id=$pair[0]; $f=Join-Path $gen $pair[1]
  for ($pass=0;$pass -le 3;$pass++) {
    $tag=if($pass -eq 0){'warmup'}else{"pass$pass"}
    $sw=[System.Diagnostics.Stopwatch]::StartNew()
    & $bin --file $f --postgres='sslmode=disable' --hosts=localhost --port=55435 --user=postgres --db-name=postgres --workers=1 --max-queries=50 --print-interval=0 --results-file="$run\${id}_${tag}.json" 2>&1 | Out-Null
    $sw.Stop()
    if($pass -gt 0){"$id,$([math]::Round($sw.Elapsed.TotalMilliseconds,0)),50" | Add-Content $csv}
  }
}
Get-Content $csv
"STOP=$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
docker stop sheaf_tri4_ts 2>$null | Out-Null
docker rm sheaf_tri4_ts 2>$null | Out-Null



