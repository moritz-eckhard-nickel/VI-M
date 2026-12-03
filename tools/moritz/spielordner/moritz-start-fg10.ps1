# moritz-start-fg10.ps1 (Wunsch Moritz, 2026-12-01): Frame Generation 2x und echte Bilder auf 10 fps
# begrenzt (VICTORY_FRAME_PACE=100 ms), dazu die Performance-Schalter. Gezeigt werden dann ~20 fps.
# Wartet, bis ein laufendes victory.exe beendet ist, und startet dann.
$running = Get-Process victory -ErrorAction SilentlyContinue
if ($running) {
    Write-Host 'Warte, bis das laufende Spiel beendet ist ...' -ForegroundColor Cyan
    $running | Wait-Process
    Start-Sleep -Seconds 3
}
Write-Host 'Starte: Framegen 2x, Limit 10 echte fps (100 ms)' -ForegroundColor Cyan
& (Join-Path $PSScriptRoot 'moritz-start-framegen.ps1') --set VICTORY_FRAME_PACE=100 --set VICTORY_KEEP_SHOWN=2 --set VICTORY_THIN_THREADS=8 @args
