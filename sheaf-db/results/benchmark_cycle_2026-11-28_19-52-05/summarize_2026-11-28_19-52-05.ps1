# Summarize MariaDB pair
# Timestamp: 2026-11-28_19-52-05 +05:30
$ErrorActionPreference = 'Stop'
$root = "C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db\results\benchmark_cycle_2026-11-28_19-52-05"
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
$mariaRows = Import-Csv -Path (Join-Path $root '01_MARIADB_TPCH\timing_batch.csv') -Header Id,Run,Ms,Batch
$shRows = Import-Csv -Path (Join-Path $root '02_SHELFB_MARIADB\timing_us.csv') -Header Id,Run,Us
$summary = @()
foreach ($id in @('Q01','Q05','Q06','Q09','Q10','Q14')) {
  $mariaMs = Median @($mariaRows | Where-Object Id -eq $id | ForEach-Object { [double]$_.Ms })
  $mariaUs = [math]::Round($mariaMs * 1000.0 / 20.0, 1)
  $shUs = Median @($shRows | Where-Object Id -eq $id | ForEach-Object { [double]$_.Us })
  $speed = [math]::Round($mariaUs / $shUs, 2)
  $mariaText = (Get-Content (Join-Path $root "01_MARIADB_TPCH\${id}_last.txt") -Raw).Trim()
  $mariaLines = @($mariaText -split "`n" | ForEach-Object {
    $parts = $_ -split "`t"
    if ($parts.Count -eq 1) { $parts = $_ -split '\|' }
    if ($parts.Count -eq 1 -and $parts[0] -match '^-?[0-9]+\.0+$') { $parts[0] = $parts[0].TrimEnd('0').TrimEnd('.') }
    ($parts | ForEach-Object { $_.Trim() }) -join '|'
  } | Where-Object { $_ } | Sort-Object)
  $json = Get-Content (Join-Path $root "02_SHELFB_MARIADB\${id}_run1.json") -Raw | ConvertFrom-Json
  $shLines = @($json.results[0].rows | ForEach-Object {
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
  $mariaCheck = Checksum ($mariaLines -join "`n")
  $shCheck = Checksum ($shLines -join "`n")
  $summary += [pscustomobject]@{ Id=$id; MariaUs=$mariaUs; ShelfUs=$shUs; Speedup=$speed; MariaChecksum=$mariaCheck; ShelfChecksum=$shCheck; Parity=($mariaCheck -eq $shCheck) }
}
$summary | Export-Csv -Path (Join-Path $root 'summary.csv') -NoTypeInformation
$summary | Format-Table -AutoSize
