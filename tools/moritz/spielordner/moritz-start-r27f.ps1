# moritz-start-r27f.ps1 (R27f, Moritz Victory Fork): wie r27, aber zwei Programme werden wieder GEFALTET uebersetzt.
#   Fund der Nacht 2026-12-02: die beiden Shader, die sich nicht uebersetzen lassen und deren Durchgaenge deshalb
#   wegfallen, sind CS_TemporalResolve2_Opaque_FrameStatistics und CS_TemporalResolve1_Alpha (zeitliche Aufloesung
#   des Lichts, Bildstatistik). Beide stehen in der Standardliste VICTORY_WAVE_FOLDED_SKIP (play.rs): "ungefaltet
#   uebersetzen". Auf dieser Karte scheitert genau diese Form ("no wave32 lowering"). Hier sind sie aus der Liste
#   genommen und werden wie die anderen 103 gefaltet. Verdacht: das ist das kaputte Licht im Haus.
#   KEYED-Schalter: der erste Start uebersetzt alle Shader neu (~55 min).
#   VICTORY_RT_SKIP_DEAD=inputs ist raus (Autobench: kein messbarer Unterschied).
# moritz-start-performance.ps1
# Series S, DLSS Performance (Szene 540p, Ausgabe 1920x1080), keine Frame Generation,
# Maus und Tastatur, Bildschirm-Passes warten nicht auf ihre Pipeline (VICTORY_SCREEN_WAIT_MS=0:
# mehr FPS waehrend Shader noch entstehen, dafuer fehlen solange Passes).
# victory.exe aus dem Branch moritz-low-vram (siehe BUILD-INFO.md). Nicht im Spiel getestet.
#
# Start ohne ExecutionPolicy-Sperre: moritz-start-performance.cmd (Doppelklick), oder
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\moritz-start-performance.ps1
# Weitere Schalter einfach anhaengen, z. B.:
#   moritz-start-performance.cmd --set VICTORY_WINDOW_GROW=0
# -Preload: Shader auf jeden Fall vorher bauen. -NoPreload: nie.
[CmdletBinding(PositionalBinding = $false)]
param(
    [string]$Game = 'E:\gta6\gta6\game_scarlett_master.exe',
    [switch]$Preload,
    [switch]$NoPreload,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$More = @()
)
$name = 'r27f'
$flags = @('--series-s', '--dlss', 'quality', '--set', 'VICTORY_MNK=1', '--set', 'VICTORY_SCREEN_WAIT_MS=0', '--set', 'VICTORY_KEEP_SHOWN=2', '--set', 'VICTORY_THIN_THREADS=8', '--set', 'VICTORY_MIP_SKIP=1', '--set', 'VICTORY_WAVE_FOLDED_SKIP=CS_AlphTransmissionPrefilterMip_610a2fad_Wrapped,CS_CollisionRaytraced_2776e795_Wrapped,CS_GenerateShaderBinOffsets_84edd24c_Wrapped,CS_IrradianceCache_IntegrateIrradianceSH_cb05754f_Wrapped,CS_IrradianceCache_ShadeSecondary_185f8341_Wrapped,CS_IrradianceCache_Shade_823aad37_Wrapped,CS_RayPrePass_Opaque_SSR_a80bdf75_Wrapped,CS_RayPrePass_Water_SSR_5f27049d_Wrapped,CS_ScanMip0_bc5bc6d8_Wrapped,CS_ScanMip3_eb67b668_Wrapped,CS_ShadowRenderTiledCascadesAlpha_9945271c_Wrapped,CS_ShadowRenderTiledCascades_9945271c_Wrapped,CS_ShadowRenderTiledMiscAlpha_9945271c_Wrapped,CS_ShadowRenderTiledMiscCB_9945271c_Wrapped,CS_ShadowRenderTiledMisc_9945271c_Wrapped,CS_SortRayTiles_663796eb_Wrapped,CS_Tiling_Generate_Alpha_fe0149af_Wrapped,CS_Tiling_Generate_Water_4daa67a3_Wrapped,CS_TransmissionVolumetrics_Tiled_LocalLights_ff333313_Wrapped,CS_TransmissionVolumetrics_Tiled_ff333313_Wrapped,CS_UpdateParticles_cbe24474_Wrapped,CS_Visibility_7226f52c_Wrapped,ptfx_CS_PreRenderSprite_851f6c83_Wrapped,ptfx_CS_lightAtlas_Sprite_7939318e_Wrapped,ptfx_CS_lightAtlas_Trail_7939318e_Wrapped,CS_TransmissionVolumetricsSubmerged_bbfb2953_Wrapped,CS_Classification_Water_6fdb6e78_Wrapped,CS_Disocclusion_6789256b_Wrapped,CS_MinMax_Int_SinglePlane_Parallel_0c37f5de_Wrapped,CS_MinMax_Float_DualPlane_Parallel_8058dcc9_Wrapped,CS_MinMax_Float_SinglePlane_Parallel_8058dcc9_Wrapped,CS_SceneColorTemporalResolveDualOutputDOFAware_ecd3fb1f_Wrapped,CS_Tiling_Generate_Opaque_fe0149af_Wrapped,CS_VarianceFilterAlpha_b92710bc_Wrapped,CS_ProjDecalReduceClassification_Scalarized_98508564_Wrapped,CS_ShadowRenderTiledMiscHair_9945271c_Wrapped,CS_CalcRasterClassificationListCounts_71bbdf9d_Wrapped,CS_DefragHeap_ComputeRelocations_9e6def81_Wrapped,CS_ScanMip2_4d199c44_Wrapped,CS_ScanMip1_8da49b1b_Wrapped,CS_RayPrePass_Alpha_a80bdf75_Wrapped,CS_Tree_BatchCull_c47eb2b0_Wrapped,CS_Tree_BatchCull_ImposterOnly_c47eb2b0_Wrapped,CS_DrawBatch_678d221c_Wrapped', '--set', 'VICTORY_DSTORAGE_WORKERS=12', '--set', 'VICTORY_DSTORAGE_PRIORITY=-1')
# R23 (wieder AUS, Kombi mit SEND_FREE_FIRST zeigte schwarze Bilder/Magenta, Einzelpruefung laeuft): CARD_STEPS_LEARN=1 + LATE_FILLS=1 (zusammen gemessen): p95 142-145 -> 102-109 ms,
#   laengstes Bild 206-209 -> 160-175 ms, Median 85-88 -> 86-89 ms, fps 12. Weniger Einbrueche.
# R23 (wieder AUS, siehe oben): VICTORY_SEND_FREE_FIRST=1: Open-World-Autotest R23, Median-Bildzeit 87,7/85,8/85,0 -> 84,4/84,0/83,5 ms,
#   fps gleich (12/12/12); keine Fehler gesehen. Aus: --set VICTORY_SEND_FREE_FIRST=0
# R22: VICTORY_THIN_THREADS=8 (sonst 6 = halbe logische Kerne): Open-World-Autotest R22, Median-Bildzeit
# 87.9/82.6/87.4 -> 82.8/82.9/79.8 ms, 10 % 10/11/11 -> 11/11/11; 4 Threads 91-92 ms, 10 Threads 84-87 ms.
# R19: VICTORY_KEEP_SHOWN=2 (#4602): Open-World-Autotest R18b, grauer Platzhalter 220-231 Tsd. -> 121-138 Tsd. mal
# gezeigt (-42 %), fps gleich (12/13/12); im Spiel noch nicht gesehen. Aus: --set VICTORY_KEEP_SHOWN=1
# R18b: wieder der Satz von R17b. Der Satz aus Issue #3199 (WAVE_FOLDED, WATER_LIGHT=0, TEXBACK_SAME,
# TEXTURE_TURN_SPREAD, CLOSE_LEAN=2) und STORE_BESIDE (#4491) lief in R18 mit kaputtem Licht im Haus;
# nur noch einzeln per --set testen, z. B. moritz-start-performance.cmd --set VICTORY_STORE_BESIDE=1

