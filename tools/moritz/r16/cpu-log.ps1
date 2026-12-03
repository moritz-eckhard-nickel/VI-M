# cpu-log.ps1 (lokal): schreibt alle 2 s die Auslastung aller logischen Prozessoren und die Prozessorzeit des
# Prozesses victory (in Kernen, 12.0 = alle 12 logischen voll) mit UTC-Zeit in eine Datei. Zum Abgleich mit dem
# Messfenster der Zeile WERTE (UTC) in results.txt. Kostet praktisch nichts.
param([string]$Out, [int]$Minutes = 60)
$end = (Get-Date).AddMinutes($Minutes)
$last = @{}
$lastT = Get-Date
while ((Get-Date) -lt $end) {
    Start-Sleep -Seconds 2
    $now = Get-Date
    $dt = ($now - $lastT).TotalSeconds
    $lastT = $now
    $total = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime
    $line = $now.ToUniversalTime().ToString('HH:mm:ss') + " gesamt=$total%"
    foreach ($p in Get-Process victory -ErrorAction SilentlyContinue) {
        $cpu = $p.TotalProcessorTime.TotalSeconds
        if ($last.ContainsKey($p.Id)) { $line += (" victory[{0}]={1:N2} Kerne, {2} Threads" -f $p.Id, (($cpu - $last[$p.Id]) / $dt), $p.Threads.Count) }
        $last[$p.Id] = $cpu
    }
    Add-Content -Path $Out -Value $line
}
