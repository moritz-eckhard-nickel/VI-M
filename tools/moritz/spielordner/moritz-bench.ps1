# moritz-bench.ps1: Benchmark ueber mehrere Orte, ohne fuer jeden Ort eine Aufnahme.
#
# Szenen sind Spielstand-Schnappschuesse (moritz-save.ps1). Story ueberspringen = einmal
# hinspielen und sichern:
#      .\moritz-save.ps1 -Save bench-stadt-tag      (Spiel vorher schliessen)
# Jeder Schnappschuss "bench-*" ist dann automatisch eine Szene, dazu testenv-prolog.
#
# Pro Szene: Spielstand zurueck -> Spiel starten -> Menue "Fortsetzen" (wie in der
# Grundaufnahme) -> warten, bis die Szene steht (Draws im Fenstertitel, keine feste Zeit)
# -> erzeugte Bewegung: umsehen, laufen, umdrehen, -Seconds lang -> Spiel zu.
# Ergebnisse: wie beim Autotest in inputs\results.txt, dazu eine Tabelle
# inputs\bench-<zeit>.md (Median, 10 %, p95 je Szene).
#
#   .\moritz-bench.ps1                         alle Szenen, je 1 Lauf, 90 s Bewegung
#   .\moritz-bench.ps1 -Scenes bench-stadt-tag -Runs 2 -Seconds 120
#   .\moritz-bench.ps1 -Bilder -Every 0.5      mit Diagnose-Build und Bildern je Szene
#   .\moritz-bench.ps1 -Set 'VICTORY_AMBIENT_FLOOR=0.4' -Tag 'floor 0.4'
#   .\moritz-bench.ps1 -Warm                   ein Lauf vorab, der nur den Shader-Cache fuellt
#
# Waehrend des Laufs Maus und Tastatur nicht anfassen; F11 bricht den laufenden Lauf ab.
param(
    [string[]]$Scenes,
    [int]$Runs = 1,
    [int]$Seconds = 90,
    [string]$Profile = 'performance',
    [string]$Tag,
    [string]$Base,                  # Grundaufnahme fuer den Weg durchs Menue (Standard: die neueste rec-*.txt)
    [int]$SceneDraws = 1000,        # ab 60 % davon gilt die Szene als geladen (Menue < 100, Ladebild <= 5)
    [int]$Settle = 45,              # s nach dem Laden ohne Eingabe und ohne Messung (Einblenden, Streaming, kurze Szene)
    [switch]$Bilder,
    [double]$Every = 2,
    [string[]]$Set = @(),
    [switch]$Warm,
    [switch]$DryRun                 # nur die Eingabedateien inputs\bench-<szene>.txt schreiben
)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$inputs = Join-Path $here 'inputs'
$store = 'E:\gta6\moritz-local\saves'

if (-not $Scenes) {
    $Scenes = @(Get-ChildItem $store -Directory | Where-Object { $_.Name -like 'bench-*' } | Sort-Object Name | ForEach-Object Name)
    if (Test-Path (Join-Path $store 'testenv-prolog')) { $Scenes = @('testenv-prolog') + $Scenes }
}
if (-not $Scenes) { throw "keine Szenen: erst mit .\moritz-save.ps1 -Save bench-<name> einen Spielstand sichern" }
foreach ($s in $Scenes) { if (-not (Test-Path (Join-Path $store $s))) { throw "kein Schnappschuss $s in $store" } }

if (-not $Base) {
    $Base = Get-ChildItem (Join-Path $inputs 'rec-*.txt') | Sort-Object Name | Select-Object -Last 1 -ExpandProperty FullName
    if (-not $Base) { throw 'keine Grundaufnahme inputs\rec-*.txt (fuer den Weg durchs Menue)' }
}

# Der Weg durchs Menue: alles aus der Grundaufnahme bis zu ihrem ersten Sync-Punkt (S).
$baseLines = Get-Content $Base
$menu = New-Object System.Collections.Generic.List[string]
$syncAt = $null
foreach ($l in $baseLines) {
    if ($l.StartsWith('#')) { continue }
    $p = $l.Split(' ')
    if ($p.Length -ge 2 -and $p[1] -eq 'S') { $syncAt = [long]$p[0]; break }
    if ($p.Length -ge 2 -and $p[1] -eq 'P') { continue }   # Abschnitte leitet der Player selbst ab
    $menu.Add($l)
}
if ($null -eq $syncAt) { throw "die Grundaufnahme $Base hat keinen Sync-Punkt (S)" }

# Erzeugte Bewegung nach dem Sync-Punkt. Zeilen: "<ms> M dx dy" (Maus relativ),
# "<ms> K vk scan ext 1/0" (Taste). W = 0x57/17, A = 0x41/30, D = 0x44/32.
function New-Moves([long]$t0, [int]$seconds, [int]$settle) {
    $out = New-Object System.Collections.Generic.List[string]
    $t = $t0 + $settle * 1000             # erst ankommen lassen
    $end = $t + $seconds * 1000
    $out.Add(('{0} R' -f $t))             # Messung erst ab hier (moritz-input: Zeile R)
    $step = 50
    $pan = { param($from, $ms, $dx, $dy) $n = [int]($ms / $step); for ($i = 1; $i -le $n; $i++) { $out.Add(('{0} M {1} {2}' -f ($from + $i * $step), $dx, $dy)) }; $from + $n * $step }
    $key = { param($at, $vk, $scan, $down) $out.Add(('{0} K {1} {2} 0 {3}' -f $at, $vk, $scan, $(if ($down) { 1 } else { 0 }))) }
    while ($t -lt $end) {
        # 1) Rundumblick nach rechts (~360 Grad bei mittlerer Empfindlichkeit), kurz hoch und runter.
        $t = & $pan $t 6000 24 0
        $t = & $pan $t 800 0 -12
        $t = & $pan $t 1600 0 12
        $t = & $pan $t 800 0 -12
        # 2) Vorwaerts laufen und dabei langsam drehen.
        & $key $t 87 17 $true
        $t = & $pan $t 6000 4 0
        & $key $t 87 17 $false
        # 3) Seitlich, dann umdrehen und zurueck.
        & $key $t 65 30 $true; $t += 1500; & $key $t 65 30 $false
        $t = & $pan $t 2000 36 0
        & $key $t 87 17 $true; $t += 5000; & $key $t 87 17 $false
        & $key $t 68 32 $true; $t += 1500; & $key $t 68 32 $false
        # 4) Schnelle Drehung nach links (Streaming bei schnellen Kamerawechseln).
        $t = & $pan $t 1500 -60 0
        $t += 1000
    }
    $out.Add(('{0} E' -f [math]::Max($t, $end)))   # eine angefangene Runde des Musters laeuft zu Ende
    return $out
}

