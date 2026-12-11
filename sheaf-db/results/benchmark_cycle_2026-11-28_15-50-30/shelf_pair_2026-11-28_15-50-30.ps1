# shelf_pair_2026-11-28_15-50-30.ps1
# Timestamp: 2026-11-28_15-50-30 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: cb94292bf91cfbd51feb6442937fb17a99b696e1
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\..\.."
$db = Join-Path (Get-Location) 'data\shelf_synthetic'
$out = Join-Path (Get-Location) 'results\benchmark_cycle_2026-11-28_15-50-30\02_SHELFB_SQLITE'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$queries = @{
  Q01 = 'SELECT c_name FROM customer WHERE c_id = 42'
  Q05 = 'SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5'
  Q06 = 'SELECT SUM(l_price) FROM lineitem'
  Q09 = 'SELECT l_return, SUM(l_price) FROM lineitem GROUP BY l_return'
  Q14 = 'SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20'
  Q10 = 'SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000'
}
$init = & cargo run --release -q -p sheaf-app --bin sheaf-app -- --db $db init 2>$null
$init | Set-Content -Path (Join-Path $out 'backends.json') -Encoding utf8
foreach ($key in $queries.Keys | Sort-Object) {
  for ($i = 1; $i -le 10; $i++) {
    $json = & cargo run --release -q -p sheaf-app --bin sheaf-app -- --db $db sql $queries[$key] 2>$null
    $json | Set-Content -Path (Join-Path $out "${key}_run${i}.json") -Encoding utf8
    $parsed = ($json -join "`n") | ConvertFrom-Json
    $us = $parsed.results[0].stats.elapsed_us
    Add-Content -Path (Join-Path $out 'timing_us.csv') -Value "$key,$i,$us" -Encoding utf8
  }
}
