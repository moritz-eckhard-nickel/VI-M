# threads-cpu.ps1 (lokal): schreibt alle -Every s fuer jeden Thread des Prozesses victory Name und bisherige
# Prozessorzeit (User + Kernel, ms) in eine Datei je Schnappschuss (UTC im Dateinamen). Aus zwei Schnappschuessen im
# Messfenster ergibt die Differenz, welche Thread-Gruppe wie viele Kerne braucht (threads-diff.py). Ohne Profiler,
# kostet praktisch nichts. Wartet zuerst, bis ein Prozess victory da ist.
param([string]$Out, [int]$Every = 20, [int]$Count = 30)
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class ThreadNames {
    [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr h, out IntPtr text);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
    public static string Of(uint id) {
        IntPtr h = OpenThread(0x0040, false, id); // THREAD_QUERY_INFORMATION (mit LIMITED: Zugriff verweigert)
        if (h == IntPtr.Zero) return "";
        IntPtr text; string name = "";
        if (GetThreadDescription(h, out text) >= 0 && text != IntPtr.Zero) { name = Marshal.PtrToStringUni(text); LocalFree(text); }
        CloseHandle(h);
        return name ?? "";
    }
}
"@
$wait = 0
while (-not (Get-Process victory -ErrorAction SilentlyContinue) -and $wait -lt 600) { Start-Sleep -Seconds 2; $wait += 2 }
for ($i = 0; $i -lt $Count; $i++) {
    $p = Get-Process victory -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -Last 1
    if (-not $p) { Start-Sleep -Seconds 5; continue }
    $stamp = (Get-Date).ToUniversalTime().ToString('HHmmss')
    $lines = foreach ($t in $p.Threads) {
        try { '{0}|{1}|{2:F0}' -f $t.Id, [ThreadNames]::Of([uint32]$t.Id), $t.TotalProcessorTime.TotalMilliseconds } catch { }
    }
    Set-Content -Path (Join-Path $Out "$stamp-pid$($p.Id).txt") -Value $lines
    Start-Sleep -Seconds $Every
}