$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
if (-not $Tag) {
    $exe = Join-Path $here 'victory.exe'
    $Tag = 'bench ' + $(if (Test-Path $exe) { (Get-FileHash $exe -Algorithm SHA256).Hash.Substring(0, 8) } else { '?' })
}
$autotest = Join-Path $here 'moritz-autotest.ps1'
$resultsFile = Join-Path $inputs 'results.txt'
$before = @(Get-Content $resultsFile -ErrorAction SilentlyContinue).Count
$table = New-Object System.Collections.Generic.List[object]

foreach ($scene in $Scenes) {
    $rec = Join-Path $inputs ("bench-$scene.txt")
    $lines = New-Object System.Collections.Generic.List[string]
    $lines.Add('# moritz-input v2, ms seit Start: K vk scan ext 1/0 | M dx dy | B flags | W delta | S sync draws fps | F fps fg ms draws (2-s-Probe) | E ende')
    $lines.Add("# save=$scene")
    $lines.Add("# recorded=$(Get-Date -Format s) (erzeugt von moritz-bench.ps1 aus $(Split-Path $Base -Leaf), $Seconds s Bewegung)")
    foreach ($l in $menu) { $lines.Add($l) }
    $lines.Add(('{0} S {1} 0' -f $syncAt, $SceneDraws))
    foreach ($l in (New-Moves $syncAt $Seconds $Settle)) { $lines.Add($l) }
    [IO.File]::WriteAllLines($rec, $lines)

    # (kein "|" im Tag: die Ergebniszeile trennt ihre Felder damit)
    if ($DryRun) { Write-Host "geschrieben: $rec ($($lines.Count) Zeilen)"; continue }
    $sceneTag = "$Tag - $scene"
    $args1 = @{ Recording = $rec; Save = $scene; Profile = $Profile; Set = $Set }
    if ($Bilder) { $args1.Bilder = $true; $args1.Every = $Every; $args1.AfterSync = $true; $args1.ForSeconds = $Settle + $Seconds }
    if ($Warm) {
        Write-Host "=== ${scene}: Vorlauf (fuellt den Shader-Cache, zaehlt nicht) ===" -ForegroundColor DarkCyan
        & $autotest @args1 -Runs 1 -Tag "$sceneTag (Vorlauf)"
        $Warm = $false   # der Cache gilt fuer alle Szenen
    }
    Write-Host "=== Szene ${scene}: $Runs Lauf/Laeufe, $Seconds s Bewegung ===" -ForegroundColor Green
    & $autotest @args1 -Runs $Runs -Tag $sceneTag
}

if ($DryRun) { return }
# Tabelle aus den neuen Zeilen von results.txt.
$new = @(Get-Content $resultsFile -ErrorAction SilentlyContinue | Select-Object -Skip $before)
$md = New-Object System.Collections.Generic.List[string]
$md.Add("# Benchmark $stamp ($Tag, Profil $Profile, $Seconds s Bewegung)")
$md.Add('')
$md.Add('| Szene | Lauf | FPS Median (Log) | 10 % | min | p95 ms | p99 ms | laengster ms | draws |')
$md.Add('|---|---|---|---|---|---|---|---|---|')
foreach ($l in $new) {
    if ($l -match 'Vorlauf') { continue }
    $f = $l.Split('|') | ForEach-Object { $_.Trim() }
    $scene = if ($f.Count -gt 1 -and $f[1] -match ' - (.+?), Lauf') { $Matches[1] } else { '?' }
    $run = if ($l -match 'Lauf (\d+/\d+)') { $Matches[1] } else { '' }
    if ($l -match 'ABSTURZ') { $md.Add("| $scene | $run | ABSTURZ | | | | | | |"); continue }
    $log = ($f | Where-Object { $_ -like 'Log 5-s:*' } | Select-Object -First 1)
    $g = { param($re) if ($log -match $re) { $Matches[1] } else { '-' } }
    $md.Add(('| {0} | {1} | {2} | {3} | {4} | {5} | {6} | {7} | {8} |' -f $scene, $run,
        (& $g 'FPS Median ([\d.]+)'), (& $g '10% ([\d.]+)'), (& $g 'min ([\d.]+)'),
        (& $g 'p95 ([\d.]+)'), (& $g 'p99 ([\d.]+)'), (& $g 'laengster ([\d.]+)'), (& $g 'draws (\d+)')))
}
$out = Join-Path $inputs "bench-$stamp.md"
[IO.File]::WriteAllLines($out, $md)
Write-Host ''
$md | ForEach-Object { Write-Host $_ }
Write-Host "Tabelle: $out" -ForegroundColor Cyan
