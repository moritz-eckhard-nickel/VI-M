# threads-who.ps1 (lokal): wartet auf das Messfenster eines Open-World-Laufs (Marke moritz-measure-*.txt mit einer
# Zeile, neuer als der Spielstart), nimmt dann die Prozessorzeit aller Threads von victory zweimal im Abstand
# -Seconds und schreibt je Thread: Kerne im Fenster, Name, Modul und Offset der Win32-Startadresse. Damit sieht man,
# wem die Threads OHNE Namen gehoeren (Spiel-Image, Treiber nvwgf2umx, D3D12, ntdll-Threadpool ...).
param([string]$Out, [int]$Seconds = 60, [int]$WaitMin = 30)
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class TW {
    [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr h, out IntPtr text);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);
    [DllImport("ntdll.dll")] static extern int NtQueryInformationThread(IntPtr h, int cls, out IntPtr info, int len, IntPtr ret);
    [DllImport("kernel32.dll")] static extern bool QueryThreadCycleTime(IntPtr h, out ulong cycles);
    [DllImport("kernel32.dll")] static extern bool QueryIdleProcessorCycleTime(ref uint len, [Out] ulong[] cycles);
    // Zyklen-genaue Prozessorzeit eines Threads (GetThreadTimes zaehlt nur, wer beim Timer-Tick gerade laeuft:
    // Threads, die MIT dem Tick aufwachen, werden dabei stark ueberschaetzt).
    public static ulong Cycles(uint id) {
        IntPtr h = OpenThread(0x0040, false, id);
        if (h == IntPtr.Zero) return 0;
        ulong c; bool ok = QueryThreadCycleTime(h, out c);
        CloseHandle(h);
        return ok ? c : 0;
    }
    public static ulong IdleCycles() {
        uint len = 64 * 8; ulong[] c = new ulong[64];
        if (!QueryIdleProcessorCycleTime(ref len, c)) return 0;
        ulong sum = 0; for (int i = 0; i < len / 8; i++) sum += c[i];
        return sum;
    }
    public static string Name(uint id) {
        IntPtr h = OpenThread(0x0040, false, id);
        if (h == IntPtr.Zero) return "";
        IntPtr text; string name = "";
        if (GetThreadDescription(h, out text) >= 0 && text != IntPtr.Zero) { name = Marshal.PtrToStringUni(text); LocalFree(text); }
        CloseHandle(h);
        return name ?? "";
    }
    public static long Start(uint id) {
        IntPtr h = OpenThread(0x0040, false, id);
        if (h == IntPtr.Zero) return 0;
        IntPtr at; int st = NtQueryInformationThread(h, 9, out at, IntPtr.Size, IntPtr.Zero); // ThreadQuerySetWin32StartAddress
        CloseHandle(h);
        return st == 0 ? at.ToInt64() : 0;
    }
}
"@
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
Start-Sleep -Seconds 15
$p = Get-Process victory | Sort-Object StartTime | Select-Object -Last 1
$a = @{}; $ak = @{}; foreach ($t in $p.Threads) { try { $a[$t.Id] = $t.TotalProcessorTime.TotalMilliseconds; $ak[$t.Id] = $t.PrivilegedProcessorTime.TotalMilliseconds } catch {} }
$cy0 = @{}; foreach ($t in $p.Threads) { $cy0[$t.Id] = [TW]::Cycles([uint32]$t.Id) }
$idle0 = [TW]::IdleCycles(); $sw0 = [System.Diagnostics.Stopwatch]::StartNew()
$cs0 = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess=$($p.Id)" | ForEach-Object { $cs0[[int]$_.IDThread] = [double]$_.ContextSwitchesPersec }
$ta = Get-Date
Start-Sleep -Seconds $Seconds
$p = Get-Process -Id $p.Id
$dt = ((Get-Date) - $ta).TotalSeconds
$cy1 = @{}; foreach ($t in $p.Threads) { $cy1[$t.Id] = [TW]::Cycles([uint32]$t.Id) }
$idle1 = [TW]::IdleCycles(); $dtc = $sw0.Elapsed.TotalSeconds
# Zyklen pro Sekunde eines Kerns: aus der Registry (MHz des TSC)
$mhz = (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').'~MHz'
$hz = [double]$mhz * 1e6
$idleCores = ($idle1 - $idle0) / $hz / $dtc
$cs1 = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess=$($p.Id)" | ForEach-Object { $cs1[[int]$_.IDThread] = [double]$_.ContextSwitchesPersec }
$mods = $p.Modules | ForEach-Object { [pscustomobject]@{ Name = $_.ModuleName; Base = $_.BaseAddress.ToInt64(); End = $_.BaseAddress.ToInt64() + $_.ModuleMemorySize } }
$rows = foreach ($t in $p.Threads) {
    try {
        $d = $t.TotalProcessorTime.TotalMilliseconds - $(if ($a.ContainsKey($t.Id)) { $a[$t.Id] } else { 0 })
        $start = [TW]::Start([uint32]$t.Id)
        $m = $mods | Where-Object { $start -ge $_.Base -and $start -lt $_.End } | Select-Object -First 1
        $dk = $t.PrivilegedProcessorTime.TotalMilliseconds - $(if ($ak.ContainsKey($t.Id)) { $ak[$t.Id] } else { 0 })
        $sw = $(if ($cs1.ContainsKey($t.Id) -and $cs0.ContainsKey($t.Id)) { ($cs1[$t.Id] - $cs0[$t.Id]) / $dt } else { -1 })
        $cyc = $(if ($cy0.ContainsKey($t.Id) -and $cy1.ContainsKey($t.Id)) { ($cy1[$t.Id] - $cy0[$t.Id]) / $hz / $dtc } else { 0 })
        [pscustomobject]@{ Zyklen = [math]::Round($cyc, 3); Kerne = [math]::Round($d / 1000 / $dt, 3); Kernel = [math]::Round($dk / 1000 / $dt, 3); Wechsel = [math]::Round($sw); Id = $t.Id; Name = [TW]::Name([uint32]$t.Id); Start = $(if ($m) { '{0}+0x{1:x}' -f $m.Name, ($start - $m.Base) } else { '0x{0:x}' -f $start }) }
    } catch {}
}
$head = "IDLE: {0:N2} Kerne im Leerlauf von {1} logischen (zyklengenau, {2:N0} s, TSC {3} MHz); Summe Zyklen des Prozesses {4:N2} Kerne; Summe nach Timer-Ticks {5:N2} Kerne" -f $idleCores, [Environment]::ProcessorCount, $dtc, $mhz, (($rows | Measure-Object Zyklen -Sum).Sum), (($rows | Measure-Object Kerne -Sum).Sum)
@($head) + ($rows | Sort-Object Zyklen -Descending | ForEach-Object { '{0,6:N3} | {1,6} | {2,-26} | {3} | kernel {4:N3} | wechsel/s {5} | zyklen {6:N3}' -f $_.Kerne, $_.Id, $_.Name, $_.Start, $_.Kernel, $_.Wechsel, $_.Zyklen }) | Set-Content -Path $Out -Encoding UTF8
