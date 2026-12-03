# moritz-start-framegen.ps1
# Series S, DLSS Performance (Szene 540p, Ausgabe 1920x1080), DLSS Frame Generation 2x ueber den
# MFG Unlocker (RTX 20 hat keine eigene DLSS-FG), Maus und Tastatur, VICTORY_SCREEN_WAIT_MS=0.
# victory.exe aus dem Branch moritz-low-vram (siehe BUILD-INFO.md). Nicht im Spiel getestet.
#
# Ehrlich: Frame Generation verdoppelt nur die gezeigten Bilder, nicht die echten. Unter etwa 30
# echten FPS ruckelt und schmiert es, und sie braucht 1,5 bis 2 GB Grafikspeicher, die sonst
# Texturen bekommen (play.rs: Textur-Platz 80 statt 100 %). Auf einer vollen 8-GB-Karte heisst
# das eher mehr fehlende Texturen. Erst das performance-Profil probieren.
#
# Start ohne ExecutionPolicy-Sperre: moritz-start-framegen.cmd (Doppelklick), oder
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\moritz-start-framegen.ps1
# Weitere Schalter einfach anhaengen, z. B.:
#   moritz-start-framegen.cmd --set VICTORY_WINDOW_GROW=0
# -Preload: Shader auf jeden Fall vorher bauen. -NoPreload: nie.
[CmdletBinding(PositionalBinding = $false)]
param(
    [string]$Game = 'E:\gta6\gta6\game_scarlett_master.exe',
    [switch]$Preload,
    [switch]$NoPreload,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$More = @()
)
$name = 'framegen'
$flags = @('--series-s', '--dlss', 'performance', '--framegen', '2', '--fg-type', 'dlss',
    '--set', 'VICTORY_MFG_UNLOCKER=1', '--set', 'VICTORY_MNK=1', '--set', 'VICTORY_SCREEN_WAIT_MS=0')

$victory = Join-Path $PSScriptRoot 'victory.exe'
if (-not (Test-Path -LiteralPath $victory)) { Write-Host "victory.exe fehlt: $victory" -ForegroundColor Red; exit 1 }
if (-not (Test-Path -LiteralPath $Game)) { Write-Host "Spiel fehlt: $Game" -ForegroundColor Red; exit 1 }
$vhome = if ($env:VICTORY_HOME) { $env:VICTORY_HOME } else { Join-Path $env:LOCALAPPDATA 'victory' }
$file = Join-Path $vhome 'victory-settings.txt'

# Was das F1-Menue gespeichert hat, gewinnt gegen --series-s/--dlss/--framegen (apps/victory/src/play.rs,
# settings). Die Zeilen, die dieses Profil festlegt, kommen deshalb vor dem Start aus der Datei (mit
# Sicherung daneben). Das Menue schreibt spaeter nur, was man dort aendert (host/menu.rs, save).
$conflict = '^\s*VICTORY_MENU_(CONSOLE|DLSS|S_RES|FRAMEGEN|FG_TYPE)\s*='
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

# Erster Start dieses victory.exe mit diesem Profil: Shader vorher bauen. Mit Frame Generation
# macht play das beim ersten Start eines Builds auch von selbst (play.rs, warmup_mark).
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
