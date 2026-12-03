# shots-during.ps1 (lokal): wartet auf den Beginn der Messung eines Open-World-Laufs (neue Marke
# moritz-measure-*.txt in TEMP) und macht dann alle -Every s ein Bild des Spielfensters (cu.ps1 -Shot).
param([string]$Out, [int]$Count = 10, [int]$Every = 12, [int]$WaitMin = 60)
New-Item -ItemType Directory -Force $Out | Out-Null
$t0 = Get-Date; $cu = Join-Path $PSScriptRoot 'cu.ps1'
while ($true) {
    $m = Get-ChildItem $env:TEMP -Filter 'moritz-measure-*.txt' -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $t0 }
    if ($m) { break }
    if (((Get-Date) - $t0).TotalMinutes -gt $WaitMin) { 'keine Messung begonnen'; exit 1 }
    Start-Sleep -Seconds 2
}
Start-Sleep -Seconds 3
for ($i = 1; $i -le $Count; $i++) {
    $f = Join-Path $Out ('{0:D2}.png' -f $i)
    & $cu -Shot $f | Select-Object -Last 1
    Start-Sleep -Seconds $Every
}
