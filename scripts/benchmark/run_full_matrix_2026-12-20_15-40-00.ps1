# Timestamp: 2026-12-20_15-40-00. Local time 15:40:00 +05:30.
# Remote: origin https://github.com/nithin12342/shelf-db.git
# Branch: combined-stack-feature-improvement
# Runs one full-data database pair at a time. Two CPUs and 4 GB per container.
# Never starts two engines at once. Writes explicit unsupported for missing drivers.

param(
    [string]$Root = (Get-Location).Path,
    [int]$PauseSeconds = 180
)

$ErrorActionPreference = "Stop"
$repo = $Root
$results = Join-Path $repo "sheaf-db/results"
$stamp = Get-Date -Format "yyyy-MM-dd_HH-mm-ss"
$outDir = Join-Path $results "consolidated_full_$stamp"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

function New-record {
    param($Database, $Dataset, $Strength, $Driver, $Status, $Cause, $Numbers)
    [pscustomobject]@{
        Database  = $Database
        Dataset   = $Dataset
        Strength  = $Strength
        Driver    = $Driver
        Status    = $Status
        Cause     = $Cause
        Numbers   = $Numbers
        StartedAt = (Get-Date).ToString("yyyy-MM-ddTHH:mm:sszzz")
    }
}

$records = @()

