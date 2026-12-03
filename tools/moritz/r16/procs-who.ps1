# procs-who.ps1 (lokal): wartet auf das Messfenster eines Open-World-Laufs und schreibt dann, welche PROZESSE in
# -Seconds wie viele Kerne gebraucht haben (alle Prozesse, nicht nur victory). Frage: wer nimmt dem Spiel CPU weg?
param([string]$Out, [int]$Seconds = 40, [int]$WaitMin = 30)
function Test-Measuring {
    $game = Get-Process victory -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -Last 1
    if (-not $game) { return $false }
    $mark = Get-ChildItem $env:TEMP -Filter 'moritz-measure-*.txt' -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -gt $game.StartTime } | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $mark) { return $false }
    return (@(Get-Content $mark.FullName -ErrorAction SilentlyContinue).Count -lt 2)
}
$t0 = Get-Date
while (-not (Test-Measuring)) { if (((Get-Date) - $t0).TotalMinutes -gt $WaitMin) { 'kein Messfenster'; exit 1 }; Start-Sleep -Seconds 2 }
Start-Sleep -Seconds 20
$a = @{}; Get-Process | ForEach-Object { try { $a[$_.Id] = $_.TotalProcessorTime.TotalMilliseconds } catch {} }
$ta = Get-Date
Start-Sleep -Seconds $Seconds
$rows = Get-Process | ForEach-Object { try { if ($a.ContainsKey($_.Id)) { [pscustomobject]@{ Name = $_.ProcessName; Id = $_.Id; Ms = $_.TotalProcessorTime.TotalMilliseconds - $a[$_.Id] } } } catch {} }
$dt = ((Get-Date) - $ta).TotalSeconds
$cmd = @{}; Get-CimInstance Win32_Process | ForEach-Object { $cmd[[int]$_.ProcessId] = $_.CommandLine }
$sum = ($rows | Measure-Object Ms -Sum).Sum
$lines = @("Fenster $([math]::Round($dt)) s; alle sichtbaren Prozesse zusammen $([math]::Round($sum / 1000 / $dt, 2)) Kerne")
$lines += $rows | Sort-Object Ms -Descending | Select-Object -First 30 | ForEach-Object {
    $c = $cmd[$_.Id]; if ($c -and $c.Length -gt 110) { $c = $c.Substring(0, 110) }
    '{0,6:N3} Kerne | {1,-24} | {2,6} | {3}' -f ($_.Ms / 1000 / $dt), $_.Name, $_.Id, $c
}
Set-Content -Path $Out -Value $lines -Encoding UTF8