$victory = if ($env:MORITZ_VICTORY) { $env:MORITZ_VICTORY } else { Join-Path $PSScriptRoot 'victory.exe' }  # moritz-autotest -Bilder: victory-diag.exe
if (-not (Test-Path -LiteralPath $victory)) { Write-Host "victory.exe fehlt: $victory" -ForegroundColor Red; exit 1 }
if (-not (Test-Path -LiteralPath $Game)) { Write-Host "Spiel fehlt: $Game" -ForegroundColor Red; exit 1 }
$vhome = if ($env:VICTORY_HOME) { $env:VICTORY_HOME } else { Join-Path $env:LOCALAPPDATA 'victory' }
$file = Join-Path $vhome 'victory-settings.txt'

# Was das F1-Menue gespeichert hat, gewinnt gegen --series-s/--dlss/--framegen (apps/victory/src/play.rs,
# settings). Die Zeilen, die dieses Profil festlegt, kommen deshalb vor dem Start aus der Datei (mit
# Sicherung daneben). Das Menue schreibt spaeter nur, was man dort aendert (host/menu.rs, save).
$conflict = '^\s*VICTORY_MENU_(CONSOLE|DLSS|S_RES|FRAMEGEN)\s*='
if (Test-Path -LiteralPath $file) {
    $lines = @(Get-Content -LiteralPath $file)
    $hits = @($lines | Where-Object { $_ -match $conflict })
    if ($hits.Count -gt 0) {
        $bak = Join-Path $vhome ('victory-settings-moritz-{0:yyyyMMdd-HHmmss}.bak' -f (Get-Date))
        Copy-Item -LiteralPath $file -Destination $bak
        $keep = @($lines | Where-Object { $_ -notmatch $conflict })
        [IO.File]::WriteAllText($file, (($keep -join "`r`n") + "`r`n"), (New-Object Text.UTF8Encoding $false))
        Write-Host "Aus $file genommen (haette dieses Profil ueberstimmt), Sicherung: $bak" -ForegroundColor Yellow
        $hits | ForEach-Object { Write-Host "    $_" -ForegroundColor Yellow }
    }
    $other = @(Get-Content -LiteralPath $file | Where-Object { $_ -match '^\s*VICTORY_[A-Z0-9_]+\s*=' })
    if ($other.Count -gt 0) {
        Write-Host "Weiter gespeichert, gilt auch bei diesem Start:" -ForegroundColor DarkYellow
        $other | ForEach-Object { Write-Host "    $_" -ForegroundColor DarkYellow }
    }
}

