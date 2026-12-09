# Builds the play folder of VI-M from a release build and an existing larp package.
#
#   powershell -ExecutionPolicy Bypass -File tools\moritz\vim-paket\paket.ps1
#
# -To:    the play folder (made if missing). Its saves, settings, cache and logs are never removed.
# -From:  a larp package, for what the build does not make: the D3D12 runtime, the DLSS and FSR
#         libraries and the C++ runtime (bin\D3D12, bin\dlss, bin\fsr, bin\*.dll), and on the first
#         run a copy of its cache and data (saves). The larp package is only read.
# -DataFrom: another play folder whose data (saves, settings) and cache a NEW play folder starts
#         with, in place of the larp package's. Only read. For a second play folder (VI-M-Exp).
# -Label: the name BUILD.txt gives this build.
# -Exe:   another build of larp.exe in place of target\release\larp.exe (VI-M 9: target\release-fat\larp.exe).
# The program (target\release\larp.exe) and the compiled replacement shaders (target\shader-replace)
# come from this repository: build first with tools\moritz\vim-paket\build.ps1.
param(
    [string]$To = 'E:\gta6\VI-M-spiel',
    [string]$From = 'E:\gta6\larp-v1.1.8-windows-nvidia-FULL\Larp',
    [string]$DataFrom = '',
    [string]$Label = 'VI-M 20exp1',
    [string]$Exe = '',
    [switch]$NoCacheCopy
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$exe = if ($Exe) { $Exe } else { Join-Path $repo 'target\release\larp.exe' }
$shaders = Join-Path $repo 'target\shader-replace'
if (-not (Test-Path $exe)) { throw "no $exe : run tools\moritz\vim-paket\build.ps1 first" }
if (-not (Test-Path $shaders)) { throw "no $shaders : run tools\moritz\vim-paket\build.ps1 first" }
if (-not (Test-Path (Join-Path $From 'bin\larp.exe'))) { throw "no larp package at $From" }
if ((Resolve-Path $From).Path -eq (Resolve-Path -LiteralPath $To -ErrorAction SilentlyContinue).Path) {
    throw 'the play folder must not be the larp package itself'
}

$bin = Join-Path $To 'bin'
New-Item -ItemType Directory -Force $bin, (Join-Path $To 'logs') | Out-Null

# The program and its replacement shaders (the folder is replaced whole: a shader that is no
# longer replaced must not stay).
Copy-Item -LiteralPath $exe -Destination (Join-Path $bin 'larp.exe') -Force
$sr = Join-Path $bin 'shader-replace'
if (Test-Path $sr) { Remove-Item -LiteralPath $sr -Recurse -Force }
Copy-Item -LiteralPath $shaders -Destination $sr -Recurse

# What the build does not make, from the larp package.
foreach ($dir in 'D3D12', 'dlss', 'fsr') {
    $src = Join-Path $From "bin\$dir"
    if (Test-Path $src) { Copy-Item -LiteralPath $src -Destination $bin -Recurse -Force }
}
Get-ChildItem -LiteralPath (Join-Path $From 'bin') -Filter '*.dll' | Copy-Item -Destination $bin -Force

# The launcher and its texts, from the repository.
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'launch.ps1') -Destination $bin -Force
# VI-M 11: the mouse pictures of the button prompts, as SVG.
$symbole = Join-Path $bin 'symbole'
New-Item -ItemType Directory -Force $symbole | Out-Null
Copy-Item -Path (Join-Path $PSScriptRoot 'symbole\*.svg'), (Join-Path $PSScriptRoot 'symbole\make-symbole.py') -Destination $symbole -Force
foreach ($f in 'series-s.cmd', 'series-x.cmd', 'spielordner.cmd', 'README-VI-M.txt') {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $f) -Destination $To -Force
}
# Kept when already there: the player's own.
# The larp package's game folder is only the folder the first start's window opens at
# (game-dir-vorschlag.txt): the first start asks where the game is and writes game-dir.txt itself.
foreach ($pair in @(@((Join-Path $PSScriptRoot 'options.ini'), 'options.ini'), @((Join-Path $PSScriptRoot 'controls-vorlage.ini'), 'controls.ini'),
        @((Join-Path $From 'game-dir.txt'), 'game-dir-vorschlag.txt'),
        @((Join-Path $From 'controls.example.ini'), 'controls.example.ini'))) {
    $dst = Join-Path $To $pair[1]
    if (-not (Test-Path $dst) -and (Test-Path $pair[0])) { Copy-Item -LiteralPath $pair[0] -Destination $dst }
}

# First run only: a copy of the saves and settings, and of the cache (translated shaders of the
# parts VI-M did not change, pipeline blobs, unpacked game data), so the first start is shorter.
foreach ($dir in 'data', 'cache') {
    $dst = Join-Path $To $dir
    $src = Join-Path $From $dir
    if ($DataFrom -and (Test-Path (Join-Path $DataFrom $dir))) { $src = Join-Path $DataFrom $dir }
    if ((Test-Path $dst) -or -not (Test-Path $src)) { continue }
    if ($dir -eq 'cache' -and $NoCacheCopy) { continue }
    Write-Host "copying $dir from $src (once) ..."
    Copy-Item -LiteralPath $src -Destination $dst -Recurse
}

# A data folder without settings of its own gets VI-M's: Moritz's own settings of 2026-12-08
# (RTX 3060 12 GB, DLSS balanced, frame generation 2x, cap 30 in options.ini, GI medium, people
# and hair high, no stretching). A folder that has some keeps them.
$titleData = Join-Path $To 'data\7952987A'
New-Item -ItemType Directory -Force $titleData | Out-Null
foreach ($pair in @(@('settings-vorlage.ini', 'settings.ini'), @('menu_style-vorlage.ini', 'menu_style.ini'))) {
    $dst = Join-Path $titleData $pair[1]
    if (-not (Test-Path $dst)) {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $pair[0]) -Destination $dst
        Write-Host "settings: VI-M's template written to $dst"
    }
}

$head = (& git -C $repo rev-parse --short HEAD).Trim()
# larp's main as this state holds it (the newest commit of larp/main that is an ancestor).
$base = (& git -C $repo merge-base HEAD refs/remotes/larp/main)
$base = if ($base) { $base.Trim().Substring(0, 9) } else { 'unknown' }
$dirty = if (& git -C $repo status --porcelain --untracked-files=no) { ' + uncommitted changes' } else { '' }
$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $bin 'larp.exe')).Hash
"$Label (local fork: larp main $base + PRs + VIctory-NVIDIA-M pieces) - commit $head$dirty - built $(Get-Date -Format 'yyyy-MM-dd HH:mm') - bin\larp.exe SHA-256 $hash" |
    Set-Content -LiteralPath (Join-Path $To 'BUILD.txt') -Encoding utf8
Write-Host "play folder: $To"
Get-Content -LiteralPath (Join-Path $To 'BUILD.txt')
