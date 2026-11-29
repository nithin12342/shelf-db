# Combine the same-environment run. Timestamp: 2026-11-29_18-07-30 +05:30.
# Remote: origin https://github.com/nithin12342/shelf-db.git
$ErrorActionPreference = 'Stop'
$root = (Get-Location).Path
$run = Join-Path $root 'results\trilateral_same_env_2026-11-29_18-07-30'
$result = @()
foreach ($engine in @('SQLITE','POSTGRES','MONGODB')) {
  $rows = Import-Csv (Join-Path $run "$engine\timing.csv")
  foreach ($r in $rows) {
    $result += [pscustomobject]@{
      side = $engine
      query = $r.query
      mode = 'external'
      elapsed_us = [math]::Round(([double]$r.batch_ms / [double]$r.batch) * 1000, 1)
      wall_us = $null
      rows = $null
      checksum = $null
      source = 'external process, startup included'
    }
  }
}
$sh = Import-Csv (Join-Path $run 'SHELFB\timing.csv')
foreach ($r in $sh) {
  $result += [pscustomobject]@{
    side = $r.variant
    query = $r.query
    mode = $r.mode
    elapsed_us = [double]$r.elapsed_us
    wall_us = [double]$r.wall_us
    rows = [int]$r.rows
    checksum = [string]$r.checksum
    source = if ($r.variant -eq 'pure_rust') { 'rust-fallback' } else { 'zig-native,c11-native,cpp23' }
  }
}
$doc = [ordered]@{
  pair = 'Trilateral comparison in one environment with data loaded'
  timestamp = '2026-11-29_18-07-30 +05:30'
  remote = 'origin https://github.com/nithin12342/shelf-db.git'
  branch = 'combined-stack-feature-improvement'
  top_commit = '8fff9cafacc3d7f0fbbba6e6f9733dd17e58a26d'
  observed_windows = @(
    @{ stage='SQLite load and run'; start='2026-11-29 18:14:57 +05:30'; end='2026-11-29 18:16:09 +05:30' },
    @{ stage='PostgreSQL load and run'; start='2026-11-29 18:17:11 +05:30'; end='2026-11-29 18:18:10 +05:30' },
    @{ stage='MongoDB load and run'; start='2026-11-29 18:18:32 +05:30'; end='2026-11-29 18:20:51 +05:30' },
    @{ stage='ShelfDB two variants'; start='2026-11-29 18:27:39 +05:30'; end='2026-11-29 18:27:50 +05:30' }
  )
  environment = 'One Windows 11 host. PostgreSQL and MongoDB containers use cpus=1, memory=2g, pids-limit=128. SQLite and ShelfDB are native processes. One worker per query batch.'
  dataset = '100 customer, 400 orders, 800 lineitem rows. The same CSV files loaded into SQLite, PostgreSQL, and MongoDB. ShelfDB uses the matching data/shelf_synthetic database.'
  loaded_counts = 'SQLite 100/400/800; PostgreSQL 100/400/800; MongoDB 100/400/800; ShelfDB 100/400/800'
  caveat = 'ShelfDB CPU affinity was denied on this host. ShelfDB times are in-process. External times include process startup. The setups are not identical.'
  results = $result
}
$doc | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $run 'result_2026-11-29_18-07-30.json')
"records=$($result.Count)"
"path=$run\result_2026-11-29_18-07-30.json"