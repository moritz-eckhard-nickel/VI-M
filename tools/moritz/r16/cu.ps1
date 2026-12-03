# cu.ps1: kleiner Kalibrier-Helfer (lokal, nie committen). Gleiche Eingabe wie moritz-input (SendInput).
#   cu.ps1 -Shot out.png            Bild des Spielfensters (+ Titel ausgeben)
#   cu.ps1 -Do "K 87 17 2000; M 24 0 40; T 13 28"   Folge: K vk scan ms (halten), M dx dy n (n Schritte a 50 ms), T vk scan (tippen), P ms (Pause)
#   -Log datei: haengt jede Aktion als Aufnahmezeilen (relativ, ab Dateiende) an
param([string]$Shot, [string]$Do, [string]$Log, [double]$Scale = 0.5)
$src = @'
using System; using System.Runtime.InteropServices; using System.Threading; using System.Diagnostics; using System.Text;
public static class CU {
  [StructLayout(LayoutKind.Sequential)] public struct MI { public int dx, dy; public uint data, flags, time; public IntPtr extra; }
  [StructLayout(LayoutKind.Sequential)] public struct KI { public ushort vk, scan; public uint flags, time; public IntPtr extra; public int p1, p2; }
  [StructLayout(LayoutKind.Explicit)] public struct IN { [FieldOffset(0)] public uint type; [FieldOffset(8)] public MI mi; [FieldOffset(8)] public KI ki; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, IN[] i, int cb);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  public static void Key(ushort vk, ushort scan, bool down) { IN i = new IN(); i.type = 1; i.ki.vk = vk; i.ki.scan = scan; i.ki.flags = down ? 0u : 2u; SendInput(1, new IN[] { i }, Marshal.SizeOf(typeof(IN))); }
  public static void Move(int dx, int dy) { IN i = new IN(); i.type = 0; i.mi.dx = dx; i.mi.dy = dy; i.mi.flags = 1; SendInput(1, new IN[] { i }, Marshal.SizeOf(typeof(IN))); }
}
'@
Add-Type -TypeDefinition $src -ErrorAction SilentlyContinue
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$p = Get-Process victory -ErrorAction SilentlyContinue | Where-Object MainWindowTitle | Select-Object -First 1
if (-not $p) { 'kein Spielfenster'; exit 1 }
$h = $p.MainWindowHandle
"TITEL: $($p.MainWindowTitle)"
if ($Do) {
    [CU]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 300
    $t = 0; $out = New-Object System.Collections.Generic.List[string]
    if ($Log -and (Test-Path $Log)) { $last = Get-Content $Log | Where-Object { $_ -match '^\d' } | Select-Object -Last 1; if ($last) { $t = [long]($last.Split(' ')[0]) + 300 } }
    foreach ($a in ($Do -split ';')) {
        $f = $a.Trim().Split(' ', [StringSplitOptions]::RemoveEmptyEntries); if (-not $f) { continue }
        switch ($f[0]) {
            'K' { $vk = [uint16]$f[1]; $sc = [uint16]$f[2]; $ms = [int]$f[3]; [CU]::Key($vk, $sc, $true); $out.Add("$t K $vk $sc 0 1"); Start-Sleep -Milliseconds $ms; $t += $ms; [CU]::Key($vk, $sc, $false); $out.Add("$t K $vk $sc 0 0"); $t += 100; Start-Sleep -Milliseconds 100 }
            'H' { $a1 = [uint16]$f[1]; $s1 = [uint16]$f[2]; $a2 = [uint16]$f[3]; $s2 = [uint16]$f[4]; $ms = [int]$f[5]
                  [CU]::Key($a2, $s2, $true); $out.Add("$t K $a2 $s2 0 1"); [CU]::Key($a1, $s1, $true); $out.Add("$t K $a1 $s1 0 1")
                  Start-Sleep -Milliseconds $ms; $t += $ms
                  [CU]::Key($a1, $s1, $false); $out.Add("$t K $a1 $s1 0 0"); [CU]::Key($a2, $s2, $false); $out.Add("$t K $a2 $s2 0 0"); $t += 100; Start-Sleep -Milliseconds 100 }
            'T' { $vk = [uint16]$f[1]; $sc = [uint16]$f[2]; [CU]::Key($vk, $sc, $true); $out.Add("$t K $vk $sc 0 1"); Start-Sleep -Milliseconds 120; $t += 120; [CU]::Key($vk, $sc, $false); $out.Add("$t K $vk $sc 0 0"); $t += 300; Start-Sleep -Milliseconds 300 }
            'M' { $n = [int]$f[3]; for ($i = 0; $i -lt $n; $i++) { [CU]::Move([int]$f[1], [int]$f[2]); $t += 50; $out.Add("$t M $($f[1]) $($f[2])"); Start-Sleep -Milliseconds 50 }; $t += 200; Start-Sleep -Milliseconds 200 }
            'P' { Start-Sleep -Milliseconds ([int]$f[1]); $t += [int]$f[1] }
        }
    }
    if ($Log) { Add-Content -LiteralPath $Log -Value $out }
    Start-Sleep -Milliseconds 700
    $p = Get-Process -Id $p.Id; "TITEL: $($p.MainWindowTitle)"
}
if ($Shot) {
    $r = New-Object CU+RECT; [CU]::GetWindowRect($h, [ref]$r) | Out-Null
    $w = $r.R - $r.L; $hh = $r.B - $r.T
    $bmp = New-Object System.Drawing.Bitmap $w, $hh
    $g = [System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size); $g.Dispose()
    $sw = [int]($w * $Scale); $sh = [int]($hh * $Scale)
    $small = New-Object System.Drawing.Bitmap $bmp, $sw, $sh
    $small.Save($Shot, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose(); $small.Dispose()
    "BILD: $Shot ($w x $hh, Fokus=$([CU]::GetForegroundWindow() -eq $h))"
}
