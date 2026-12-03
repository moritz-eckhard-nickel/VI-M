# build-pause.ps1 (lokal): friert Build-Prozesse (cargo, rustc, link, ...) ein, solange ein
# Open-World-Messfenster laeuft, und taut sie danach wieder auf. Builds duerfen laufen, waehrend
# das Spiel laedt oder Shader baut, aber nie waehrend gemessen wird (Regel: keine Builds in
# FPS-Messlaeufen).
#
# Messfenster = victory.exe laeuft UND eine Marke moritz-measure-*.txt in TEMP, neuer als der
# Spielstart, hat erst eine Zeile (Start; die Endzeile kommt erst nach der Messung).
#   build-pause.ps1 -Command "cargo build ..." -Dir E:\gta6\r24   (startet den Befehl und waltet, bis er endet)
param([string]$Command, [string]$Dir = (Get-Location).Path, [string]$Log, [string]$Priority = "Normal")
$src = @'
using System; using System.Runtime.InteropServices;
public static class Freeze {
  [DllImport("ntdll.dll")] public static extern int NtSuspendProcess(IntPtr h);
  [DllImport("ntdll.dll")] public static extern int NtResumeProcess(IntPtr h);
}
'@
Add-Type -TypeDefinition $src -ErrorAction SilentlyContinue
$names = 'cargo', 'rustc', 'clippy-driver', 'link', 'cl', 'lld-link', 'build-script-build', 'cmake', 'msbuild', 'victory_gpu-*', 'victory_*-*', 'victory-????????????????'

function Test-Measuring {
    $game = Get-Process victory -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1
    if (-not $game) { return $false }
    # Auch in den ersten 150 s nach dem Spielstart einfrieren: da laufen die Menue-Eingaben des Tests, und neben
    # cargo test hat das Spiel sie am 2026-12-02 18:38 verpasst (Lauf hing 10 min im Menue).
    if (((Get-Date) - $game.StartTime).TotalSeconds -lt 150) { return $true }
    $mark = Get-ChildItem $env:TEMP -Filter 'moritz-measure-*.txt' -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -gt $game.StartTime } | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $mark) { return $false }
    return (@(Get-Content $mark.FullName -ErrorAction SilentlyContinue).Count -lt 2)
}

# Einfrieren zaehlt je Prozess mit (NtSuspendProcess schachtelt): jeder Prozess wird genau EINMAL eingefroren und
# beim Auftauen genau einmal fortgesetzt. (Vorher fror jede 2-s-Runde im Messfenster alle erneut ein, das eine
# Auftauen danach reichte nicht: der Build blieb fuer immer stehen. Gefunden am 2026-12-02.)
$script:frozenIds = @{}
function Set-Frozen([bool]$freeze) {
    if ($freeze) {
        foreach ($p in Get-Process -Name $names -ErrorAction SilentlyContinue) {
            if (-not $script:frozenIds.ContainsKey($p.Id)) {
                try { [Freeze]::NtSuspendProcess($p.Handle) | Out-Null; $script:frozenIds[$p.Id] = $true } catch {}
            }
        }
    } else {
        foreach ($id in @($script:frozenIds.Keys)) {
            try { $p = Get-Process -Id $id -ErrorAction Stop; [Freeze]::NtResumeProcess($p.Handle) | Out-Null } catch {}
        }
        $script:frozenIds = @{}
    }
}

$psi = New-Object System.Diagnostics.ProcessStartInfo 'cmd.exe', "/c $Command"
$psi.WorkingDirectory = $Dir; $psi.UseShellExecute = $false
$psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true
$proc = [System.Diagnostics.Process]::Start($psi)
$proc.PriorityClass = $Priority   # BelowNormal verhungerte neben dem Spiel (98 % CPU): 332 s Rechenzeit in 24 min
$outTask = $proc.StandardOutput.ReadToEndAsync(); $errTask = $proc.StandardError.ReadToEndAsync()
$frozen = $false; $pausedS = 0
while (-not $proc.HasExited) {
    $m = Test-Measuring
    if ($m -and -not $frozen) { Set-Frozen $true; $frozen = $true; Write-Host "$(Get-Date -Format HH:mm:ss) Messung: Build eingefroren" }
    elseif ($m -and $frozen) { Set-Frozen $true; $pausedS += 2 }   # spaeter gestartete rustc auch
    elseif (-not $m -and $frozen) { Set-Frozen $false; $frozen = $false; Write-Host "$(Get-Date -Format HH:mm:ss) Messung vorbei: Build laeuft weiter" }
    Start-Sleep -Seconds 2
}
if ($frozen) { Set-Frozen $false }
$out = $outTask.Result + $errTask.Result
if ($Log) { Set-Content -LiteralPath $Log -Value $out -Encoding UTF8 }
($out -split "`n" | Select-Object -Last 15) -join "`n"
"EXIT $($proc.ExitCode) (pausiert ~$pausedS s)"
exit $proc.ExitCode
