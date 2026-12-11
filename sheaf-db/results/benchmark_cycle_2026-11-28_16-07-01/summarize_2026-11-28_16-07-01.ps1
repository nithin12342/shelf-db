# Summarize DuckDB pair
# Timestamp: 2026-11-28_16-07-01 +05:30
$ErrorActionPreference = 'Stop'
$root = "C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db\results\benchmark_cycle_2026-11-28_16-07-01"
function Median([double[]]$values) {
  $sorted = $values | Sort-Object
  $mid = [int][math]::Floor($sorted.Count / 2)
  if ($sorted.Count % 2 -eq 1) { return [double]$sorted[$mid] }
  return [double][math]::Round(($sorted[$mid - 1] + $sorted[$mid]) / 2.0, 3)
}
function Checksum([string]$text) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  return ([System.BitConverter]::ToString($sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($text))) -replace '-', '')
}
$duckRows = Import-Csv -Path (Join-Path $root '01_DUCKDB_TPCH\timing_batch.csv') -Header Id,Run,Ms,Batch
$shelfRows = Import-Csv -Path (Join-Path $root '02_SHELFB_DUCKDB\timing_us.csv') -Header Id,Run,Us
$summary = @()
foreach ($id in @('Q01','Q05','Q06','Q09','Q10','Q14')) {
  $duckMs = Median @($duckRows | Where-Object Id -eq $id | ForEach-Object { [double]$_.Ms })
  $duckUs = [math]::Round($duckMs * 1000.0 / 100.0, 1)
  $shelfUs = Median @($shelfRows | Where-Object Id -eq $id | ForEach-Object { [double]$_.Us })
  $speed = [math]::Round($duckUs / $shelfUs, 2)
  $duckText = (Get-Content (Join-Path $root "01_DUCKDB_TPCH\${id}_last.txt") -Raw).Trim()
  $duckLines = @($duckText -split "`n" | Select-Object -Skip 1 | Where-Object { $_.Trim() } | ForEach-Object {
    $parts = $_ -split ','
    $parts = @($parts | ForEach-Object {
      $p = $_.Trim()
      if ($p -match '^-?[0-9]+\.0$') { $p.Substring(0, $p.Length - 2) } else { $p }
    })
    ($parts -join '|')
  } | Sort-Object)
  $duckCanon = ($duckLines -join "`n")
  $json = Get-Content (Join-Path $root "02_SHELFB_DUCKDB\${id}_run1.json") -Raw | ConvertFrom-Json
  $shelfLines = @($json.results[0].rows | ForEach-Object {
    $line = ''
    foreach ($cell in @($_)) {
      if ($cell -is [System.Management.Automation.PSCustomObject]) {
        $prop = $cell.PSObject.Properties | Select-Object -First 1
        $value = [string]$prop.Value
      } else { $value = [string]$cell }
      if ($value -match '^-?[0-9]+\.0$') { $value = $value.Substring(0, $value.Length - 2) }
      $line += $value
      $line += '|'
    }
    $line.TrimEnd('|')
  } | Sort-Object)
  $shelfCanon = ($shelfLines -join "`n")
  $duckCheck = Checksum $duckCanon
  $shelfCheck = Checksum $shelfCanon
  $summary += [pscustomobject]@{
    Id=$id; DuckUs=$duckUs; ShelfUs=$shelfUs; Speedup=$speed
    DuckChecksum=$duckCheck; ShelfChecksum=$shelfCheck; Parity=($duckCheck -eq $shelfCheck)
  }
}
$summary | Export-Csv -Path (Join-Path $root 'summary.csv') -NoTypeInformation
$summary | Format-Table -AutoSize
