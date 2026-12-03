# profil-fenster.ps1 (lokal): schneidet aus dem laufenden Sampling-Profil (kumulativ, alle 20 s geschrieben) das
# Messfenster eines Open-World-Laufs heraus. Wartet auf den Beginn der Messung (neue Marke moritz-measure-*.txt in
# TEMP), kopiert die profile-*.folded als Stand A, wartet -Seconds, kopiert Stand B. Die Differenz B - A ist das
# Profil der Spielphase (siehe profil-diff.py).
param([string]$Out, [int]$Seconds = 125, [int]$WaitMin = 60)
New-Item -ItemType Directory -Force $Out | Out-Null
$logs = Join-Path $env:LOCALAPPDATA 'victory\logs'
$t0 = Get-Date
while ($true) {
    $m = Get-ChildItem $env:TEMP -Filter 'moritz-measure-*.txt' -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $t0 }
    if ($m) { break }
    if (((Get-Date) - $t0).TotalMinutes -gt $WaitMin) { 'keine Messung begonnen'; exit 1 }
    Start-Sleep -Seconds 1
}
# Der Profiler schreibt alle 20 s: den naechsten Schreibvorgang abwarten, damit Stand A nach Messbeginn liegt.
Start-Sleep -Seconds 22
New-Item -ItemType Directory -Force (Join-Path $Out 'a'), (Join-Path $Out 'b') | Out-Null
Copy-Item (Join-Path $logs 'profile-*.folded') (Join-Path $Out 'a') -Force
"A: $(Get-Date -Format HH:mm:ss)" | Set-Content (Join-Path $Out 'zeiten.txt')
Start-Sleep -Seconds ($Seconds - 44)
Copy-Item (Join-Path $logs 'profile-*.folded') (Join-Path $Out 'b') -Force
Copy-Item (Join-Path $logs 'profile-top.txt') $Out -Force
"B: $(Get-Date -Format HH:mm:ss)" | Add-Content (Join-Path $Out 'zeiten.txt')
