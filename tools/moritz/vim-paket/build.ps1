# Builds VI-M's larp.exe (release) with what libopus needs: CMake on the path.
#
#   powershell -ExecutionPolicy Bypass -File tools\moritz\vim-paket\build.ps1
#   powershell -ExecutionPolicy Bypass -File tools\moritz\vim-paket\build.ps1 -Test
#
# libopus (the sound decoder, `larp-hle`'s feature `libopus`) is built from its source by CMake.
# CMake is looked for on the path first, then in Python's `cmake` package
# (`python -m pip install --user cmake`). Without CMake: -NoLibopus builds with the Rust decoder.
# -Test runs the workspace's tests in place of the build.
param(
    [switch]$Test,
    [switch]$NoLibopus
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
if (-not $NoLibopus) {
    if (-not (Get-Command cmake -ErrorAction SilentlyContinue)) {
        $dir = & python -c "import cmake; print(cmake.CMAKE_BIN_DIR)" 2>$null
        if ($LASTEXITCODE -ne 0 -or -not $dir -or -not (Test-Path (Join-Path $dir 'cmake.exe'))) {
            throw 'no CMake: python -m pip install --user cmake   (or build with -NoLibopus)'
        }
        $env:PATH = "$dir;$env:PATH"
    }
    # libopus' CMake files ask for a CMake older than 4 allows without this.
    $env:CMAKE_POLICY_VERSION_MINIMUM = '3.5'
}
Push-Location $repo
try {
    if ($Test) {
        $rest = @('test', '--release', '--workspace')
        if ($NoLibopus) { $rest += @('--no-default-features') }
    } else {
        $rest = @('build', '--release', '-p', 'larp')
        if ($NoLibopus) { $rest += @('--no-default-features') }
    }
    & cargo @rest
    if ($LASTEXITCODE -ne 0) { throw "cargo $($rest -join ' ') failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}
