# Summarize the first benchmark pair with batched SQLite timing
# Timestamp: 2026-11-28_15-50-30 +05:30
$ErrorActionPreference = 'Stop'
$root = "C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db\results\benchmark_cycle_2026-11-28_15-50-30"
$sqPath = Join-Path $root '01_SQLITE_TPCH\timing_batch.csv'
$shPath = Join-Path $root '02_SHELFB_SQLITE\timing_us.csv'
function Median([double[]]$values) {
  $sorted = $values | Sort-Object
  $mid = [int][math]::Floor($sorted.Count / 2)
  if ($sorted.Count % 2 -eq 1) { return [double]$sorted[$mid] }
  return [double][math]::Round(($sorted[$mid - 1] + $sorted[$mid]) / 2.0, 3)
}
function Checksum([string]$text) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  $bytes = [System.Text.Encoding]::UTF8.GetBytes($text)
  return ([System.BitConverter]::ToString($sha.ComputeHash($bytes)) -replace '-', '')
}
$sqRows = Import-Csv -Path $sqPath -Header Id,Run,Ms,Batch
$shRows = Import-Csv -Path $shPath -Header Id,Run,Us
$summary = @()
foreach ($id in @('Q01','Q05','Q06','Q09','Q10','Q14')) {
  $sqMs = Median @($sqRows | Where-Object Id -eq $id | ForEach-Object { [double]$_.Ms })
  $sqUsPerQuery = [math]::Round($sqMs * 1000.0 / 200.0, 1)
  $shUs = Median @($shRows | Where-Object Id -eq $id | ForEach-Object { [double]$_.Us })
  $speed = [math]::Round($sqUsPerQuery / $shUs, 2)
  $last = Join-Path $root "01_SQLITE_TPCH\${id}_last.txt"
  $sqliteChecksum = if (Test-Path $last) { Checksum ((Get-Content $last -Raw).Trim()) } else { 'missing' }
  $shelfJson = Get-Content (Join-Path $root "02_SHELFB_SQLITE\${id}_run1.json") -Raw | ConvertFrom-Json
  $rows = $shelfJson.results[0].rows
  $canon = ($rows | ForEach-Object {
    $line = ''
    foreach ($cell in @($_)) {
      if ($cell -is [System.Management.Automation.PSCustomObject]) {
        $prop = $cell.PSObject.Properties | Select-Object -First 1
        $line += [string]$prop.Value
      } else {
        $line += [string]$cell
      }
      $line += '|'
    }
    $line.TrimEnd('|')
  }) -join "`n"
  $shelfChecksum = Checksum $canon
  $summary += [pscustomobject]@{
    Id = $id
    SQLiteUsPerQuery = $sqUsPerQuery
    ShelfUs = $shUs
    Speedup = $speed
    SQLiteChecksum = $sqliteChecksum
    ShelfChecksum = $shelfChecksum
    Parity = ($sqliteChecksum -eq $shelfChecksum)
  }
}
$summary | Export-Csv -Path (Join-Path $root 'summary.csv') -NoTypeInformation
$summary | Format-Table -AutoSize
