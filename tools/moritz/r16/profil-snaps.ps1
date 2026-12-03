# profil-snaps.ps1 (lokal): legt alle -Every s eine Kopie der kumulativen Profil-Dateien mit Zeitstempel (UTC) ab,
# -Count mal; ohne die grosse Datei der Listen-Uebersetzer, ausser mit -Alle. Aus zwei Schnappschuessen an den
# Raendern des Messfensters (die Zeile WERTE in results.txt nennt das Fenster in UTC) ergibt die Differenz das
# Profil der Spielphase (profil-diff.py).
param([string]$Out, [int]$Every = 40, [int]$Count = 22, [switch]$Alle)
New-Item -ItemType Directory -Force $Out | Out-Null
$logs = Join-Path $env:LOCALAPPDATA 'victory\logs'
for ($i = 0; $i -lt $Count; $i++) {
    $stamp = (Get-Date).ToUniversalTime().ToString('HHmmss')
    Get-ChildItem $logs -Filter 'profile-*.folded' -ErrorAction SilentlyContinue | Where-Object { $Alle -or $_.Name -ne 'profile-victory-list.folded' } | ForEach-Object {
        Copy-Item $_.FullName (Join-Path $Out ("$stamp-" + $_.Name.Substring(8))) -Force
    }
    Start-Sleep -Seconds $Every
}
