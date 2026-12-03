# moritz-openworld.ps1: der Open-World-Autotest (der einzige Test, Handoff Abschnitt 5b).
#
# Pro Lauf: Spielstand bench-nach-prolog zurueck -> Spiel starten -> Menue "Fortsetzen" ->
# warten, bis das Haus geladen ist -> den kalibrierten Weg aus dem Haus abspielen
# (inputs\weg-haus.txt) -> warten, bis die Draws "draussen" zeigen (sonst: WEG HAENGT,
# Lauf abgebrochen, nicht gewertet) -> ruhen lassen -> -Seconds lang feste Bewegung ->
# Spiel zu -> playbench.py --window ueber genau das Messfenster -> eine Zeile "OW" in
# inputs\results.txt (fps Median, 10 %, p95, K = weisse Texturen, verdraengt pro Minute).
#
#   .\moritz-openworld.ps1 -Warm -Runs 3                  neuer Build: 1 Vorlauf + 3 Laeufe
#   .\moritz-openworld.ps1 -Runs 3 -Tag 'r18b'
#   .\moritz-openworld.ps1 -Runs 3 -Set 'VICTORY_STORE_BESIDE=1' -Tag 'r18b beside'   (A/B, ein Schalter)
#
# Waehrend des Laufs Maus und Tastatur nicht anfassen; F11 bricht ab. Nie starten, waehrend
# Moritz spielt (Regel 5): das Skript prueft das und bricht ab, wenn victory.exe schon laeuft.
#
# Weg neu kalibrieren: inputs\weg-haus.txt neu schreiben (Zeilen "<ms> K vk scan ext 1/0" und
# "<ms> M dx dy" ab 0, Kopf "# draussen=<draws/frame-Schwelle>"). Siehe Handoff 5b.
param(
    [int]$Runs = 3,
    [switch]$Warm,
    [int]$Seconds = 120,
    [int]$Settle = 10,              # s draussen ohne Eingabe vor der Messung (laenger: nach ~30 s Leerlauf kommt die Kinokamera)
    [int]$HouseSettle = 40,         # s nach dem Laden: erst Einfuehrungsaufnahme vom Wasser (~25 s), dann Steuerung
    [int]$OutsideTimeout = 60,      # s nach dem Weg: kommen die Draws nicht, haengt der Weg
    [string]$Weg,
    [string]$Profile = 'performance',
    [string]$Tag,
    [string]$Base,
    [string[]]$Set = @()
)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$inputs = Join-Path $here 'inputs'
$scene = 'bench-nach-prolog'
$playbench = 'E:\gta6\moritz-local\r16\playbench.py'
if (-not $Weg) { $Weg = Join-Path $inputs 'weg-haus.txt' }
if (-not (Test-Path $Weg)) { throw "kein kalibrierter Weg $Weg (Handoff 5b)" }
if (Get-Process victory -ErrorAction SilentlyContinue) { throw 'victory.exe laeuft schon (spielt Moritz?): kein Test (Regel 5)' }

if (-not $Base) {
    $Base = Get-ChildItem (Join-Path $inputs 'rec-*.txt') | Sort-Object Name | Select-Object -Last 1 -ExpandProperty FullName
    if (-not $Base) { throw 'keine Grundaufnahme inputs\rec-*.txt (fuer den Weg durchs Menue)' }
}
# Weg durchs Menue: Grundaufnahme bis zum ersten Sync-Punkt.
$menu = New-Object System.Collections.Generic.List[string]
$syncAt = $null
foreach ($l in (Get-Content $Base)) {
    if ($l.StartsWith('#')) { continue }
    $p = $l.Split(' ')
    if ($p.Length -ge 2 -and $p[1] -eq 'S') { $syncAt = [long]$p[0]; break }
    if ($p.Length -ge 2 -and $p[1] -eq 'P') { continue }
    $menu.Add($l)
}
if ($null -eq $syncAt) { throw "die Grundaufnahme $Base hat keinen Sync-Punkt (S)" }

# Kalibrierter Weg: relative Zeiten, Schwelle "draussen" im Kopf.
$outside = 5000
$wegLines = New-Object System.Collections.Generic.List[object]
foreach ($l in (Get-Content $Weg)) {
    if ($l -match '^#\s*draussen=(\d+)') { $outside = [int]$Matches[1]; continue }
    if (-not $l -or $l.StartsWith('#')) { continue }
    $p = $l.Split(' ', 2)
    $wegLines.Add(@([long]$p[0], $p[1]))
}
$wegLen = if ($wegLines.Count) { ($wegLines | ForEach-Object { $_[0] } | Measure-Object -Maximum).Maximum } else { 0 }

# Feste Bewegung draussen (wie moritz-bench.ps1): umsehen, laufen, umdrehen, schnell drehen.
function New-Moves([long]$t0, [int]$seconds) {
    $out = New-Object System.Collections.Generic.List[string]
    $t = $t0; $end = $t + $seconds * 1000
    $out.Add(('{0} R' -f $t))
    $step = 50
    $pan = { param($from, $ms, $dx, $dy) $n = [int]($ms / $step); for ($i = 1; $i -le $n; $i++) { $out.Add(('{0} M {1} {2}' -f ($from + $i * $step), $dx, $dy)) }; $from + $n * $step }
    $key = { param($at, $vk, $scan, $down) $out.Add(('{0} K {1} {2} 0 {3}' -f $at, $vk, $scan, $(if ($down) { 1 } else { 0 }))) }
    while ($t -lt $end) {
        $t = & $pan $t 6000 24 0
        $t = & $pan $t 800 0 -12
        $t = & $pan $t 1600 0 12
        $t = & $pan $t 800 0 -12
        & $key $t 87 17 $true
        $t = & $pan $t 6000 4 0
        & $key $t 87 17 $false
        & $key $t 65 30 $true; $t += 1500; & $key $t 65 30 $false
        $t = & $pan $t 2000 36 0
        & $key $t 87 17 $true; $t += 5000; & $key $t 87 17 $false
        & $key $t 68 32 $true; $t += 1500; & $key $t 68 32 $false
        $t = & $pan $t 1500 -60 0
        $t += 1000
    }
    $out.Add(('{0} E' -f [math]::Max($t, $end)))
    return $out
}

