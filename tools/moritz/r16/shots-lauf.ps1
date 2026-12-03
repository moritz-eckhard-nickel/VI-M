# shots-lauf.ps1 (lokal, nie committen): Bilder eines ganzen Open-World-Laufs, auch aus dem Haus.
# Wartet auf ein Spielfenster, das NACH dem Start dieses Skripts entstanden ist, und macht dann alle -Every s ein
# Bild (cu.ps1 -Shot), -Count Stueck. Der Lauf beginnt im Haus (Laden + ~40 s), geht dann den Weg nach draussen:
# die ersten Bilder nach dem Menue sind also innen. Fuer den Vergleich "Licht im Haus" (Nachtprotokoll N4/N6).
param([string]$Out, [int]$Count = 30, [int]$Every = 8, [int]$WaitMin = 90)
New-Item -ItemType Directory -Force $Out | Out-Null
$t0 = Get-Date; $cu = Join-Path $PSScriptRoot 'cu.ps1'
while ($true) {
    $p = Get-Process victory -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -and $_.StartTime -gt $t0 } | Select-Object -First 1
    if ($p) { break }
    if (((Get-Date) - $t0).TotalMinutes -gt $WaitMin) { 'kein Spielfenster'; exit 1 }
    Start-Sleep -Seconds 3
}
for ($i = 1; $i -le $Count; $i++) {
    if (-not (Get-Process victory -ErrorAction SilentlyContinue)) { break }
    $f = Join-Path $Out ('{0:D2}.png' -f $i)
    & $cu -Shot $f | Select-Object -Last 1
    Start-Sleep -Seconds $Every
}
