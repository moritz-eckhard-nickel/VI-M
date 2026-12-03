# moritz-start-r25c.ps1 (R25c, Moritz Victory Fork): Series S in 720p (DLSS Quality), ohne Frame Generation und fps-Limit.
#   R25b plus das "Bus-Paket". Messung 2026-12-01 22:35 (nvidia-smi dmon neben Moritz' Spielsitzung): Karte 80-99 %
#   "belegt", aber nur 100-117 von 250 W, Speicher-Controller 3-7 %, 4-6,5 GB/s kommen ueber PCIe herein. Die Karte
#   rechnet kaum, sie liest Geometrie aus dem PC-RAM: 3,9 GB "Fenster" auf Titelspeicher liegen dort, auf der Karte
#   nur 649 MB (window_card_mb). Laut Log scheiterten 1,5 GB davon nur an dieser Obergrenze, 2,3 GB am Budget.
#   - VICTORY_CARD_WINDOWS_MB=2048: bis 2 GB Fenster in den VRAM (statt 649 MB).
#   - VICTORY_CARD_WINDOWS_LATE=1: den Platz bekommen die Fenster, die in den meisten Bildern gelesen werden.
#   - VICTORY_MIP_SKIP=2: macht im VRAM den Platz dafuer frei (Menschen, Menue, Ladebildschirm, HUD bleiben voll).
#   Alle drei sind NEU fuer diesen PC und gehoeren zusammen. Wenn es schlechter laeuft oder haengt: moritz-start-r25b.cmd.
#   Einzeln zurueck: --set VICTORY_CARD_WINDOWS_MB=649  /  --set VICTORY_CARD_WINDOWS_LATE=0  /  --set VICTORY_MIP_SKIP=1
#   Screenshots: Taste OE (links neben AE) speichert ein PNG nach %LOCALAPPDATA%\victory\shots. Aus: --noscreenshot oder F1.
#   Sonst wie R25b: 12 Lade-Threads (Audio), RT_SKIP_DEAD=inputs.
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
$name = 'r25c'
$flags = @('--series-s', '--dlss', 'quality', '--set', 'VICTORY_MNK=1', '--set', 'VICTORY_SCREEN_WAIT_MS=0', '--set', 'VICTORY_KEEP_SHOWN=2', '--set', 'VICTORY_THIN_THREADS=8', '--set', 'VICTORY_MIP_SKIP=2', '--set', 'VICTORY_CARD_WINDOWS_MB=2048', '--set', 'VICTORY_CARD_WINDOWS_LATE=1', '--set', 'VICTORY_RT_SKIP_DEAD=inputs', '--set', 'VICTORY_DSTORAGE_WORKERS=12', '--set', 'VICTORY_DSTORAGE_PRIORITY=-1')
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
