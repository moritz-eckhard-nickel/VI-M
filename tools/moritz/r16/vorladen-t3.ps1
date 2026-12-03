# vorladen-t3.ps1 (lokal): Shader und Pipelines der neuen Uebersetzer-Version (R29x / Schnell-Build) einmal vorab
# bauen, in einen EIGENEN Cache-Ordner, damit der Standard-Cache (R27b) nicht mehr geloescht wird.
#   -Exe <victory.exe>   -Sets 'A=1','B=2'
param([string]$Exe = 'E:\gta6\gta6\diag-r29x\victory.exe', [string[]]$Sets = @('VICTORY_TABLE_CBV_SPLIT=1'), [string]$Cache = 'E:\gta6\moritz-local\cache-t3')
$env:MORITZ_VICTORY = $Exe
$env:VICTORY_CACHE_DIR = $Cache
$more = @('--set', "VICTORY_CACHE_DIR=$Cache")
foreach ($s in $Sets) { $more += @('--set', $s) }
$more += '--preload-only'
Set-Location E:\gta6\gta6
"VORLADEN START $(Get-Date -Format HH:mm:ss) $Exe $($Sets -join ' ')"
& powershell -NoProfile -ExecutionPolicy Bypass -File .\moritz-start-r27.ps1 @more
"VORLADEN ENDE $(Get-Date -Format HH:mm:ss) Exit $LASTEXITCODE"
