# moritz-autotest.ps1: FPS-Test, der sich selbst spielt.
#
# 1) Einmal aufnehmen:
#      .\moritz-autotest.ps1 -Record -Save prolog-aktuell -Profile performance
#    Legt den Spielstand zurueck, startet das Spiel mit dem Profil und nimmt ab dem
#    Spielfenster alles auf. Im Titelmenue F8 (Sync-Punkt: "Menue da"), dann Fortsetzen
#    waehlen; wenn die Szene geladen ist und du steuern kannst, wieder F8; dann den Weg
#    spielen; F9 stoppt die Aufnahme. Das Spiel danach selbst schliessen.
#
# 2) Beliebig oft abspielen (ohne dich):
#      .\moritz-autotest.ps1 -Profile performance -Runs 3
#    Pro Lauf: Spiel zu? -> Spielstand zurueck -> Spiel starten -> Aufnahme abspielen
#    (an den Sync-Punkten wird gewartet, bis das Spiel so weit ist) -> alle 2 s FPS ->
#    Spiel schliessen. Ergebnisse: inputs\results.txt (eine Zeile pro Lauf), die 2-s-Werte
#    in inputs\run-<zeit>.csv. Waehrend des Laufs Maus und Tastatur nicht anfassen;
#    F11 bricht ab.
#
#    -Recording <datei>  welche Aufnahme (Standard: die neueste)
#    -Save <name>        welcher Schnappschuss (Standard: der aus der Aufnahme)
#    -Profile <name>     moritz-start-<name>.ps1 (performance, framegen, r5, stable, ...)
#    -Tag <text>         Kennung in den Ergebnissen (Standard: Profil und Build-Hash)
#    -Bilder [-Every 5]  mit diag\victory.exe spielen; das Spiel speichert alle 5 s ein Bild
#                        (PNG, halbe Groesse) nach E:\gta6\moritz-local\shots\<zeit>-<tag>.
#                        FPS dieses Laufs nicht mit normalen Laeufen vergleichen.
param(
    [switch]$Record,
    [string]$Recording,
    [string]$Save,
    [string]$Profile = 'performance',
    [int]$Runs = 1,
    [string]$Tag,
    [switch]$Bilder,
    [double]$Every = 5,
    # Bilder erst ab dem Sync-Punkt der Aufnahme (z.B. Zelle nach der ersten Cutscene) ...
    [switch]$AfterSync,
    # ... und nur so lange (Sekunden, 0 = bis zum Ende).
    [int]$ForSeconds = 0,
    # Weitere Schalter fuer das Spiel, "NAME=WERT;NAME2=WERT2" (je --set NAME=WERT), fuer A/B-Laeufe.
    [string[]]$Set = @()
)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$start = Join-Path $here "moritz-start-$Profile.ps1"
$inputTool = Join-Path $here 'moritz-input.ps1'
$saveTool = Join-Path $here 'moritz-save.ps1'
if (-not (Test-Path $start)) { throw "kein Startskript $start" }

function Wait-GameClosed([int]$Minutes = 5) {
    $until = (Get-Date).AddMinutes($Minutes)
    while (Get-Process victory -ErrorAction SilentlyContinue) {
        if ((Get-Date) -gt $until) { throw 'victory.exe laeuft noch: bitte schliessen' }
        Start-Sleep -Seconds 2
    }
}

