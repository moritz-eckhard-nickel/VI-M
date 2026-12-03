# moritz-start-r25b.ps1 (R25b, Moritz Victory Fork): Series S in 720p (DLSS Quality), ohne Frame Generation und fps-Limit.
#   Gegenueber R25 (Moritz' Playtest 2026-12-01 22:07: Audio-Knackser maximal, mehr weisse Texturen, laeuft schlecht):
#   - VICTORY_DSTORAGE_WORKERS=12 + VICTORY_DSTORAGE_PRIORITY=-1: wie bis R23c. Seit R24 (#4639) waren es nur 3
#     Lade-Threads auf normaler Prioritaet; ueber sie laufen Texturen UND audio.rpf. Verdacht: daher Audio-Aussetzer
#     und langsam nachladende Texturen. Zurueck auf R24-Verhalten: beide --set weglassen geht nur per Skript-Edit.
#   - VICTORY_XMA_PRIORITY ist wieder raus (half nicht).
#   - VICTORY_RT_SKIP_DEAD=inputs (neu in der R25b-Exe): nur die RT-Vorarbeit fuer den BVH-Builder (Skinning, Haar)
#     faellt weg, die Screen-Probes laufen weiter (die hatten in R24b das Shading zerlegt). Aus: --set VICTORY_RT_SKIP_DEAD=0
#   - VICTORY_MIP_SKIP=1 wieder ab 512 px (wie R23c, das sah Moritz nicht): R25 (ab 2048 px) hatte 2,4 GB Texturkopien,
#     "no room, new textures wait" und 295 weisse Wieder-Uploads/min statt 80-177. Menschen, Menue, Ladebildschirm, HUD
#     bleiben voll (VICTORY_MIP_FULL_PEOPLE / VICTORY_MIP_FULL_FLAT).
#   Spiegelungen im Auto/Haus testen: moritz-start-r25b.cmd --set VICTORY_AMBIENT_SPECULAR=1 (F1: REFLECTION ESTIMATE)
#   GPU-Zeit pro Shader messen (kostet fps): moritz-start-r25b.cmd --set VICTORY_CARD_METER_PIPELINES=1
# moritz-start-performance.ps1
# Series S, DLSS Performance (Szene 540p, Ausgabe 1920x1080), keine Frame Generation,
# Maus und Tastatur, Bildschirm-Passes warten nicht auf ihre Pipeline (VICTORY_SCREEN_WAIT_MS=0:
# mehr FPS waehrend Shader noch entstehen, dafuer fehlen solange Passes).
# victory.exe aus dem Branch moritz-low-vram (siehe BUILD-INFO.md). Nicht im Spiel getestet.
#
# Start ohne ExecutionPolicy-Sperre: moritz-start-performance.cmd (Doppelklick), oder
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\moritz-start-performance.ps1
# Weitere Schalter einfach anhaengen, z. B.:
#   moritz-start-performance.cmd --set VICTORY_WINDOW_GROW=0
# -Preload: Shader auf jeden Fall vorher bauen. -NoPreload: nie.
[CmdletBinding(PositionalBinding = $false)]
param(
    [string]$Game = 'E:\gta6\gta6\game_scarlett_master.exe',
    [switch]$Preload,
    [switch]$NoPreload,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$More = @()
)
$name = 'r25b'
$flags = @('--series-s', '--dlss', 'quality', '--set', 'VICTORY_MNK=1', '--set', 'VICTORY_SCREEN_WAIT_MS=0', '--set', 'VICTORY_KEEP_SHOWN=2', '--set', 'VICTORY_THIN_THREADS=8', '--set', 'VICTORY_MIP_SKIP=1', '--set', 'VICTORY_RT_SKIP_DEAD=inputs', '--set', 'VICTORY_DSTORAGE_WORKERS=12', '--set', 'VICTORY_DSTORAGE_PRIORITY=-1')
# R23 (wieder AUS, Kombi mit SEND_FREE_FIRST zeigte schwarze Bilder/Magenta, Einzelpruefung laeuft): CARD_STEPS_LEARN=1 + LATE_FILLS=1 (zusammen gemessen): p95 142-145 -> 102-109 ms,
#   laengstes Bild 206-209 -> 160-175 ms, Median 85-88 -> 86-89 ms, fps 12. Weniger Einbrueche.
# R23 (wieder AUS, siehe oben): VICTORY_SEND_FREE_FIRST=1: Open-World-Autotest R23, Median-Bildzeit 87,7/85,8/85,0 -> 84,4/84,0/83,5 ms,
#   fps gleich (12/12/12); keine Fehler gesehen. Aus: --set VICTORY_SEND_FREE_FIRST=0
# R22: VICTORY_THIN_THREADS=8 (sonst 6 = halbe logische Kerne): Open-World-Autotest R22, Median-Bildzeit
# 87.9/82.6/87.4 -> 82.8/82.9/79.8 ms, 10 % 10/11/11 -> 11/11/11; 4 Threads 91-92 ms, 10 Threads 84-87 ms.
# R19: VICTORY_KEEP_SHOWN=2 (#4602): Open-World-Autotest R18b, grauer Platzhalter 220-231 Tsd. -> 121-138 Tsd. mal
# gezeigt (-42 %), fps gleich (12/13/12); im Spiel noch nicht gesehen. Aus: --set VICTORY_KEEP_SHOWN=1
# R18b: wieder der Satz von R17b. Der Satz aus Issue #3199 (WAVE_FOLDED, WATER_LIGHT=0, TEXBACK_SAME,
# TEXTURE_TURN_SPREAD, CLOSE_LEAN=2) und STORE_BESIDE (#4491) lief in R18 mit kaputtem Licht im Haus;
# nur noch einzeln per --set testen, z. B. moritz-start-performance.cmd --set VICTORY_STORE_BESIDE=1

