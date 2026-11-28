# ScyllaDB pair runner
# Timestamp: 2026-11-28_20-38-07 +05:30
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Base commit: 9d0f6f748a5ea02900c4a07dc894f0a80e41085b
$ErrorActionPreference = 'Stop'
$root = "C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db"
$out = Join-Path $root 'results\benchmark_cycle_2026-11-28_20-38-07\01_SCYLLA_TPCH'
New-Item -ItemType Directory -Force -Path $out | Out-Null
function CsvFromSql([string]$file, [string]$dest) {
  $lines = Get-Content $file | Where-Object { $_ -match '^INSERT INTO' }
  $rows = foreach ($line in $lines) {
    if ($line -match 'VALUES \((.*)\);') {
      $body = $Matches[1]
      $fields = [regex]::Matches($body, "'[^']*'|[^,]+") | ForEach-Object { $_.Value.Trim().Trim("'") }
      $fields -join ','
    }
  }
  $rows | Set-Content -Path $dest -Encoding utf8
}
CsvFromSql (Join-Path $root 'data\synthetic_sf001\load_customer.sql') (Join-Path $out 'customer.csv')
CsvFromSql (Join-Path $root 'data\synthetic_sf001\load_orders.sql') (Join-Path $out 'orders.csv')
CsvFromSql (Join-Path $root 'data\synthetic_sf001\load_lineitem.sql') (Join-Path $out 'lineitem.csv')