$rec = Join-Path $inputs 'openworld.txt'
$lines = New-Object System.Collections.Generic.List[string]
$lines.Add('# moritz-input v2, ms seit Start: K vk scan ext 1/0 | M dx dy | B flags | W delta | S sync draws fps [max_s] | F fps fg ms draws (2-s-Probe) | E ende')
$lines.Add("# save=$scene")
$lines.Add("# recorded=$(Get-Date -Format s) (erzeugt von moritz-openworld.ps1: $(Split-Path $Base -Leaf) + $(Split-Path $Weg -Leaf), $Seconds s Bewegung)")
foreach ($l in $menu) { $lines.Add($l) }
$lines.Add(('{0} S 1000 0' -f $syncAt))                       # Haus geladen (>= 600 draws)
$t0 = $syncAt + $HouseSettle * 1000
foreach ($w in $wegLines) { $lines.Add(('{0} {1}' -f ($t0 + $w[0]), $w[1])) }
$tOut = $t0 + $wegLen + 500
# WaitSync verlangt 60 % des Werts: Wert so, dass genau die Schwelle "draussen" gilt.
$lines.Add(('{0} S {1} 0 {2}' -f $tOut, [int][math]::Ceiling($outside / 0.6), $OutsideTimeout))
foreach ($l in (New-Moves ($tOut + $Settle * 1000) $Seconds)) { $lines.Add($l) }
[IO.File]::WriteAllLines($rec, $lines)

$exe = Join-Path $here 'victory.exe'
$build = (Get-FileHash $exe -Algorithm SHA256).Hash.Substring(0, 8)
if (-not $Tag) { $Tag = "$Profile $build" }
if ($Set.Count) { $Tag += ' [' + ($Set -join ';') + ']' }
$autotest = Join-Path $here 'moritz-autotest.ps1'
$results = Join-Path $inputs 'results.txt'

$plan = @()
if ($Warm) { $plan += , @('Vorlauf', 0) }
for ($i = 1; $i -le $Runs; $i++) { $plan += , @("Lauf $i/$Runs", $i) }
$ok = 0
foreach ($run in $plan) {
    $name = $run[0]
    Write-Host "=== Open World $Tag, $name ===" -ForegroundColor Green
    $mark = Join-Path $env:TEMP ("moritz-measure-{0}.txt" -f (Get-Date -Format 'yyyyMMddHHmmss'))
    $env:MORITZ_MEASURE_MARK = $mark
    try { & $autotest -Recording $rec -Save $scene -Profile $Profile -Set $Set -Runs 1 -Tag "OW $Tag, $name" }
    finally { Remove-Item Env:MORITZ_MEASURE_MARK -ErrorAction SilentlyContinue }
    $stamp = Get-Date -Format 'yyyy-MM-dd HH:mm'
    $m = if (Test-Path $mark) { @(Get-Content $mark) } else { @() }
    if ($m.Count -lt 2 -or $m[1] -match 'abgebrochen') {
        $why = if (($m -join ' ') -match 'weg-haengt') { 'WEG HAENGT (draussen nicht erreicht), neu kalibrieren' } elseif ($m.Count -eq 0) { 'Messung nie begonnen (Weg haengt, Absturz oder F11)' } else { 'abgebrochen (F11 oder Absturz)' }
        $line = "$stamp | OW $Tag, $name | NICHT GEWERTET: $why"
        Add-Content -LiteralPath $results -Value $line -Encoding UTF8
        Write-Host $line -ForegroundColor Red
        if ($why -like 'WEG HAENGT*') { Write-Host 'Abbruch: der Weg aus dem Haus muss neu kalibriert werden.' -ForegroundColor Red; break }
        continue
    }
    $from = $m[0].Trim(); $to = ($m[1] -split ' ')[0]
    $log = Get-ChildItem (Join-Path $env:LOCALAPPDATA 'victory\logs\victory-nvidia-play-*.log') | Sort-Object LastWriteTime | Select-Object -Last 1
    $pb = & python $playbench $log.FullName --window $from $to 2>&1
    $werte = ($pb | Where-Object { $_ -like 'WERTE:*' } | Select-Object -First 1)
    $line = "$stamp | OW $Tag, $name | $(if ($werte) { $werte } else { 'playbench ohne Werte' }) | $($log.Name) $from..$to"
    Add-Content -LiteralPath $results -Value $line -Encoding UTF8
    Write-Host $line -ForegroundColor Cyan
    Remove-Item $mark -ErrorAction SilentlyContinue
    if ($run[1] -gt 0) { $ok++ }
}
Write-Host "Fertig: $ok gewertete Laeufe. Zeilen 'OW' in $results" -ForegroundColor Cyan
