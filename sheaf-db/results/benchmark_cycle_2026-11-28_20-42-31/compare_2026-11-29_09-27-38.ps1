# Compare Neo4j partial output with ShelfDB
# Timestamp: 2026-11-29_09-27-38 +05:30
$ErrorActionPreference = 'Stop'
$root = "C:\Users\thela\OneDrive\Desktop\folder\shelf-db\sheaf-db\results\benchmark_cycle_2026-11-28_20-42-31"
function Checksum([string]$text) {
  $sha = [System.Security.Cryptography.SHA256]::Create()
  return ([System.BitConverter]::ToString($sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($text))) -replace '-', '')
}
$summary = @()
foreach ($id in @('Q01','Q05','Q14')) {
  $text = (Get-Content (Join-Path $root "01_NEO4J_GRAPH\${id}_last.txt") -Raw).Trim()
  $lines = @($text -split "`n" | Select-Object -Skip 1 | ForEach-Object {
    $line = $_ -replace '"', ''
    $line = $line -replace '^,\s*', ''
    $parts = $line -split ','
    $parts = @($parts | ForEach-Object {
      $p = $_.Trim()
      if ($p -match '^-?[0-9]+\.0$') { $p.Substring(0, $p.Length - 2) } else { $p }
    })
    ($parts -join '|')
  } | Where-Object { $_ } | Sort-Object)
  $neoCheck = Checksum ($lines -join "`n")
  $json = Get-Content (Join-Path $root "02_SHELFB_NEO4J\${id}.json") -Raw | ConvertFrom-Json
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
  $shCheck = Checksum ($shLines -join "`n")
  $summary += [pscustomobject]@{ Id=$id; Neo4jChecksum=$neoCheck; ShelfChecksum=$shCheck; Parity=($neoCheck -eq $shCheck) }
}
$summary | Export-Csv -Path (Join-Path $root 'parity.csv') -NoTypeInformation
$summary | Format-Table -AutoSize