# 1. SQLite: full TPC-H SF1 scan driver exists and is compiled.
$sqliteDriver = Join-Path $repo "sheaf-db/target/debug/full_tpch_driver.exe"
$lineitem = "C:\Users\thela\OneDrive\Desktop\folder\bench_deps\tpch_sf1_full\lineitem.tbl"
if ((Test-Path $sqliteDriver) -and (Test-Path $lineitem)) {
    $caseOut = Join-Path $outDir "SQLITE_TPCH_SF1"
    & $sqliteDriver --out $caseOut --lineitem $lineitem `
        --sqlite (Join-Path $repo "tools_work/sqlite/sqlite3.exe") `
        --shelf-bench (Join-Path $repo "sheaf-db/target/debug/tpch_scan_bench.exe") `
        --passes 3
    $json = Get-ChildItem $caseOut -Filter "FULL_TPCH_SCAN_PAIR_*.json" | Select-Object -First 1
    if ($json) {
        $data = Get-Content $json.FullName -Raw | ConvertFrom-Json
        $bestShelf = ($data.shelfb_runs | Where-Object status -eq "measured" | `
            ForEach-Object { [double]$_.rep_ms } | Measure-Object -Minimum).Minimum
        $bestSqlite = ($data.sqlite_time_ms_each | Measure-Object -Minimum).Minimum
        $rowCount = $data.shelfb_runs[0].rows
        $numbers = "SQLite best $bestSqlite ms; ShelfDB best $bestShelf ms; rows $rowCount"
        $records += New-record "SQLite" "TPC-H SF1 full lineitem.tbl" `
            "Embedded single-file scan" "full_tpch_driver.exe" "Measured" "" $numbers
    } else {
        $records += New-record "SQLite" "TPC-H SF1 full lineitem.tbl" `
            "Embedded single-file scan" "full_tpch_driver.exe" "Unsupported" "No evidence JSON" ""
    }
} else {
    $records += New-record "SQLite" "TPC-H SF1 full lineitem.tbl" `
        "Embedded single-file scan" "full_tpch_driver.exe" "Unsupported" "Driver or full table absent" ""
}
if ($PauseSeconds -gt 0) { Start-Sleep -Seconds $PauseSeconds }

# 2. DuckDB: full TPC-H SF1 scan driver exists and is compiled.
$duckDriver = Join-Path $repo "sheaf-db/target/debug/full_duckdb_driver.exe"
$duckCli = "C:\Users\thela\OneDrive\Desktop\folder\bench_deps\duckdb\duckdb.exe"
if ((Test-Path $duckDriver) -and (Test-Path $duckCli) -and (Test-Path $lineitem)) {
    $caseOut = Join-Path $outDir "DUCKDB_TPCH_SF1"
    & $duckDriver --out $caseOut --lineitem $lineitem --duckdb $duckCli `
        --shelf-bench (Join-Path $repo "sheaf-db/target/debug/tpch_scan_bench.exe") `
        --passes 3
    $json = Get-ChildItem $caseOut -Filter "FULL_TPCH_DUCKDB_PAIR_*.json" | Select-Object -First 1
    if ($json) {
        $data = Get-Content $json.FullName -Raw | ConvertFrom-Json
        $bestDuck = ($data.duckdb_time_ms_each | Measure-Object -Minimum).Minimum
        $bestShelf = ($data.shelfb_runs | Where-Object status -eq "measured" | `
            ForEach-Object { [double]$_.rep_ms } | Measure-Object -Minimum).Minimum
        $rowCount = $data.shelfb_runs[0].rows
        $numbers = "DuckDB best $bestDuck ms; ShelfDB best $bestShelf ms; rows $rowCount"
        $records += New-record "DuckDB" "TPC-H SF1 full lineitem.tbl" `
            "Columnar analytical scan" "full_duckdb_driver.exe" "Measured" "" $numbers
    } else {
        $records += New-record "DuckDB" "TPC-H SF1 full lineitem.tbl" `
            "Columnar analytical scan" "full_duckdb_driver.exe" "Unsupported" "No evidence JSON" ""
    }
} else {
    $records += New-record "DuckDB" "TPC-H SF1 full lineitem.tbl" `
        "Columnar analytical scan" "full_duckdb_driver.exe" "Unsupported" "Driver, CLI, or full table absent" ""
}
if ($PauseSeconds -gt 0) { Start-Sleep -Seconds $PauseSeconds }

# 3 to 7. No full-data driver exists yet. Record the named cause. Do not invent numbers.
$pending = @(
    @{ Database="DuckDB"; Dataset="IMdb 1.900 GB"; Strength="Columnar analytical join"; Cause="No full-data IMDb driver" },
    @{ Database="PostgreSQL"; Dataset="TPC-H SF1 full lineitem.tbl and IMDb 1.900 GB"; Strength="Relational join with ACID and optimizer"; Cause="postgres_driver uses a synthetic Tick fixture; full loader not built" },
    @{ Database="Redis"; Dataset="YCSB 0.17.0 full workload"; Strength="In-memory key lookup and set and get throughput"; Cause="Java and Maven absent; YCSB cannot build. redis_driver uses a generated key set" },
    @{ Database="ScyllaDB"; Dataset="IMDb denormalized 1.900 GB and YCSB"; Strength="Wide-column point lookup and range slice"; Cause="No full-data ScyllaDB driver" },
    @{ Database="Neo4j"; Dataset="SNAP Facebook and LiveJournal and LDBC SNB"; Strength="Graph traversal and two-hop path"; Cause="No full-data Neo4j driver" },
    @{ Database="Kdb+"; Dataset="Full synthetic tick series and IEEE fraud"; Strength="Vector window aggregation and exact timestamp lookup"; Cause="Token present but no full-data Kdb+ driver" }
)
foreach ($item in $pending) {
    $records += New-record $item.Database $item.Dataset $item.Strength "none" "Unsupported" $item.Cause ""
}

$records | Export-Csv -Path (Join-Path $outDir "CONSOLIDATED_FULL_MATRIX.csv") -NoTypeInformation

$lines = @()
$lines += "# Consolidated full-data comparison"
$lines += ""
$lines += "Timestamp: $stamp. Local time +05:30."
$lines += "Remote: origin https://github.com/nithin12342/shelf-db.git"
$lines += "Branch: combined-stack-feature-improvement"
$lines += "Top commit: $(git rev-parse HEAD)"
$lines += ""
$lines += "ShelfDB is the reference system. It is measured in every pair. It is not added as a seventh opponent."
$lines += ""
$lines += "| Database | Full data set | Strength | Status | Numbers | Cause |"
$lines += "|---|---|---|---|---|---|"
foreach ($r in $records) {
    $lines += "| $($r.Database) | $($r.Dataset) | $($r.Strength) | $($r.Status) | $($r.Numbers) | $($r.Cause) |"
}
$lines | Set-Content -Path (Join-Path $outDir "CONSOLIDATED_FULL_MATRIX.md") -Encoding UTF8
Write-Output "consolidated=$(Join-Path $outDir 'CONSOLIDATED_FULL_MATRIX.md')"
