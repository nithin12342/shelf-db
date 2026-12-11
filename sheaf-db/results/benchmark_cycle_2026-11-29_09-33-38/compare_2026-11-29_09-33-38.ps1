# Compare MongoDB output with ShelfDB
# Timestamp: 2026-11-29_09-33-38 +05:30
$ErrorActionPreference = 'Stop'
$root = "C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db\results\benchmark_cycle_2026-11-29_09-33-38"
function Checksum([string]$text) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  return ([System.BitConverter]::ToString($sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($text))) -replace '-', '')
}
function Norm([string]$v) {
  if ($v -match '^-?\d+\.0$') { return $v.Substring(0, $v.Length - 2) }
  return $v
}
$summary = @()
foreach ($id in @('Q01','Q05','Q14','Q10')) {
  # MongoDB canonical rows
  $raw = Get-Content (Join-Path $root "01_MONGODB_TPCH\${id}_last.txt")
  $mongoRows = @()
  foreach ($line in $raw) {
    $t = $line.Trim()
    if ($t -eq '' -or $t -eq '[' -or $t -eq ']') { continue }
    $tokens = @()
    foreach ($m in [regex]::Matches($t, "(\b\d+\b)|'([^']*)'")) {
      if ($m.Groups[1].Success) { $tokens += $m.Groups[1].Value }
      else { $tokens += $m.Groups[2].Value }
    }
    if ($tokens.Count -gt 0) { $mongoRows += ($tokens -join '|') }
  }
  $mongoRows = @($mongoRows | Sort-Object)
  $mongoCheck = Checksum ($mongoRows -join "`n")

  # ShelfDB canonical rows
  $json = Get-Content (Join-Path $root "02_SHELFB_MONGODB\${id}.json") -Raw | ConvertFrom-Json
  $shRows = @()
  foreach ($row in @($json.results[0].rows)) {
    $vals = @()
    foreach ($cell in @($row)) {
      if ($cell -is [System.Management.Automation.PSCustomObject]) {
        $prop = $cell.PSObject.Properties | Select-Object -First 1
        $vals += Norm ([string]$prop.Value)
      } else { $vals += Norm ([string]$cell) }
    }
    $shRows += ($vals -join '|')
  }
  $shRows = @($shRows | Sort-Object)
  $shCheck = Checksum ($shRows -join "`n")

  $summary += [pscustomobject]@{
    Id=$id
    MongoRows=$mongoRows.Count
    ShelfRows=$shRows.Count
    MongoChecksum=$mongoCheck
    ShelfChecksum=$shCheck
    Parity=($mongoCheck -eq $shCheck)
  }
}
$summary | Export-Csv -Path (Join-Path $root 'parity.csv') -NoTypeInformation
$summary | Format-Table -AutoSize
