# moritz-save.ps1: Spielstand-Schnappschuesse fuer wiederholbare FPS-Tests.
#
#   .\moritz-save.ps1 -Save prolog-boot     legt den aktuellen Spielstand als "prolog-boot" ab
#   .\moritz-save.ps1 -Restore prolog-boot  legt ihn zurueck (nur bei geschlossenem Spiel)
#   .\moritz-save.ps1 -List
#
# Gesichert werden die Ordner saves und storage (Einstellungen) des Titels unter
# %LOCALAPPDATA%\victory\data\7952987A. Die Schnappschuesse liegen unter
# E:\gta6\moritz-local\saves, ausserhalb jedes Repos. Vor jedem Restore wird der
# aktuelle Stand als _vorher-<zeit> gesichert, damit nichts verloren geht.
param([string]$Save, [string]$Restore, [switch]$List)
$ErrorActionPreference = 'Stop'
$data = Join-Path $env:LOCALAPPDATA 'victory\data\7952987A'
$store = 'E:\gta6\moritz-local\saves'
New-Item -ItemType Directory -Force $store | Out-Null

function Copy-State([string]$from, [string]$to) {
    New-Item -ItemType Directory -Force $to | Out-Null
    foreach ($d in 'saves', 'storage') {
        if (Test-Path (Join-Path $from $d)) { Copy-Item (Join-Path $from $d) $to -Recurse -Force }
    }
}

if ($List) {
    Get-ChildItem $store -Directory | Sort-Object LastWriteTime | ForEach-Object { '{0,-30} {1}' -f $_.Name, $_.LastWriteTime }
    return
}
if ($Save) {
    $to = Join-Path $store $Save
    if (Test-Path $to) { Remove-Item $to -Recurse -Force }
    Copy-State $data $to
    "gesichert: $to"
    return
}
if ($Restore) {
    if (Get-Process victory -ErrorAction SilentlyContinue) { throw 'Das Spiel laeuft noch: erst schliessen (es wuerde den Stand beim naechsten Autosave ueberschreiben).' }
    $from = Join-Path $store $Restore
    if (-not (Test-Path $from)) { throw "kein Schnappschuss $Restore (siehe -List)" }
    Copy-State $data (Join-Path $store ('_vorher-' + (Get-Date -Format 'yyyyMMdd-HHmmss')))
    foreach ($d in 'saves', 'storage') {
        $target = Join-Path $data $d
        if (Test-Path (Join-Path $from $d)) {
            if (Test-Path $target) { Remove-Item $target -Recurse -Force }
            Copy-Item (Join-Path $from $d) $data -Recurse -Force
        }
    }
    "zurueckgelegt: $Restore"
    return
}
Get-Help $MyInvocation.MyCommand.Path
