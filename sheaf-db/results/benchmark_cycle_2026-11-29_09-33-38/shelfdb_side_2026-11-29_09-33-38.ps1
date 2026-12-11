# MongoDB ShelfDB side
# Timestamp: 2026-11-29_09-33-38 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 72377a2bb234dfa52ac117adf6466b39f7de5d31
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\..\.."
$db = Join-Path (Get-Location) 'data\shelf_synthetic'
$out = Join-Path (Get-Location) 'results\benchmark_cycle_2026-11-29_09-33-38\02_SHELFB_MONGODB'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$queries = @{
  Q01 = 'SELECT c_name FROM customer WHERE c_id = 42'
  Q05 = 'SELECT COUNT(*) FROM lineitem WHERE l_quantity < 5'
  Q14 = 'SELECT o_id, o_total FROM orders ORDER BY o_total DESC LIMIT 20'
  Q10 = 'SELECT o.o_id, c.c_name FROM orders o INNER JOIN customer c ON o.o_customer = c.c_id WHERE o.o_total > 250000'
}
$init = & cargo run --release -q -p sheaf-app --bin sheaf-app -- --db $db init 2>$null
$init | Set-Content -Path (Join-Path $out 'backends.json') -Encoding utf8
foreach ($key in $queries.Keys | Sort-Object) {
  $json = & cargo run --release -q -p sheaf-app --bin sheaf-app -- --db $db sql $queries[$key] 2>$null
  $json | Set-Content -Path (Join-Path $out "${key}.json") -Encoding utf8
}
