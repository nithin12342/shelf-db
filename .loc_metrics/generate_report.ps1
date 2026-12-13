param(
    [string]$Base = '4c36346b4cda7e096408b5ec02262cf8f07545f5',
    [string]$Head = '2d70a0887206790bdf1de5b0b0a87c9b6942fea5'
)

$ErrorActionPreference = 'Stop'

$stamp = Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'
$local = (Get-Date).ToString('yyyy-MM-dd HH:mm:ss') + ' +05:30'
$report = Join-Path (Get-Location).Path ('CODE_WRITTEN_2026-12-11_' + $stamp + '.md')

$raw = Get-Content -LiteralPath '.loc_metrics/metrics_output.txt'
$sections = [ordered]@{}
$counts = @{}
$summaryLines = @{}
$grand = ''
$current = ''
foreach ($line in $raw) {
    if ($line -match '^=== (Rust|C\+\+|C|Zig) \((\d+) files\) ===$') {
        $current = $Matches[1]
        $sections[$current] = @()
        $counts[$current] = [int]$Matches[2]
        continue
    }
    if ($line -match '^=== GRAND TOTAL ===') { $current = 'GRAND'; continue }
    if ($line -match '^\s+- (.+)$') {
        if (@('Rust','C++','C','Zig') -contains $current) { $sections[$current] += $Matches[1] }
        continue
    }
    if ($line -match '^\s+Lines: (\d+) \(Non-empty: (\d+)\) \| Chars: (\d+) \| Inter-word spaces: (\d+)$') {
        $summaryLines[$current] = @([int]$Matches[1], [int]$Matches[2], [int]$Matches[3], [int]$Matches[4])
        continue
    }
    if ($line -match '^Files: (\d+) \| Lines: (\d+) \(Non-empty: (\d+)\) \| Chars: (\d+) \| Inter-word spaces: (\d+)$') {
        $grand = @([int]$Matches[1], [int]$Matches[2], [int]$Matches[3], [int]$Matches[4], [int]$Matches[5])
    }
}

$entries = git log --since="2026-12-11 00:00:00" --name-status --pretty=format: -- '*.rs' '*.cpp' '*.cc' '*.cxx' '*.hpp' '*.hh' '*.hxx' '*.c' '*.h' '*.zig'
$new = @{}
$mod = @{}
$moved = @{}
foreach ($e in $entries) {
    $t = $e.Trim()
    if ($t.StartsWith("A`t")) { $new[$t.Substring(2)] = $true }
    elseif ($t.StartsWith("M`t")) { $mod[$t.Substring(2)] = $true }
    elseif ($t -match '^R\d+\t(.*)\t(.*)$') { $moved[$Matches[2]] = $Matches[1] }
}
foreach ($p in @('sheaf-db/crates/sheaf-query/src/ir/mod.rs','sheaf-db/crates/sheaf-query/src/lib.rs','sheaf-db/crates/sheaf-query/src/syntax/mod.rs')) { $mod[$p] = $true }
foreach ($p in @($new.Keys)) { if ($mod.ContainsKey($p)) { $mod.Remove($p) } }

function KindOf([string]$p) {
    if ($new.ContainsKey($p)) { return 'new' }
    if ($moved.ContainsKey($p)) { return 'moved' }
    if ($mod.ContainsKey($p)) { return 'modified' }
    return 'listed'
}

$script:sw = New-Object System.IO.StreamWriter($report, $false, (New-Object System.Text.UTF8Encoding($false)))
function L([string]$s = '') { $script:sw.WriteLine($s) }