$victory = if ($env:MORITZ_VICTORY) { $env:MORITZ_VICTORY } else { Join-Path $PSScriptRoot 'victory.exe' }  # moritz-autotest -Bilder: victory-diag.exe
if (-not (Test-Path -LiteralPath $victory)) { Write-Host "victory.exe fehlt: $victory" -ForegroundColor Red; exit 1 }
if (-not (Test-Path -LiteralPath $Game)) { Write-Host "Spiel fehlt: $Game" -ForegroundColor Red; exit 1 }
$vhome = if ($env:VICTORY_HOME) { $env:VICTORY_HOME } else { Join-Path $env:LOCALAPPDATA 'victory' }
$file = Join-Path $vhome 'victory-settings.txt'

# Was das F1-Menue gespeichert hat, gewinnt gegen --series-s/--dlss/--framegen (apps/victory/src/play.rs,
# settings). Die Zeilen, die dieses Profil festlegt, kommen deshalb vor dem Start aus der Datei (mit
# Sicherung daneben). Das Menue schreibt spaeter nur, was man dort aendert (host/menu.rs, save).
$conflict = '^\s*VICTORY_MENU_(CONSOLE|DLSS|S_RES|FRAMEGEN)\s*='
if (Test-Path -LiteralPath $file) {
    $lines = @(Get-Content -LiteralPath $file)
    $hits = @($lines | Where-Object { $_ -match $conflict })
    if ($hits.Count -gt 0) {
        $bak = Join-Path $vhome ('victory-settings-moritz-{0:yyyyMMdd-HHmmss}.bak' -f (Get-Date))
        Copy-Item -LiteralPath $file -Destination $bak
        $keep = @($lines | Where-Object { $_ -notmatch $conflict })
        [IO.File]::WriteAllText($file, (($keep -join "`r`n") + "`r`n"), (New-Object Text.UTF8Encoding $false))
        Write-Host "Aus $file genommen (haette dieses Profil ueberstimmt), Sicherung: $bak" -ForegroundColor Yellow
        $hits | ForEach-Object { Write-Host "    $_" -ForegroundColor Yellow }
    }
    $other = @(Get-Content -LiteralPath $file | Where-Object { $_ -match '^\s*VICTORY_[A-Z0-9_]+\s*=' })
    if ($other.Count -gt 0) {
        Write-Host "Weiter gespeichert, gilt auch bei diesem Start:" -ForegroundColor DarkYellow
        $other | ForEach-Object { Write-Host "    $_" -ForegroundColor DarkYellow }
    }
}

# Erster Start dieses victory.exe mit diesem Profil: Shader vorher bauen. Von selbst macht play das
# nur mit Frame Generation (play.rs, warmup_mark), und ein neuer Build uebersetzt alles neu.
$sha = (Get-FileHash -LiteralPath $victory -Algorithm SHA256).Hash.Substring(0, 16)
$mark = Join-Path $vhome "moritz-preloaded\$name-$sha"
$doPreload = $Preload -or (-not $NoPreload -and -not (Test-Path -LiteralPath $mark))
if ($doPreload) {
    $flags += '--preload'
    Write-Host 'Shader werden vor dem Spiel gebaut (einmal pro Build und Profil, dauert; abgebrochen geht es naechstes Mal weiter).' -ForegroundColor Cyan
}

$argv = @('play', $Game) + $flags + $More
Write-Host "Start: `"$victory`" $($argv -join ' ')"
& $victory @argv
$code = $LASTEXITCODE
if ($doPreload) {
    New-Item -ItemType Directory -Force (Split-Path $mark) | Out-Null
    Set-Content -LiteralPath $mark -Value "preload mit $name, $(Get-Date -Format s)" -Encoding ASCII
}
Write-Host "victory.exe beendet, Exit-Code $code. Logs: $(Join-Path $vhome 'logs')"
exit $code
