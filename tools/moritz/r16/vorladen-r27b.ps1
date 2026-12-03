# vorladen-r27b.ps1 (lokal): baut fuer Moritz' victory.exe (R27b im Spielordner) Shader und Pipelines im
# STANDARD-Cache (%LOCALAPPDATA%\victory\cache) vorab, ohne das Spiel zu starten (--preload-only).
# Kein MORITZ_VICTORY, kein VICTORY_CACHE_DIR: genau der Start, den Moritz mit moritz-start-r27.cmd macht.
Remove-Item Env:MORITZ_VICTORY -ErrorAction SilentlyContinue
Remove-Item Env:VICTORY_CACHE_DIR -ErrorAction SilentlyContinue
Set-Location E:\gta6\gta6
$log = 'E:\gta6\moritz-local\r16\vorladen-r27b.log'
"VORLADEN R27B START $(Get-Date -Format HH:mm:ss)" | Out-File -Encoding utf8 $log
& powershell -NoProfile -ExecutionPolicy Bypass -File .\moritz-start-r27.ps1 --preload-only *>> $log
"VORLADEN R27B ENDE $(Get-Date -Format HH:mm:ss) Exit $LASTEXITCODE" | Out-File -Encoding utf8 -Append $log