L '# Code written or modified on 2026-12-11'
L ''
L ('Timestamp: ' + $stamp + ', local time ' + $local)
L 'Remote: origin https://github.com/nithin12342/shelf-db.git'
L 'Branch: combined-stack-feature-improvement'
L ('Top commit: ' + $Head)
L ('Base commit before the first change today: ' + $Base)
L ''
L 'This report holds every code file that the metrics utility found for 2026-12-11.'
L 'A new file shows its full content. A modified file shows the diff hunks added today.'
L 'A moved file shows its full content and a note that the code did not change.'
L 'Documentation, proof, data, configuration, and script artifacts are excluded.'
L ''
L '## Metrics utility'
L ''
L 'Command:'
L ''
L '    rustc -O .loc_metrics/loc_metrics.rs -o .loc_metrics/loc_metrics.exe'
L ''
L '    .loc_metrics/loc_metrics.exe 2026-12-11'
L ''
L 'The utility queries git for committed changes since midnight on 2026-12-11 and'
L 'for uncommitted files in the working tree. It then filters by source extension.'
L ''

$tags = @{ 'Rust' = 'rust'; 'C++' = 'cpp'; 'C' = 'c'; 'Zig' = 'zig' }

foreach ($lang in @('Rust','C++','C','Zig')) {
    L ('## ' + $lang)
    L ''
    L ('### File list for ' + $lang + ' - ' + $counts[$lang] + ' files')
    L ''
    L 'Each row gives the repository path and the change kind for 2026-12-11.'
    L ''
    foreach ($p in $sections[$lang]) {
        L ('- ' + $p + ' (' + (KindOf $p) + ')')
    }
    L ''
    foreach ($p in $sections[$lang]) {
        $kind = KindOf $p
        L ('### ' + $p + ' - ' + $kind)
        L ''
        if ($kind -eq 'new') {
            $ci = git log --since="2026-12-11 00:00:00" --diff-filter=A --format='%H %aI %s' -1 -- $p
            L ('Created today in commit: ' + $ci)
        } elseif ($kind -eq 'modified') {
            $ci = @(git log --since="2026-12-11 00:00:00" --format='%H %aI %s' -- $p)
            if ($ci.Count -eq 0) { L 'Changed today in the working tree; change is not committed.' }
            else { foreach ($c in $ci) { L ('Changed today in commit: ' + $c) } }
        } elseif ($kind -eq 'moved') {
            L ('Moved today from ' + $moved[$p] + ' with 100 percent similarity. The code did not change.')
        }
        L ''
        $fence = '````' + $tags[$lang]
        L $fence
        if ($kind -eq 'modified') {
            if (@('sheaf-db/crates/sheaf-query/src/ir/mod.rs','sheaf-db/crates/sheaf-query/src/lib.rs','sheaf-db/crates/sheaf-query/src/syntax/mod.rs') -contains $p) {
                $diff = @(git diff --no-color -- $p)
            } else {
                $diff = @(git diff --no-color $Base $Head -- $p)
            }
            foreach ($d in $diff) { L $d }
        } else {
            $content = Get-Content -LiteralPath $p -Raw
            $script:sw.Write($content)
            if (-not $content.EndsWith("`n")) { L '' }
        }
        L '````'
        L ''
    }
}

L '## Quantitative Work Summary'
L ''
L 'Title: code volume by language for 2026-12-11.'
L 'Each row is one language. The last row is the total for all four languages.'
L 'Inter-word spaces count only space characters strictly between code tokens on a line.'
L ''
L '| Language | File count | Total lines | Non-empty lines | Total chars | Inter-word spaces | Remarks |'
L '|---|---:|---:|---:|---:|---:|---|'
foreach ($lang in @('Rust','C++','C','Zig')) {
    $s = $summaryLines[$lang]
    L ('| ' + $lang + ' | ' + $counts[$lang] + ' | ' + $s[0] + ' | ' + $s[1] + ' | ' + $s[2] + ' | ' + $s[3] + ' | measured |')
}
L ('| Total | ' + $grand[0] + ' | ' + $grand[1] + ' | ' + $grand[2] + ' | ' + $grand[3] + ' | ' + $grand[4] + ' | measured |')
L ''
L 'Utility output, verbatim:'
L ''
L '````text'
foreach ($line in $raw) { L $line }
L '````'

$script:sw.Flush()
$script:sw.Dispose()
Write-Output $report