# Erster Start dieses victory.exe mit diesem Profil: Shader vorher bauen. Von selbst macht play das
# nur mit Frame Generation (play.rs, warmup_mark), und ein neuer Build uebersetzt alles neu.
$sha = (Get-FileHash -LiteralPath $victory -Algorithm SHA256).Hash.Substring(0, 16)
$mark = Join-Path $vhome "moritz-preloaded\$name-$sha"
$doPreload = $Preload -or (-not $NoPreload -and -not (Test-Path -LiteralPath $mark))
if ($doPreload) {
    $flags += '--preload'
    Write-Host 'Shader werden vor dem Spiel gebaut (einmal pro Build und Profil, dauert; abgebrochen geht es naechstes Mal weiter).' -ForegroundColor Cyan
}

$argv = @('play', $Game) + $flags + $More
Write-Host "Start: `"$victory`" $($argv -join ' ')"
& $victory @argv
$code = $LASTEXITCODE
if ($doPreload) {
    New-Item -ItemType Directory -Force (Split-Path $mark) | Out-Null
    Set-Content -LiteralPath $mark -Value "preload mit $name, $(Get-Date -Format s)" -Encoding ASCII
}
Write-Host "victory.exe beendet, Exit-Code $code. Logs: $(Join-Path $vhome 'logs')"
exit $code
