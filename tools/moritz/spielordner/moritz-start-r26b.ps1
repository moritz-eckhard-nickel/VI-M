# moritz-start-r26b.ps1 (R26b, Moritz Victory Fork): Exe R26, Profil wie r26, aber OHNE VICTORY_CARD_WINDOWS_LATE.
#   R26-Sitzung 2026-12-01 23:35 (nur ~80 s Spiel, dann beendete ein Update der Claude-App das Spiel mit): die Reserve
#   wirkte (Karte 5,4 von 6,8 GB belegt, 1,4 GB frei gehalten), aber es lag wieder KEIN Fenster im VRAM. Die spaete
#   Platzierung (LATE) legt offenbar nichts auf die Karte; warum, ist ungeklaert. Ohne LATE bekommen Fenster ihre
#   Kartenseite beim Anlegen, solange Platz ist, und den haelt die Reserve jetzt frei.
#   Sonst wie r26: RESERVE_MB=1280, CARD_WINDOWS_MB=1280, CARD_WINDOWS_PERCENT=90, MIP_SKIP=2, MIP_FULL_PEOPLE=0,
#   AMBIENT_SPECULAR=1, 12 Lade-Threads, RT_SKIP_DEAD=inputs. Rueckfall: moritz-start-r25b.cmd
#   WICHTIG: per Doppelklick oder ueber den Explorer starten, nicht aus der Claude-App heraus (ein App-Update
#   beendet sonst das Spiel mit).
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
$name = 'r26b'
$flags = @('--series-s', '--dlss', 'quality', '--set', 'VICTORY_MNK=1', '--set', 'VICTORY_SCREEN_WAIT_MS=0', '--set', 'VICTORY_KEEP_SHOWN=2', '--set', 'VICTORY_THIN_THREADS=8', '--set', 'VICTORY_MIP_SKIP=2', '--set', 'VICTORY_MIP_FULL_PEOPLE=0', '--set', 'VICTORY_CARD_WINDOWS_MB=1280', '--set', 'VICTORY_CARD_WINDOWS_RESERVE_MB=1280', '--set', 'VICTORY_CARD_WINDOWS_PERCENT=90', '--set', 'VICTORY_AMBIENT_SPECULAR=1', '--set', 'VICTORY_RT_SKIP_DEAD=inputs', '--set', 'VICTORY_DSTORAGE_WORKERS=12', '--set', 'VICTORY_DSTORAGE_PRIORITY=-1')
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
