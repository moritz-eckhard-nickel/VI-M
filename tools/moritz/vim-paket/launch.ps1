# VI-M (local fork: larp plus the pieces of VIctory-NVIDIA-M). The launcher of the larp package, with
# the switches of VI-M below. See README-VI-M.txt beside the .cmd files.
#
# Starts the game with the program in this folder, in its window, and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both hand on
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt; when that is missing or names no game (the first
# start), a window asks for the folder and the answer is written there (-AskGame, spielordner.cmd:
# asks again). The frame-rate cap and the stream budget are read from options.ini at each launch.
# The shader cache, the game's saves and settings, and the logs stay in the package's folder too:
# cache\, data\, logs\. Every run writes a log of its own, named by its start and the console:
# logs\play-2026-12-06_15-30-00-series-s.log. None is removed here.
param([switch]$Intro, [switch]$SeriesS, [switch]$AskGame)
$ErrorActionPreference = 'Stop'
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin

# The first line of a text file, or '' when there is none.
function First-Line([string]$file) {
    if (-not (Test-Path -LiteralPath $file)) { return '' }
    $line = Get-Content -LiteralPath $file -TotalCount 1
    if ($null -eq $line) { return '' }
    return ([string]$line).Trim().Trim('"')
}
function Has-Game([string]$dir) {
    return [bool]$dir -and (Test-Path -LiteralPath (Join-Path $dir 'game_scarlett_master.exe'))
}
# Asks for the game's folder until one with the game in it is named: a folder window, or a line in
# this window where none can be shown. Returns '' when the player gives up.
function Ask-Game([string]$start) {
    $what = 'Ordner des Spiels waehlen (der mit game_scarlett_master.exe)'
    while ($true) {
        $dir = ''
        try {
            Add-Type -AssemblyName System.Windows.Forms
            $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
            $dialog.Description = $what
            $dialog.ShowNewFolderButton = $false
            if ($start -and (Test-Path -LiteralPath $start)) { $dialog.SelectedPath = $start }
            if ($dialog.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) { return '' }
            $dir = $dialog.SelectedPath
        } catch {
            $dir = (Read-Host "$what, leer = abbrechen").Trim().Trim('"')
            if (-not $dir) { return '' }
        }
        if (Has-Game $dir) { return (Resolve-Path -LiteralPath $dir).Path }
        Write-Host "In $dir liegt keine game_scarlett_master.exe. Bitte noch einmal."
        $start = $dir
    }
}

$gameFile = Join-Path $here 'game-dir.txt'
$gameDir = First-Line $gameFile
if ($AskGame -or -not (Has-Game $gameDir)) {
    if (-not $AskGame) { Write-Host 'Erster Start: wo liegt das Spiel? Es geht ein Fenster zur Ordnerwahl auf.' }
    # What paket.ps1 found in the larp package, as the folder the window opens at.
    $hint = if (Has-Game $gameDir) { $gameDir } else { First-Line (Join-Path $here 'game-dir-vorschlag.txt') }
    $gameDir = Ask-Game $hint
    if (-not $gameDir) { throw 'kein Spielordner gewaehlt' }
    $gameDir | Set-Content -Encoding utf8 -LiteralPath $gameFile
    Write-Host "Spielordner: $gameDir (steht jetzt in game-dir.txt)"
}
$title = Join-Path $gameDir 'game_scarlett_master.exe'

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = '60'; stream_budget = 'default' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
# VI-M 16: 15, 20 and 25 as well (larp PR #3731): 20 holds frames evenly at 50 ms.
if ($opt['frame_rate'] -notin '15', '20', '25', '30', '40', '60') {
    throw "${ini}: frame_rate is 15, 20, 25, 30, 40 or 60, not $($opt['frame_rate'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}

# Only these switches: none taken over from the shell this is started in.
Get-ChildItem env:LARP_* | ForEach-Object { Remove-Item "env:$($_.Name)" }
$env:LARP_CACHE_DIR = Join-Path $here 'cache'
$env:LARP_DATA_DIR = Join-Path $here 'data'
$env:LARP_FRAME_RATE = $opt['frame_rate']
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_DS_TRIGGERS = '1'
$env:LARP_TRAINER = '1'
# Button symbols: not set here, so the menu's choice (F1 > prompts) counts. Left at auto, VI-M shows
# PlayStation symbols for a DualShock/DualSense and when no pad is on at the start, Xbox ones for an
# Xbox pad. To force one: 'playstation', 'xbox' or 'keys'.
# $env:LARP_PROMPTS = 'playstation'

# The game's loading threads (DirectStorage, one per logical processor) run just below the
# game's own threads: sound and pipeline compiles are not starved while the world streams in
# (the VIctory fork's sound stopped crackling with this). '0' = as larp has it.
$env:LARP_DSTORAGE_PRIORITY = '-1'

# --- VI-M 2: what is on without a line here (the value in brackets turns it off) ------------------
#   a draw no longer waits seconds for a pipeline that is still being made: once the game has been
#   in play for 90 s, such a draw is left out until the pipeline is there (20 s at most), so things
#   may show a moment late in place of a frozen picture                  (LARP_PIPELINE_WAIT_MS=0)
#   the thread compiling a pipeline a draw asks for runs above the game's threads, and two threads
#   are kept for such pipelines alone                (LARP_PIPELINE_ASKED_PRIORITY=below, ..._WORKERS=0)
#   fade-in variants of pipelines are not waited for                         (LARP_QUAD_NO_WAIT=0)
#   pipelines drawn with in earlier runs are made at the menu and kept          (LARP_KEEP_USED=0)
#   pipelines made while the world loads are kept                          (LARP_KEEP_WORLD_LOAD=0)
#   once per NVIDIA driver the menu's hold fills the driver's shader cache  (LARP_PSO_PRECOMPILE=0)
#   sound: Opus streams decoded by libopus, less work on the audio thread    (LARP_OPUS_NATIVE=0)
#   sound: denormal floats flushed to zero as on the console               (LARP_DENORMALS=keep)
#   textures one level lower on a card of 6 GB or less                  (menu F1 > texture detail)
#   streamed-texture budget a third of the card's memory on a card under 10 GB
#                                                        (options.ini: stream_budget = a number)
#   a 'hitch:' line in the run's log for every frame of 400 ms or more          (LARP_HITCH_MS=0)
#
# --- VI-M 3: what is on without a line here (the value in brackets turns it off) ------------------
#   sound threads run in Windows' Pro Audio class, ahead of a processor that is full (LARP_SOUND_THREADS=0)
#   the replaced sun-shadow shader is used on this card again (larp v1.1.12) (LARP_NVIDIA_SHADOW_REPLACE=0)
#   unused texture levels are given back sooner, 128 to 512 MB of them kept       (LARP_KEPT_MIPS_MB=<MB>)
#
# --- VI-M 4: what is on without a line here (the value in brackets turns it off) ------------------
#   console-only processor instructions are rewritten to plain code at load, for Intel processors
#                                                                    (LARP_PATCH_CONSOLE_INSNS=0)
#   Windows evicts render targets and frame buffers from the card last  (LARP_RESIDENCY_PRIORITY=0)
#
# --- VI-M 5: what is on without a line here (the value in brackets turns it off) ------------------
#   the title's file reads go through the Windows file cache            (LARP_FILES_BUFFERED=0)
#   volume textures are read through their copy, not a format cast      (LARP_CAST_VOLUMES=1)
#
# --- VI-M 7 ---------------------------------------------------------------------------------------
# New in larp PR #1611: on a card without resizable BAR (his RTX 2080 Super) the per-draw constants
# would get a second copy in the card's memory, copied up ahead of every list. He is short of CPU,
# not of bus speed, so it stays as it was. To try it: put a # in front of the next line.
$env:LARP_SCRATCH_ON_CARD = '0'
#
# --- VI-M 9: what is on without a line here (the value in brackets turns it off) ------------------
#   the driver's background recompile threads get the lowest priority and one core after the menu
#                                                                    (LARP_D3D_BG=free)
#   the game's Sleep(0) polls park after 32 rounds                   (LARP_SPIN0_PARK=0)
# VI-M 50.2: the driver's background recompiles are off by themselves on NVIDIA (likely cause of the crashes in
# nvwgf2umx.dll; needs Windows' developer mode). On again: set VIM_LARP_D3D12_BACKGROUND=on in a starter.
#
# --- VI-M 10 --------------------------------------------------------------------------------------
# larp v1.2.3 made keeping the pipelines of the world's load opt-in; VI-M keeps them, as before
# ('0' = as larp has it).
$env:LARP_KEEP_WORLD_LOAD = '1'
# Mouse and keyboard: controls.ini in this folder (W/S gas and brake at the wheel, see README).
# On foot the movement keys eased like a thumbstick (for minigames with both sticks; feels softer):
# $env:LARP_SMOOTH_MOVEMENT = '1'
#
# --- VI-M 11 --------------------------------------------------------------------------------------
# The game's button prompts show the keys and mouse buttons of controls.ini (key caps), the mouse
# buttons as pictures from bin\symbole\*.svg (editable; see make-symbole.py there).
# PlayStation symbols again: 'playstation' here and the next line with a # in front.
$env:LARP_PROMPTS = 'keys'
$env:LARP_PROMPT_MOUSE_ICONS = '1'
# VI-M: the window title shows the build's name ("VI-M 12") in place of "larp": the start of
# BUILD.txt in the play folder, up to " (".
$buildTxt = Join-Path (Split-Path $bin -Parent) 'BUILD.txt'
if (-not $env:LARP_WINDOW_NAME -and (Test-Path -LiteralPath $buildTxt)) {
    $first = (Get-Content -LiteralPath $buildTxt -TotalCount 1) -replace ' \(.*$', ''
    if ($first) { $env:LARP_WINDOW_NAME = $first.Trim() }
}
#
# --- VI-M 16 --------------------------------------------------------------------------------------
# The title's command lists are translated on its own thread again, as larp has it. VI-M 14 had them
# on 4 workers (LARP_DEFER_RECORD=worker, larp PR #2766): half a fps more on average, but frames
# came unevenly (one 15 ms, the next 80 ms). Measured 2026-12-09 in the open world: the slowest 1 %
# of frames 85 ms with workers, 60 ms without (1%-lows about 12 -> 16.6 fps). Workers again:
# $env:LARP_DEFER_RECORD = 'worker'; $env:LARP_DEFER_WORKERS = '4'
# A starter may ask for workers through VIM_DEFER_RECORD / VIM_DEFER_WORKERS (VI-M 19exp1, 20exp1:
# worker, 6): LARP_ variables from the shell are cleared above. Otherwise none.
# VI-M 20exp1 (2026-12-10): 6 workers are the default again. Moritz: 'spielt sich so viel besser'
# than none, though the slowest frames are longer (VI-M 16 had taken them out for that). None again:
# set VIM_DEFER_RECORD=0 in a starter, or put '0' here.
$env:LARP_DEFER_RECORD = 'worker'; $env:LARP_DEFER_WORKERS = '6'
if ($env:VIM_DEFER_RECORD) { $env:LARP_DEFER_RECORD = $env:VIM_DEFER_RECORD }
if ($env:VIM_DEFER_WORKERS) { $env:LARP_DEFER_WORKERS = $env:VIM_DEFER_WORKERS }
# VI-M 27 (2026-12-10): Q / E held with the mouse moving drag the left / right stick (VI-M 25exp1,
# Moritz: 'beide gut, einbauen'). Off again: set VIM_LARP_QE_STICKS=0 in a starter.
$env:LARP_QE_STICKS = '1'
# VI-M 48 (2026-12-11, his wish): the game's menus and subtitles in German. The title takes its language
# from the Windows user's locale (en-US on his PC); this tells it de-DE instead, Windows stays as it is.
# Back to the PC's language: set VIM_LARP_GAME_LANGUAGE=system in a starter (or en-US, fr-FR, ...).
$env:LARP_GAME_LANGUAGE = 'de-DE'
# VI-M 50 (2026-12-12, his wish): always the monitor's 1680x1050, whatever the settings file says and
# whichever starter is used. Versions up to VI-M 49 (except 48exp2) do not know that size: they get
# 1920x1080 as before. Another size: set VIM_LARP_RESOLUTION=1920x1080 in a starter.
$exeText = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes((Join-Path $bin 'larp.exe')))
$env:LARP_RESOLUTION = if ($exeText.Contains('1680x1050')) { '1680x1050' } else { '1920x1080' }
$exeText = $null
# VI-M 50.1: the replacement shaders belong to a build. bin\shader-replace stayed the one of 2026-12-08
# through every version that came as an exe alone; a version brings its own as bin\shader-replace.<version>
# now, taken here whichever starter runs (larp.exe is the version whose file is the same).
$exeNow = Get-Item -LiteralPath (Join-Path $bin 'larp.exe')
# (Compared in PowerShell: Windows' own filter takes 'shader-replace.*' for the bare name too.)
foreach ($d in Get-ChildItem -LiteralPath $bin -Directory | Where-Object { $_.Name -like 'shader-replace.?*' }) {
    $own = Join-Path $bin ('larp.exe.' + $d.Name.Substring('shader-replace.'.Length))
    if ((Test-Path -LiteralPath $own) -and (Get-Item -LiteralPath $own).Length -eq $exeNow.Length -and
        (Get-FileHash -LiteralPath $own).Hash -eq (Get-FileHash -LiteralPath $exeNow.FullName).Hash) {
        $env:LARP_SHADER_REPLACE = $d.FullName
    }
}
# Any other switch from a starter: VIM_LARP_<NAME> becomes LARP_<NAME> (set at the end, below).
# --- VI-M 17.1 ------------------------------------------------------------------------------------
# The driver's background recompile threads run free again (VI-M 9 gave them the lowest priority and
# one core). Kept down, they likely hold driver locks while they wait for a core, and the title's
# frame waits behind them. Measured 2026-12-09, 3 pairs, draw-corrected: the slowest 1 % of frames
# 1.3 ms shorter free, the median the same, standing at the house. But driving through the city he
# got 13-15 fps with it (18.5 the evening before at the same draws): taken back the same day. Free:
# $env:LARP_D3D_BG = 'free'
# The hitch meter's processor reading (VI-M 15.1) is off: it cost the slowest 1 % about 3 ms.
# For a hunt after hitches: $env:LARP_HITCH_CPU = '1'. What the slow frames had more of, per thread
# (one line every 30 s, frames of 55 ms or more): $env:LARP_SLOW_FRAMES = '55'
# --- VI-M 18 --------------------------------------------------------------------------------------
# Copies go to the copy queue as soon as half a megabyte waits, not only with the next submission
# (larp PR #4495), so the card waits less for them. Measured 2026-12-09, 5 pairs: about 0.5 fps
# more than VI-M 17, the slowest 1 % the same or a little better. Off: $env:LARP_EARLY_COPIES = '0'
# The force-on-foot mode is Ctrl+F5 now: a plain F5 is the Kerosene trainer's menu key.
# Ray tracing off (larp PR #676): rays miss, no ray-traced shadows or bounce light. Measured: no gain
# on his card, so it stays on. To try:
# $env:LARP_RT = 'off'
# Textures: full detail on an 8 GB card (VI-M 1 to 10: a level down, which blurred what is near),
# and the stream budget in options.ini (3072). A level down again: F1 menu > texture detail.
#
# --- to try, one at a time (remove the # in front) -------------------------------------------------
# Draws are left out from the first second of play on, not only after 90 s:
# $env:LARP_PIPELINE_DROP_AFTER_S = '0'
# Pipelines the game creates while playing are made on the game's own job, not at the first draw:
# $env:LARP_PSO_TITLE_JOBS = '1'
# Also makes the fade-in variant of every pipeline at the menu (longer start, more memory):
# $env:LARP_QUAD_PREWARM = '1'
# More pipelines kept from earlier runs (4096 without this; each thousand is roughly 120 MB of RAM):
# $env:LARP_KEEP_USED_MAX = '8192'
# Sound without the reverb worked out on the processor (less work for it; sounds drier):
# $env:LARP_DSP_REVERB = '0'
# The game's worker threads poll briefly before they sleep (larp PR #1629; 50 to 200, costs CPU):
# $env:LARP_WAIT_SPIN_US = '100'
# The game's own lowest-priority threads (texture streaming among them) one step up:
# $env:LARP_TITLE_PRIORITIES = '1'
# Optional: HDR10 output:
# $env:LARP_HDR = '1'

$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:LARP_CACHE_DIR, $env:LARP_DATA_DIR, $logs | Out-Null
$console = if ($SeriesS) { 'series-s' } else { 'series-x' }
$log = Join-Path $logs "play-$(Get-Date -Format 'yyyy-MM-dd_HH-mm-ss')-$console.log"
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: $($opt['frame_rate']) frames a second, stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
# Until the hold at the menu has once made every pipeline for this driver, it writes this file.
# (It lies in the blob folder of the adapter and driver, one level into cache\pipelines.)
$pipelines = Join-Path $env:LARP_CACHE_DIR 'pipelines'
if (-not ((Test-Path (Join-Path $pipelines 'driver-cache.txt')) -or (Test-Path (Join-Path $pipelines '*\driver-cache.txt')))) {
    Write-Host ''
    Write-Host 'Erster Start mit diesem Treiber: Shader werden uebersetzt und alle Pipelines einmal gebaut.'
    Write-Host 'Das dauert (beim allerersten Mal bis zu einer halben Stunde). Im Menue stehen lassen, bis es weitergeht.'
    Write-Host ''
}
Get-ChildItem env:VIM_LARP_* -ErrorAction SilentlyContinue | ForEach-Object { Set-Item -Path "env:$($_.Name.Substring(4))" -Value $_.Value }
$p = Start-Process -FilePath (Join-Path $bin 'larp.exe') -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