# Mauszeiger vor jedem Lauf in die Bildschirmmitte, damit alle Laeufe gleich anfangen.
function Set-CursorCenter {
    Add-Type -AssemblyName System.Windows.Forms
    $s = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(($s.X + [int]($s.Width / 2)), ($s.Y + [int]($s.Height / 2)))
}
function Start-Game([string[]]$Extra = @()) {
    # Schalter nur per --set: play.rs raeumt geerbte VICTORY_*-Variablen vor dem Start ab.
    # Mehrere Schalter mit ";" trennen: -Set 'A=1;B=x,y' (Kommas bleiben im Wert, z. B. VICTORY_LEAVE_OUT).
    $more = @(); foreach ($s in @(@($Set) -split ';') + @($Extra)) { if ($s -and $s.Trim()) { $more += @('--set', $s.Trim()) } }
    Start-Process powershell -ArgumentList (@('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $start) + $more) -WorkingDirectory $here | Out-Null
}

$exe = Join-Path $here 'victory.exe'
$diag = Join-Path $here 'diag\victory.exe'  # gleicher Prozessname wie das normale Spiel
if ($Bilder) {
    if (-not (Test-Path $diag)) { throw "fuer -Bilder fehlt $diag (Diagnose-Build: cargo build --locked --profile diag -p victory --features diagnostics)" }
    $exe = $diag
}
$build = if (Test-Path $exe) { (Get-FileHash $exe -Algorithm SHA256).Hash.Substring(0, 8) } else { '?' }
if (-not $Tag) { $Tag = "$Profile build $build" }

if ($Record) {
    if (-not $Save) { throw '-Record braucht -Save <schnappschuss> (siehe .\moritz-save.ps1 -List)' }
    Wait-GameClosed 1
    & $saveTool -Restore $Save
    Start-Game
    Write-Host "Spiel startet ($Profile). Die Aufnahme beginnt, sobald das Spielfenster vorne ist." -ForegroundColor Cyan
    Write-Host 'F8 = Sync-Punkt (Titelmenue da / Szene geladen), F9 = Aufnahme stoppen.' -ForegroundColor Cyan
    & powershell -NoProfile -ExecutionPolicy Bypass -File $inputTool -Auto -Once -SaveName $Save
    return
}

if (-not $Recording) {
    $Recording = Get-ChildItem (Join-Path $here 'inputs\rec-*.txt') -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1 -ExpandProperty FullName
    if (-not $Recording) { throw 'noch keine Aufnahme: erst mit -Record aufnehmen' }
}
$Recording = (Resolve-Path $Recording).Path
if (-not $Save) {
    $line = Get-Content $Recording -TotalCount 5 | Where-Object { $_ -like '# save=*' } | Select-Object -First 1
    if ($line) { $Save = $line.Substring(7).Trim() }
}
Write-Host "Aufnahme: $Recording" -ForegroundColor Cyan
Write-Host "Spielstand: $(if ($Save) { $Save } else { '(keiner, der aktuelle bleibt)' }), Profil: $Profile, Build: $build, Laeufe: $Runs" -ForegroundColor Cyan

for ($i = 1; $i -le $Runs; $i++) {
    Write-Host "=== Lauf $i von $Runs ===" -ForegroundColor Green
    Wait-GameClosed 5
    if ($Save) { & $saveTool -Restore $Save }
    $asker = $null; $capture = @()
    if ($Bilder) {
        # Bilder macht das Spiel selbst (Diagnose-Build, VICTORY_CAPTURE): alle $Every s eine
        # Anfrage-Datei, das naechste Bild landet als PNG im Ordner. Lokal, nie committen (Regel 1).
        $shotDir = Join-Path 'E:\gta6\moritz-local\shots' ((Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + (($Tag + " lauf$i") -replace '[^\w.-]', '_'))
        New-Item -ItemType Directory -Force $shotDir | Out-Null
        $env:MORITZ_VICTORY = $diag
        $capture = @("VICTORY_CAPTURE=$shotDir", 'VICTORY_CAPTURE_ON_REQUEST=1')
        $mark = Join-Path $shotDir 'sync.mark'
        if ($AfterSync) { $env:MORITZ_SYNC_MARK = $mark }
        $asker = Start-Job -ArgumentList $shotDir, $Every, [bool]$AfterSync, $ForSeconds, $mark -ScriptBlock {
            param($dir, $every, $afterSync, $forSeconds, $mark)
            $until = (Get-Date).AddMinutes(10)
            while (-not (Get-Process victory -ErrorAction SilentlyContinue)) { if ((Get-Date) -gt $until) { return }; Start-Sleep 2 }
            if ($afterSync) {
                $until = (Get-Date).AddMinutes(20)
                while (-not (Test-Path $mark)) { if ((Get-Date) -gt $until -or -not (Get-Process victory -ErrorAction SilentlyContinue)) { return }; Start-Sleep -Milliseconds 100 }
            }
            $stop = if ($forSeconds -gt 0) { (Get-Date).AddSeconds($forSeconds) } else { [datetime]::MaxValue }
            while ((Get-Process victory -ErrorAction SilentlyContinue) -and (Get-Date) -lt $stop) {
                $f = Join-Path $dir 'next-frame.request'
                if (-not (Test-Path $f)) { Set-Content -LiteralPath $f -Value '' -Encoding ASCII }
                Start-Sleep -Milliseconds ([int]($every * 1000))
            }
        }
        Write-Host "Bilder nach $shotDir (alle $Every s)" -ForegroundColor Cyan
    }
    Set-CursorCenter
    if ($Bilder) { Start-Game $capture } else { Start-Game }
    if ($Bilder) { Remove-Item Env:MORITZ_VICTORY -ErrorAction SilentlyContinue }
    # Waechter: stuerzt das Spiel ab, wartet das Abspielen sonst ewig auf den naechsten Sync-Punkt.
    Set-CursorCenter
    $player = Start-Process powershell -NoNewWindow -PassThru -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $inputTool, '-PlayNow', "`"$Recording`"", '-CloseGame', '-Tag', "`"$Tag, Lauf $i/$Runs`"")
    $null = $player.Handle  # sonst liefert PowerShell 5 keinen ExitCode
    $seen = $false; $goneSince = $null; $crashed = $false
    while (-not $player.HasExited) {
        Start-Sleep -Seconds 2
        if (Get-Process victory -ErrorAction SilentlyContinue) { $seen = $true; $goneSince = $null; continue }
        if (-not $seen) { continue }
        if (-not $goneSince) { $goneSince = Get-Date }
        elseif (((Get-Date) - $goneSince).TotalSeconds -gt 20 -and -not $player.HasExited) {
            $crashed = $true
            Stop-Process -Id $player.Id -Force -ErrorAction SilentlyContinue
            $why = Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = (Get-Date).AddMinutes(-2); Level = 2 } -ErrorAction SilentlyContinue |
                Where-Object { $_.Message -match 'victory\.exe' } | Select-Object -First 1 |
                ForEach-Object { (($_.Message -split "`n") | Where-Object { $_ -match 'Faulting module name|Exception code' } | ForEach-Object { $_.Trim() }) -join ', ' }
            $line = '{0} | {1}, Lauf {2}/{3} | {4} | ABSTURZ, Spiel weg ohne Ergebnis{5}' -f (Get-Date -Format 'yyyy-MM-dd HH:mm'), $Tag, $i, $Runs, (Split-Path $Recording -Leaf), $(if ($why) { " ($why)" } else { '' })
            Add-Content -LiteralPath (Join-Path $here 'inputs\results.txt') -Value $line -Encoding UTF8
            Write-Host $line -ForegroundColor Red
        }
    }
    $code = if ($crashed) { 2 } else { $player.ExitCode }
    Remove-Item Env:MORITZ_SYNC_MARK -ErrorAction SilentlyContinue
    Wait-GameClosed 2
    if ($asker) {
        Stop-Job $asker -ErrorAction SilentlyContinue; Remove-Job $asker -Force -ErrorAction SilentlyContinue
        Remove-Item (Join-Path $shotDir 'next-frame.request') -ErrorAction SilentlyContinue
        Write-Host "$((Get-ChildItem $shotDir -Filter *.png).Count) Bilder in $shotDir"
    }
    if ($code -ne 0) { Write-Host "Lauf $i endete mit Code $code (1 = abgebrochen, F11; 2 = Spiel abgestuerzt)" -ForegroundColor Yellow }
}
Write-Host ''
Write-Host 'Letzte Ergebnisse (inputs\results.txt):' -ForegroundColor Cyan
Get-Content (Join-Path $here 'inputs\results.txt') -Tail $Runs -ErrorAction SilentlyContinue
