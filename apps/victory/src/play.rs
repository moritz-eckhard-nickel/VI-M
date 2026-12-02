//! `victory play`, and `victory` started with no command at all (a double
//! click): the title with the settings this fork plays with, so that the
//! program alone, put beside the title's `game_scarlett_master.exe`, is all
//! there is to start. What `scripts\play-nvidia.ps1` does, built in.
//!
//! Nothing is written beside the program or into the title's folder: the
//! settings the F1 menu saves (`victory-settings.txt`), the logs and NVIDIA's
//! files are kept under `%LOCALAPPDATA%\victory`, where the caches and the
//! saves already are.
//!
//! NVIDIA's DLSS and frame generation files are NVIDIA's and are not part of
//! this program. Where they are missing, the first start asks once whether to
//! fetch them from NVIDIA's own GitHub (`victory get-dlss` does it later);
//! without them the title runs with its own upscaling.
//!
//! AMD's FSR 3 frame generation files are AMD's, likewise: on a card without
//! DLSS Frame Generation (or with FSR 3 chosen in F1) the first start asks
//! once whether to fetch them from AMD's own GitHub (`victory get-fsr`).
//!
//! The one thing that goes beside the program: on a PC whose Direct3D 12 runs
//! no shader model 6.6 (Windows 10's own stops at 6.5), Microsoft's newer
//! runtime, `D3D12\D3D12Core.dll` from Microsoft's NuGet package, after asking
//! (`victory get-d3d12`). Windows loads it only from there (main.rs).
//!
//! MFG Unlocker, someone else's mod that unlocks DLSS Frame Generation on RTX
//! 20 and 30 cards, is an option (F1, MFG UNLOCKER; off by default, asked once
//! on such a card): on, it is fetched from its author's GitHub release into
//! `%LOCALAPPDATA%\victory\mfg-unlocker` and loaded by this program at a start
//! with DLSS frame generation on or ready (`victory get-mfg` fetches it by
//! hand). It writes its own logs and settings beside the program.

use std::collections::BTreeMap;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// The title's executable, looked for beside this program.
const GAME: &str = "game_scarlett_master.exe";

/// `scripts\get-nvidia-sdks.ps1`, run by Windows PowerShell.
const FETCH: &str = include_str!("../../../scripts/get-nvidia-sdks.ps1");

/// `scripts\get-amd-fsr.ps1`, run by Windows PowerShell.
const FETCH_FSR: &str = include_str!("../../../scripts/get-amd-fsr.ps1");

/// `scripts\get-d3d12.ps1`, run by Windows PowerShell.
const FETCH_D3D12: &str = include_str!("../../../scripts/get-d3d12.ps1");

/// The two AMD files FSR 3 frame generation loads.
const FSR_FILES: [&str; 2] = ["amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_framegeneration_dx12.dll"];

/// The settings the title is started with (`scripts\play-nvidia.ps1` has
/// the same, with what each is for).
const SETTINGS: &[(&str, &str)] = &[
    // Submission and copy machinery
    ("VICTORY_THIN", "1"),
    ("VICTORY_JOIN_PARTS", "8"),
    ("VICTORY_RELAY", "2"),
    ("VICTORY_RELAY_COPY", "1"),
    ("VICTORY_WIDE_BACK", "1"),
    ("VICTORY_CARD_REHASH_RUNS", "1"),
    ("VICTORY_JOIN_COPIES", "1"),
    ("VICTORY_CARD_STEPS", "2"),
    // Not VICTORY_CARD_AWAKE (a compute job kept running between the submissions): measured in
    // the game it was slower, 17.4 frames a second against 19.0 on an RTX 4070 Ti SUPER, and it
    // held a menu back (#771). `--set VICTORY_CARD_AWAKE=1` turns it on.
    ("VICTORY_CARD_BUFFERS_MIN_KB", "64"),
    ("VICTORY_INDIRECT_WINDOW", "1"),
    ("VICTORY_INDIRECT_BATCH", "2"),
    ("VICTORY_UPLOAD_AHEAD", "1"),
    ("VICTORY_SHOW_AFTER", "1"),
    ("VICTORY_MAP_THREADS", "1"),
    // A frame's texture passes within 8 ms together; helpers woken at each submission's start
    // (foxhound 0.2.0-pre.4, from its PR #13; its launcher sets 8 and 1)
    ("VICTORY_TEXSPK_PASS_MS", "8"),
    ("VICTORY_PASSES_HOT", "1"),
    // The layer's threads a frame waits for, above normal priority (foxhound: cutscene worst second 74.8 -> 63.8 ms)
    ("VICTORY_HELPER_PRIORITY", "1"),
    // Shader writes into big write-combined copies stay on the card
    ("VICTORY_WC_NO_BACK", "1"),
    ("VICTORY_WC_NO_BACK_MIN_KB", "1024"),
    // Those big write-combined buffers get one copy, in card memory the CPU maps (Resizable BAR),
    // instead of a copy in the PC's memory plus one on the card: no send of what changed, no hashes,
    // no compare. Counted with the card copies' limit, so the card holds no more than before; the
    // PC's memory of the second side is saved. As crbns/victory-tapin's launcher sets it (RTX 3070
    // 8 GB). Nothing without Resizable BAR. `--set VICTORY_WC_BAR=0` turns it off.
    ("VICTORY_WC_BAR", "1"),
    // The title's page-mapping copies kept without Windows views
    ("VICTORY_SOFT_VIEWS", "copies"),
    // Textures
    ("VICTORY_TEXTURE_POOL", "1"),
    ("VICTORY_RIPE_BLOCKS", "0"),
    ("VICTORY_TEXTURE_NO_WAIT", "1"),
    ("VICTORY_TEXTURE_CATCHUP", "1"),
    ("VICTORY_TEXTURE_STAGE_MS", "24"),
    // Off again (2026-11-28) while foliage flickers in play: was "auto".
    ("VICTORY_LEVELS_ON_DEMAND", "0"),
    // Off while foliage flickers in the combined build (#1006 with wave 1, 2026-11-28).
    ("VICTORY_PRELUDE_UPLOADS", "1"),
    ("VICTORY_SHOW_NEW_LATER", "1"),
    // Small textures at 4 KiB in the pool. One switch, RTX 2060, Series S:
    // about 10 fps to 13, about 800 MB less on the card (2026-11-28).
    // The device losses that kept this off are where the switch is read.
    // Off again (2026-11-28): with it on, trees flashed in and out in play.
    ("VICTORY_POOL_SMALL", "0"),
    ("VICTORY_TABLED_REREAD", "1"),
    ("VICTORY_QUEUE_HOST_TEXTURES", "0"),
    // Descriptor heaps' records
    ("VICTORY_HEAP_SYNC_FIRST", "1"),
    ("VICTORY_SYNC_IN_PLACE", "1"),
    ("VICTORY_SPANS_QUICK", "1"),
    ("VICTORY_SYNC_FINE", "1"),
    ("VICTORY_HEAP_SYNC_AT_SUBMIT", "1"),
    // Light without the title's ray tracing
    ("VICTORY_AMBIENT", "0.8"),
    ("VICTORY_AMBIENT_AIR", "1"),
    // (VICTORY_AMBIENT_SPECULAR off: its stand-in reflections took garbage colours, whole
    // vehicles green or purple, 2026-11-28; F1 REFLECTION ESTIMATE turns it on)
    // Rays miss every node while the structure builder is off (no garbage
    // light from unbuilt structures: purple/magenta plants)
    ("VICTORY_BVH_MISS", "1"),
    // NaN and infinity in written colours become 0 (no black blobs spread
    // by blur and the temporal upscaler)
    ("VICTORY_NAN_SCRUB", "1"),
    // Submitting thread: a submission prepared while the one before is sent, big card copies
    // compared only where written lately, table entries a list brought up to date left as they
    // are. Together on an RTX 5080, native 1440p: +4-5 fps (30.9/30.1 to 36.4/34.2), frames over
    // 50 ms 29-44 to 2-25 per 1,000.
    ("VICTORY_SUBMIT_SPLIT", "1"),
    ("VICTORY_LAZY_COMPARE_MB", "64"),
    ("VICTORY_LAZY_NARROW", "1"),
    ("VICTORY_TABLE_SAME", "1"),
    // Pixel programs keep the console's early depth test
    ("VICTORY_EARLY_DEPTH", "1"),
    // Ray tests miss inverted boxes, as the console's own software form of the test does: the
    // title's builder writes them, and walking them cost a quarter of the frame rate with ray tracing
    ("VICTORY_BVH_INVERTED_MISS", "1"),
    // The structure builder's memory is coherent only in its programs that ask for it (3 of 52),
    // and its BVH rehydration programs' loops stop at 32 rounds (lanes past a structure's end went
    // round up to 255 times): with ray tracing, frames over 100 ms while the world loads 9-10 in
    // place of 28-47
    ("VICTORY_BVH_COHERENT_GLC", "1"),
    ("VICTORY_SHADER_LOOP_LIMIT_OF", "caa78b8ca62bc3d6:32,28918b7150a7aad5:32"),
    // 默认跳过人脸重定位和热浪过程；启用人脸修复的启动器会只保留热浪跳过。
    // Left out: the face-relocation compute and the heat-haze pass
    ("VICTORY_LEAVE_OUT", "02384a60fda6f2d0,731a39171b568298"),
    // Pipelines the title makes are written down, for `victory warm`
    ("VICTORY_PIPELINE_BOOK", "1"),
    // Memory stack (skornuta): texture slots left unused are given back, old command allocators
    // are taken anew, small buffers share card memory (off since .8; on again 2026-11-28)
    ("VICTORY_SLOT_EVICT", "1"),
    // On (moritz-low-vram, round 18b): upstream #4506 turned the marks off for 5-7 ms of GPU a
    // frame. Without them the sampled eviction (on by the adapter on cards of 8 GB) is off too, and
    // on an RTX 2080 SUPER slot eviction then let go of nothing: in the R18 play test 21,492 of
    // 27,304 idle-looking textures were shown by slots shaders pick by index, the card stayed at
    // 6,679 of 6,928 MB, and new textures and models stayed white or coarse.
    ("VICTORY_SAMPLED_MARKS", "1"),
    ("VICTORY_ALLOCATOR_TRIM", "1"),
    ("VICTORY_BUDGET_PACK", "1"),
    // Off (2026-11-29, moritz-low-vram): with small copies of #2493 on, an RTX 2080 SUPER
    // 8 GB run ended two minutes in with "a host command list did not close" (0x80070057)
    // after 19,294 small copies of which none grew; `--set VICTORY_SMALL_WHEN_FULL=1` again.
    ("VICTORY_SMALL_WHEN_FULL", "0"),
    // Off (moritz-low-vram, round 5): the process memory census walks every region with
    // VirtualQuery every five seconds; gabrielsouza250g/VIctory-NVIDIA c50745df measured
    // 1,360 ms of kernel time a walk on a six-core PC. `--set VICTORY_PROCESS_MEMORY=1`.
    ("VICTORY_PROCESS_MEMORY", "0"),
    // On (round 5): aliased textures keep being rechecked, so faces whose pages are
    // mapped twice are not left black (KingDariusStim/VIctory-NVIDIA 659cb2f6, picked).
    ("VICTORY_RECHECK_ALIASED", "1"),
    // The set the 2026-11-30 native 1440p route benches ran with (route2,
    // DLAA, every run recorded and checked frame by frame): 15.7 fps without
    // it, 17.4-18.4 with it (stack9), dips 12.7-15.7 instead of 8.8-10.
    ("VICTORY_CARD_ALL", "1"),
    ("VICTORY_UAV_FOLD", "1"),
    ("VICTORY_WAIT_SHARE", "1"),
    ("VICTORY_QUIET_WAITS", "1"),
    // Not VICTORY_COMPILE_MEMORY=0 (it was in v2026.11.30.01): without the
    // memory admission the warm-up's 8 processes compile at once on 16 GB PCs
    // (issue 4017 suspect); its gain here was within noise (16.2 vs 15.7 fps).
    ("VICTORY_TEXTURE_SOFT_MB", "3000"),
    ("VICTORY_CARD_CPU_FILE", "1"),
    // Not the #3838 copy-back classes (VICTORY_UNIFIED_BACK with WC_PIECES=2,
    // WC_NO_BACK_PC=1, WC_NO_BACK_MIN_BYTES=1024; on in v2026.11.30.01): shader
    // writes left on the card in write-combined memory pulled faces and hair
    // to a point on every card, Series S and X, RT on and off (#4028 #4055
    // #4012 #4024 #4038 #4058; none on .29.05), the fault the UNIFIED_ALIAS
    // note in shadow.rs describes. Their gain was 1 fps.
    // Compute programs folded today (two console lanes per host lane, doubled registers) that the
    // translator also takes in an exact unfolded form (wave-wide branches, local waves as the
    // allocation idiom, deep skips; `victory translate --validate` passes for every one, 47
    // programs, while the other 103 folded ones stay folded). Measured on an RTX 5070 (Series X,
    // 2560x1440, DLSS balanced): heavy scenes of ~12,700 draws 17-21 fps with the particle light
    // atlases alone (as #3896), 21.4-24.2 with 23 more, the card's wait for them gone; picture
    // checked in play. Two are approximate only in a
    // loop bound (the particle light atlases, read in their code). The foliage culling
    // (CS_Tree_BatchCull, _ImposterOnly, CS_DrawBatch) is among them: watch trees for flicker.
    // Moritz's fork (round 27b): without `CS_TemporalResolve2_Opaque_FrameStatistics_357e0818` and
    // `CS_TemporalResolve1_Alpha_68979fba`, which this list had too. On an RTX 2080 SUPER the unfolded
    // form of those two is refused ("no wave32 lowering for this wave64 program", hashes
    // 71883e40620a567a and 34992f2b65a789a5 in every log since round 21 at the latest) and their
    // dispatches were dropped: the temporal resolves of the light and the frame's statistics did not
    // run at all. Folded as the other 103 they translate (open-world run of 2026-12-02: no shader
    // left untranslated, the advisor's "draws skipped" from about 100 a frame to 1; 90.5 ms a frame
    // in the median of four runs against 88.4 with them dropped).
    ("VICTORY_WAVE_FOLDED_SKIP", "CS_AlphTransmissionPrefilterMip_610a2fad_Wrapped,CS_CollisionRaytraced_2776e795_Wrapped,CS_GenerateShaderBinOffsets_84edd24c_Wrapped,CS_IrradianceCache_IntegrateIrradianceSH_cb05754f_Wrapped,CS_IrradianceCache_ShadeSecondary_185f8341_Wrapped,CS_IrradianceCache_Shade_823aad37_Wrapped,CS_RayPrePass_Opaque_SSR_a80bdf75_Wrapped,CS_RayPrePass_Water_SSR_5f27049d_Wrapped,CS_ScanMip0_bc5bc6d8_Wrapped,CS_ScanMip3_eb67b668_Wrapped,CS_ShadowRenderTiledCascadesAlpha_9945271c_Wrapped,CS_ShadowRenderTiledCascades_9945271c_Wrapped,CS_ShadowRenderTiledMiscAlpha_9945271c_Wrapped,CS_ShadowRenderTiledMiscCB_9945271c_Wrapped,CS_ShadowRenderTiledMisc_9945271c_Wrapped,CS_SortRayTiles_663796eb_Wrapped,CS_Tiling_Generate_Alpha_fe0149af_Wrapped,CS_Tiling_Generate_Water_4daa67a3_Wrapped,CS_TransmissionVolumetrics_Tiled_LocalLights_ff333313_Wrapped,CS_TransmissionVolumetrics_Tiled_ff333313_Wrapped,CS_UpdateParticles_cbe24474_Wrapped,CS_Visibility_7226f52c_Wrapped,ptfx_CS_PreRenderSprite_851f6c83_Wrapped,ptfx_CS_lightAtlas_Sprite_7939318e_Wrapped,ptfx_CS_lightAtlas_Trail_7939318e_Wrapped,CS_TransmissionVolumetricsSubmerged_bbfb2953_Wrapped,CS_Classification_Water_6fdb6e78_Wrapped,CS_Disocclusion_6789256b_Wrapped,CS_MinMax_Int_SinglePlane_Parallel_0c37f5de_Wrapped,CS_MinMax_Float_DualPlane_Parallel_8058dcc9_Wrapped,CS_MinMax_Float_SinglePlane_Parallel_8058dcc9_Wrapped,CS_SceneColorTemporalResolveDualOutputDOFAware_ecd3fb1f_Wrapped,CS_Tiling_Generate_Opaque_fe0149af_Wrapped,CS_VarianceFilterAlpha_b92710bc_Wrapped,CS_ProjDecalReduceClassification_Scalarized_98508564_Wrapped,CS_ShadowRenderTiledMiscHair_9945271c_Wrapped,CS_CalcRasterClassificationListCounts_71bbdf9d_Wrapped,CS_DefragHeap_ComputeRelocations_9e6def81_Wrapped,CS_ScanMip2_4d199c44_Wrapped,CS_ScanMip1_8da49b1b_Wrapped,CS_RayPrePass_Alpha_a80bdf75_Wrapped,CS_Tree_BatchCull_c47eb2b0_Wrapped,CS_Tree_BatchCull_ImposterOnly_c47eb2b0_Wrapped,CS_DrawBatch_678d221c_Wrapped"),
];

/// Settings a start keeps from its surroundings; every other
/// `VICTORY_...` variable is cleared before the settings are put in (a
/// restart from the menu inherits the last run's).
///
/// `VICTORY_HOME` and `VICTORY_ADAPTER` are read again after the clearing:
/// the cache and save folders (`Config::load` in `run`), the restart the F1
/// menu or the warm-up starts (which inherits this environment), and the
/// card the host device is made on. Cleared, the caches and saves went to
/// `%LOCALAPPDATA%` with `VICTORY_HOME` set (#472), and a named card was
/// passed over for the one with the most memory.
const KEPT: &[&str] = &[
    "VICTORY_HOME",
    "VICTORY_ADAPTER",
    "VICTORY_CONFIG",
    "VICTORY_GAME_DIR",
    "VICTORY_CACHE_DIR",
    "VICTORY_DATA_DIR",
    "VICTORY_STREAMLINE_DIR",
    "VICTORY_FIDELITYFX_DIR",
    "VICTORY_LOG",
    "VICTORY_ALLOW_MODDED",
    "VICTORY_MENU_PAD",
    "VICTORY_NATIVE_MOUSE",
    "VICTORY_MOUSE_SENS",
    "VICTORY_MOUSE_INVERT_Y",
    "VICTORY_WHEEL_SENS",
    "VICTORY_WHEEL_SCROLL_INVERT",
    "VICTORY_MAP_DRAG_SENS",
    "VICTORY_MAP_DRAG_INVERT",
    "VICTORY_MENU_MOUSE",
    "VICTORY_VEHICLE_AUTO_CENTER",
    "VICTORY_PROMPTS",
    // The card's budget and the texture queue's line, set by hand: cleared as
    // stale switches, they never reached the layer, and a run that set
    // `VICTORY_VRAM_BUDGET_MB=6000` and `VICTORY_TEXTURE_ROOM_PERCENT=70` in
    // `play-xss.cmd` kept the 90 % default line and grew to 8,546 MB on an
    // 8 GB card (0x8007000E). A settings file or `--more` still overrides
    // these below.
    "VICTORY_VRAM_BUDGET_MB",
    "VICTORY_TEXTURE_ROOM_PERCENT",
    "VICTORY_ROOM_REAL",
    "VICTORY_FACE_HEADROOM_MB",
    "VICTORY_CARD_ROOM_FOR_TARGETS_MB",
    "VICTORY_TEXTURE_BUDGET_MB",
    "VICTORY_TEXTURE_SOFT_MB",
];

/// A `VICTORY_...` variable (in any case, as Windows reads the names) that is not a kept path.
fn stale_switch(name: &str) -> bool {
    name.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("VICTORY_")) && !KEPT.iter().any(|kept| name.eq_ignore_ascii_case(kept))
}

const FG_TYPES: [&str; 4] = ["auto", "dlss", "fsr", "fsr4"];
/// Not a switch: what `settings` turned off for want of DLSS, for `prepare` to say and take out.
const DLSS_NOTE: &str = "VICTORY_MENU_DLSS_NOTE";
/// The default mouse and keyboard bindings, written beside the settings on first use.
pub(crate) const MNK_BINDINGS: &str = include_str!("../../../bindings.ini");

/// Writes the default bindings to `file` if nothing is there, and never over a file that is:
/// the file is made and opened in one step that fails when it exists (`create_new`), and
/// that is taken as done. It was "not a file? then write", two steps: a `bindings.ini` the
/// first could not see (a file the system would not answer for just then, or one made in
/// between by a second start or by the player) was emptied and written over by the second,
/// and the keys the player had set were gone.
fn default_bindings(file: &Path) -> std::io::Result<()> {
    match std::fs::OpenOptions::new().write(true).create_new(true).open(file) {
        Ok(mut new) => new.write_all(MNK_BINDINGS.as_bytes()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

const RESOLUTIONS: [&str; 3] = ["1440", "1080to1440", "4k"];
const DLSS_MODES: [&str; 6] = ["off", "dlaa", "quality", "balanced", "performance", "ultraperformance"];
/// The Series S scene heights the F1 menu offers and the DLSS mode of each: the picture
/// is 1920x1080, the scene that mode's share of it (720: the game's own size, and what
/// it stays at without DLSS: the title's own FidelityFX path from 540 stopped it at the
/// start, 0xc0000094, a division by zero in the title, 2026-11-28).
/// 360 (ultra performance) is also the one size DLSS takes where a driver-side DLSS override
/// at ultra performance answers 640x360 for every mode (an RTX 3060, 2026-11-28).
/// No 1080: with its scene at DLAA's 1920x1080 the Series S title stops during the boot
/// screens (`Mode::on_console`, #707, #710), so DLAA asked on Series S (the DLSS line,
/// `--dlss dlaa`, a 1080 saved before) is 720's quality.
const S_SIZES: [(&str, &str); 4] = [("720", "quality"), ("626", "balanced"), ("540", "performance"), ("360", "ultraperformance")];

#[derive(clap::Args, Clone, Debug)]
pub(crate) struct Play {
    /// The title's executable. Without it: `game_scarlett_master.exe` beside
    /// this program, else in the current folder.
    exe: Option<PathBuf>,
    /// The Series S profile (1280x720 inside: faster, softer).
    #[arg(long)]
    series_s: bool,
    /// 1440: output and scene 2560x1440; 1080to1440: scene 1920x1080
    /// upscaled by the title; 4k: the stock 3840x2160 output.
    #[arg(long, default_value = "1440", value_parser = RESOLUTIONS)]
    res: String,
    /// DLSS in place of the title's upscaling (needs NVIDIA's files); dlaa is
    /// quality on Series S, whose game stops at DLAA's scene size.
    #[arg(long, default_value = "quality", value_parser = DLSS_MODES)]
    dlss: String,
    /// DLSS frame generation on from the start: frames shown for each one
    /// rendered, 2 to 6. Without it, it is off (see `--framegen-ready`).
    #[arg(long, value_parser = clap::value_parser!(u32).range(2..=6))]
    framegen: Option<u32>,
    /// Frame generation made ready but off at the start, so that the F1 menu
    /// switches it while playing. Not by default: ready but off, frames go
    /// through Streamline's swap chain, which held an RTX 5070 Ti's first
    /// playable part at 14 a second (20 without).
    #[arg(long)]
    framegen_ready: bool,
    /// (The default now; still taken.)
    #[arg(long)]
    no_framegen_ready: bool,
    /// The screenshot key off (Moritz's fork: the O-umlaut key saves the picture as a
    /// PNG in the `shots` folder beside the logs, on at every start but for this; F1
    /// switches it while playing).
    #[arg(long = "noscreenshot", alias = "no-screenshot")]
    no_screenshot: bool,
    /// Which frame generation: auto (DLSS frame generation where the card has
    /// it, RTX 40 and later, else AMD FSR 3), dlss, fsr, or experimental fsr4 (2X at most).
    /// FSR 4 can use the SDK's PC FidelityFX upscaler. FSR 3
    /// needs AMD's FidelityFX DLLs (`VICTORY_FIDELITYFX_DIR`, else a
    /// `fidelityfx` folder beside this program) and DLSS on, on either console.
    #[arg(long, default_value = "auto", value_parser = FG_TYPES)]
    fg_type: String,
    /// Frames a second at most (30: the title's own rate; 1000: no cap).
    #[arg(long, default_value_t = 1000, value_parser = clap::value_parser!(u32).range(1..=1000))]
    fps: u32,
    /// Add or override a switch, as often as needed: `--set VICTORY_X=1`.
    #[arg(long = "set", value_name = "NAME=VALUE")]
    more: Vec<String>,
    /// Make every shader before the title starts (`victory preload`, as the
    /// F1 menu's "PRELOAD SHADERS" does): a while, maybe long.
    #[arg(long)]
    pub(crate) preload: bool,
    /// With the preload: every pipeline the title ever created (`preload
    /// --all`, some 84,000 once a run has written them down), not only those
    /// earlier runs drew with. Longer, and nothing is compiled while playing
    /// that a run has seen before. Implies `--preload`.
    #[arg(long)]
    pub(crate) preload_all: bool,
    /// Preload with this start's settings, then stop without starting the
    /// game (a launcher's "make the pipelines" step). Implies `--preload`.
    #[arg(long)]
    pub(crate) preload_only: bool,
}

/// What a preload is, said before it begins.
pub(crate) fn explain_preload() {
    println!();
    println!("Preloading shaders: every shader of the title is translated, then the pipelines the game");
    println!("made in earlier runs are built, and those it needs while loading are stored where it loads");
    println!("them from at the start, so it does not stop to make them while you play.");
    println!("This takes a while, and possibly a long time, depending on your hardware (CPU above all).");
    println!("What is done is kept: stopped (close this window), the next preload goes on from there.");
    println!("A later update of this build, or a new graphics driver, may need a new preload.");
    println!();
}

/// The cache's folders `clear_shaders` deletes: the translated shaders, and the
/// pipelines made of them with what was written down of them (the pipeline
/// book, the library, the warm-up's progress). The translated title (`images`)
/// is left: it is not made of shaders, and making it again takes a while.
const SHADER_FOLDERS: [&str; 2] = ["shaders", "pipelines"];

/// The F1 menu's "CLEAR SHADER CACHE" (`VICTORY_CLEAR_SHADERS=1` at the start
/// it asks for, #496) and `victory clear-shaders`: deletes what the title's
/// shaders were made into so far, so the next start makes them again (as the
/// game goes, or all at once with a preload). Settings, saves and logs are not
/// in the cache and stay; the graphics driver's own copies are in its shader
/// cache, which Windows' Disk Cleanup (DirectX Shader Cache) clears.
pub(crate) fn clear_shaders() -> Result<()> {
    let cfg = victory_core::Config::load()?;
    println!("Clearing the shader cache in {} ...", cfg.cache_dir.display());
    let freed = clear_shaders_in(&cfg.cache_dir)
        .with_context(|| format!("clearing the shader cache in {} (is the game still running?)", cfg.cache_dir.display()))?;
    println!("Shader cache cleared: {:.0} MB freed. Shaders are made again as you play, or all at once with a preload.", freed as f64 / 1e6);
    Ok(())
}

/// The file in the cache that names the translator its shaders were made with.
const TRANSLATOR_MARK: &str = "translator.txt";

/// At a start: a cache whose shaders were made by another translator (an
/// update that changed how shaders are translated, or a cache from before
/// this check) holds nothing this build reads, only disk space; its translated
/// shaders (`shaders/`) and compiled host pipeline artifacts inside `pipelines/`
/// are deleted, while the title's translator-independent pipeline book
/// (`known-pipelines.bin`, `known-shaders.bin`, `early-pipelines.txt`,
/// `slow-pipelines.txt`, `static-samplers.txt`) stays so `preload` can rebuild
/// host pipelines for the new translator. The mark then names this build's
/// translator. A cache from a build with the same translator is kept. Not done
/// for a cache folder the caller named (`VICTORY_CACHE_DIR`: benches and A/B
/// runs share one between builds), nor with `VICTORY_KEEP_OLD_SHADERS=1`.
pub(crate) fn clear_stale_shaders(named_cache: bool) {
    if named_cache || std::env::var_os("VICTORY_KEEP_OLD_SHADERS").is_some_and(|v| v == "1") {
        return;
    }
    let Some(id) = victory_hle::modules::d3d12x::shader_translator_id() else { return };
    let Ok(cfg) = victory_core::Config::load() else { return };
    match clear_stale_in(&cfg.cache_dir, &id) {
        Ok(Some(freed)) => println!(
            "This update translates shaders differently: the old shader cache ({:.0} MB) was deleted; shaders are made again.",
            freed as f64 / 1e6
        ),
        Ok(None) => {}
        Err(e) => println!("The old shader cache was not deleted: {e}. Starting the game."),
    }
}

/// `Some(bytes freed)` when `cache` held translated shaders or host pipeline
/// artifacts of another translator than `id` (or had no mark) and they were
/// deleted; the mark then names `id`.
fn clear_stale_in(cache: &Path, id: &str) -> std::io::Result<Option<u64>> {
    let mark = cache.join(TRANSLATOR_MARK);
    let old = std::fs::read_to_string(&mark).ok();
    if old.as_deref().map(str::trim) == Some(id) {
        return Ok(None);
    }
    let freed = clear_stale_artifacts_in(cache)?;
    std::fs::create_dir_all(cache)?;
    std::fs::write(&mark, id)?;
    Ok(freed)
}

/// Whether a direct entry in `cache/pipelines` is a translator-dependent host
/// build artifact rather than part of the title's recorded pipeline book.
fn is_stale_pipeline_entry(name: &str) -> bool {
    name == "adapters"
        || name == "warm-done.txt"
        || name == "warm-bad.txt"
        || name.starts_with("host-pipelines.")
}

/// Deletes translated shaders (`shaders/`) and compiled host pipeline
/// artifacts in `pipelines/`, keeping the title's translator-independent
/// pipeline book (`known-*.bin`, `early-pipelines.txt`, `slow-pipelines.txt`,
/// `static-samplers.txt`). Returns `Some(bytes freed)` if any stale entry was
/// present and removed.
fn clear_stale_artifacts_in(cache: &Path) -> std::io::Result<Option<u64>> {
    let mut removed = false;
    let mut freed = 0u64;
    let shaders = cache.join("shaders");
    if shaders.is_dir() {
        freed += dir_size(&shaders);
        std::fs::remove_dir_all(&shaders)?;
        removed = true;
    }
    let pipelines = cache.join("pipelines");
    if pipelines.is_dir() {
        for entry in std::fs::read_dir(&pipelines)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if !is_stale_pipeline_entry(name) {
                continue;
            }
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                freed += dir_size(&path);
                std::fs::remove_dir_all(&path)?;
            } else {
                freed += entry.metadata().map_or(0, |m| m.len());
                std::fs::remove_file(&path)?;
            }
            removed = true;
        }
    }
    Ok(removed.then_some(freed))
}

fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map_or(0, |m| m.len()),
            _ => 0,
        })
        .sum()
}

/// Deletes `SHADER_FOLDERS` in `cache` and returns how many bytes their files
/// held. A folder that is not there is not an error.
fn clear_shaders_in(cache: &Path) -> std::io::Result<u64> {
    let mut freed = 0;
    for folder in SHADER_FOLDERS {
        let dir = cache.join(folder);
        if !dir.is_dir() {
            continue;
        }
        let held = dir_size(&dir);
        std::fs::remove_dir_all(&dir)?;
        freed += held;
    }
    Ok(freed)
}

/// Runs `victory preload` over the title's folder with this start's settings
/// (the translations depend on them), then lets the start go on, whatever came of it.
/// `all`: every known pipeline (`--all`). `warmup_mark`: written once the preload ends
/// well (the first start of this victory.exe). `then`: what follows, for the lines said
/// at the end ("Starting the game." or nothing). Whether the preload ended well.
pub(crate) fn preload(exe: &Path, all: bool, warmup_mark: Option<&Path>, then: &str) -> bool {
    let folder = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let began = std::time::Instant::now();
    let done = std::env::current_exe().and_then(|program| {
        let mut command = std::process::Command::new(program);
        command.arg("preload").arg(&folder);
        if all {
            command.arg("--all");
        }
        // Its own lines in this window; the start's log is the title's.
        command.env_remove("VICTORY_LOG_FILE").status()
    });
    finish_preload(done, warmup_mark, began.elapsed().as_secs_f64() / 60.0, then)
}

fn finish_preload(
    done: std::io::Result<std::process::ExitStatus>,
    warmup_mark: Option<&Path>,
    minutes: f64,
    then: &str,
) -> bool {
    match done {
        Ok(s) if s.success() => {
            if let Some(mark) = warmup_mark {
                // The marker records a completed preload. Its presence alone matters.
                let written = mark.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| {
                    std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(mark)
                });
                if let Err(e) = written {
                    println!("Could not record the completed preload ({}): {e}", mark.display());
                }
            }
            println!("Shaders preloaded in {minutes:.1} min.{then}");
            true
        }
        Ok(s) => {
            println!("The preload stopped ({s}) after {minutes:.1} min; what it did is kept.{then}");
            false
        }
        Err(e) => {
            println!("The preload did not start ({e}).{then}");
            false
        }
    }
}

/// `victory preload` started by hand: puts into the environment the settings a
/// start with these options (`victory play`'s defaults) and the F1 menu's saved
/// choices would, where the environment has none of its own, so that what it
/// translates is what a start asks the shader cache for. The cache keys a
/// translation by the switches that shape it (`shader_cache.rs`, `KEYED`), and
/// a start always sets some of them (`VICTORY_BVH_MISS`, `VICTORY_NAN_SCRUB`,
/// `VICTORY_EARLY_DEPTH`...): a preload run by hand without them filled the
/// cache under other keys, and the next start found none of it ("hits=0",
/// 3,951 shaders translated in play after a full preload, 2026-11-29).
/// The launcher's own preload ([`preload`]) runs inside a start, which has set
/// them already (`VICTORY_MENU_FILE` says so): nothing is done then.
pub(crate) fn settings_for_preload(o: &Play) {
    if std::env::var_os("VICTORY_MENU_FILE").is_some() {
        return;
    }
    let here = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let menu = home()
        .ok()
        .map(|home| parse_menu(&std::fs::read_to_string(home.join("victory-settings.txt")).unwrap_or_default()))
        .unwrap_or_default();
    let (s, series_s) = settings(o, &menu, streamline_dir(&here).as_deref());
    let mut set = 0;
    for (k, v) in &s {
        if std::env::var_os(k).is_none() {
            // SAFETY: called before the preload starts any thread of ours.
            unsafe { std::env::set_var(k, v) };
            set += 1;
        }
    }
    println!(
        "Preloading with the settings a start uses ({}, F1's saved choices): {set} switches set, {} kept as given.",
        if series_s { "Series S" } else { "Series X" },
        s.len() - set
    );
}

/// `path` without the verbatim prefix `fs::canonicalize` gives it on Windows:
/// `\\?\C:\x` becomes `C:\x`, and a network share's `\\?\UNC\server\share\x`
/// (or a mapped drive's) becomes `\\server\share\x`.
fn without_verbatim_prefix(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path.to_path_buf();
    };
    match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => PathBuf::from(format!(r"\\{rest}")),
        None => PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text)),
    }
}

/// `%LOCALAPPDATA%\victory`, or the folder `VICTORY_HOME` names.
fn home() -> Result<PathBuf> {
    if let Some(home) = victory_core::config::home_override() {
        return Ok(home);
    }
    let base = std::env::var_os("LOCALAPPDATA").context("no %LOCALAPPDATA% to keep settings and logs in")?;
    Ok(PathBuf::from(base).join("victory"))
}

/// `victory pads`: the pad settings `victory-settings.txt` holds (`VICTORY_PAD_BUTTONS`,
/// `VICTORY_GENERIC_PADS`, `VICTORY_DUALSENSE`) put into the environment, as a start puts them,
/// so it shows what the game will read. One already in the environment is kept.
pub fn pad_settings() {
    let Ok(home) = home() else { return };
    let text = std::fs::read_to_string(home.join("victory-settings.txt")).unwrap_or_default();
    // The last line of a setting wins, as at a start.
    for (k, v) in parse_menu(&text).into_iter().rev() {
        let pads = k.starts_with("VICTORY_PAD_") || k == "VICTORY_GENERIC_PADS" || k == "VICTORY_DUALSENSE";
        if pads && std::env::var_os(&k).is_none() {
            // SAFETY: called before any other thread is started.
            unsafe { std::env::set_var(k, v) };
        }
    }
}

/// Where `victory get-dlss` puts NVIDIA's files.
fn nvidia_home() -> Result<PathBuf> {
    Ok(home()?.join("nvidia-sdk"))
}

fn has_streamline(dir: &Path) -> bool {
    dir.join("sl.interposer.dll").is_file()
}

/// The folder with NVIDIA's files: the one `VICTORY_STREAMLINE_DIR` names,
/// where `get-dlss` puts them, or beside this program (a repository's
/// `nvidia-sdk`, or the files themselves).
fn streamline_dir(here: &Path) -> Option<PathBuf> {
    let named = std::env::var_os("VICTORY_STREAMLINE_DIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    let ours = nvidia_home().ok().map(|d| d.join("Streamline").join("bin").join("x64"));
    let beside = [here.join("nvidia-sdk").join("Streamline").join("bin").join("x64"), here.to_path_buf()];
    named.into_iter().chain(ours).chain(beside).find(|d| has_streamline(d))
}

/// Where `victory get-fsr` puts AMD's files.
fn amd_home() -> Result<PathBuf> {
    Ok(home()?.join("amd-fidelityfx"))
}

fn has_fsr(dir: &Path) -> bool {
    FSR_FILES.iter().all(|f| dir.join(f).is_file())
}

/// The folder with AMD's FSR 3 files: the one `VICTORY_FIDELITYFX_DIR` names,
/// where `get-fsr` puts them, or beside this program (a `fidelityfx` folder,
/// a repository's `amd-sdk`, or the files themselves).
fn fidelityfx_dir(here: &Path) -> Option<PathBuf> {
    let named = std::env::var_os("VICTORY_FIDELITYFX_DIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    let ours = amd_home().ok();
    let beside = [here.join("fidelityfx"), here.join("amd-sdk").join("FidelityFX").join("bin"), here.to_path_buf()];
    named.into_iter().chain(ours).chain(beside).find(|d| has_fsr(d))
}

/// The lines `NAME=value` of the menu's file.
fn parse_menu(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
        .filter(|(k, _)| {
            k.starts_with("VICTORY_") && k.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        })
        .collect()
}

/// The settings of a start and whether it is the Series S profile: the
/// options, what the menu saved over them (`menu`), `--set` over both.
/// `streamline`: the folder with NVIDIA's files, if there is one.
fn settings(o: &Play, menu: &[(String, String)], streamline: Option<&Path>) -> (BTreeMap<String, String>, bool) {
    // `--set` over the file, as the doc comment says: its `VICTORY_MENU_...` entries are
    // choices too (the menu's own saved console, resolution and so on), so they are read
    // here rather than left to the switch loop, where the setters below would overwrite them.
    // The last `--set` entry of `k` the filters take wins, else what the menu saved; a value
    // they would not take is as if absent, masking neither an earlier `--set` of the same
    // key nor the file's choice (the filters below still judge both).
    fn saved<'a>(
        more: &'a [String],
        menu: &'a [(String, String)],
        k: &str,
        takes: impl Fn(&str) -> bool,
    ) -> Option<&'a str> {
        more.iter()
            .rev()
            .filter_map(|m| m.split_once('='))
            .filter(|(n, _)| n.trim() == k)
            .map(|(_, v)| v.trim())
            .find(|v| takes(v))
            .or_else(|| menu.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v.as_str()))
    }
    let series_s = saved(&o.more, menu, "VICTORY_MENU_CONSOLE", |_| true)
        .map_or(o.series_s, |c| c == "series-s");
    let res = saved(&o.more, menu, "VICTORY_MENU_RES", |r| RESOLUTIONS.contains(&r))
        .filter(|r| RESOLUTIONS.contains(r))
        .unwrap_or(&o.res);
    let saved_dlss = saved(&o.more, menu, "VICTORY_MENU_DLSS", |d| DLSS_MODES.contains(&d))
        .filter(|d| DLSS_MODES.contains(d));
    let mut dlss = saved_dlss.unwrap_or(&o.dlss);
    // Series S picture: the scene's size, which with DLSS on is its mode (the menu keeps the
    // two matched); not saved yet, it is the DLSS mode's. DLAA has none (`S_SIZES`): 720.
    let s_res = saved(&o.more, menu, "VICTORY_MENU_S_RES", |r| S_SIZES.iter().any(|(h, _)| *h == r))
        .and_then(|r| S_SIZES.iter().find(|(h, _)| *h == r))
        .or_else(|| S_SIZES.iter().find(|(_, m)| *m == dlss))
        .map_or("720", |(h, _)| *h);
    // Moritz's fork (round 25): a Series S start is never under the game's own 1280x720.
    // Whatever asked for less (a profile's `--dlss performance`, a size or DLSS mode the F1
    // menu saved, which sets the one from the other) starts at 720 with DLSS quality. On his
    // 8 GB card 540 was no faster than 720 (round 23c: 720 came out 1.2 fps ahead, the card is
    // not bound by pixels), only softer, and starts kept coming up at 540 from saved menu
    // lines ("540 ist tabu", 2026-12-01). `VICTORY_S_RES_BELOW_720=1` (`--set`, or a line of
    // the settings file) gives the smaller sizes back.
    let below_720 = saved(&o.more, menu, "VICTORY_S_RES_BELOW_720", |_| true).is_some_and(|v| v == "1");
    let s_res = if series_s && !below_720 { "720" } else { s_res };
    if series_s
        && dlss != "off"
        && let Some((_, mode)) = S_SIZES.iter().find(|(h, _)| *h == s_res)
    {
        dlss = *mode;
    }
    // 0: off; 2 to 6: that many frames shown for each one rendered (1, from an older file: 2).
    let (mut framegen, mut times) = (o.framegen.is_some(), o.framegen.unwrap_or(2));
    if let Some(saved) =
        saved(&o.more, menu, "VICTORY_MENU_FRAMEGEN", |f| f.parse::<u32>().ok().is_some_and(|n| (1..=6).contains(&n)))
    {
        let n = saved.parse::<u32>().ok().filter(|n| (1..=6).contains(n));
        framegen = n.is_some();
        if let Some(n) = n.filter(|n| *n >= 2) {
            times = n;
        }
    }
    let fg_type = saved(&o.more, menu, "VICTORY_MENU_FG_TYPE", |t| FG_TYPES.contains(&t))
        .filter(|t| FG_TYPES.contains(t))
        .unwrap_or(&o.fg_type);
    let pc_fsr = fg_type == "fsr4";
    let fps = saved(&o.more, menu, "VICTORY_MENU_FPS", |f| {
        f.parse::<u32>().ok().is_some_and(|n| (1..=1000).contains(&n))
    })
        .and_then(|f| f.parse::<u32>().ok())
        .filter(|f| (1..=1000).contains(f))
        .unwrap_or(o.fps);

    let mut s: BTreeMap<String, String> = SETTINGS.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    let mut set = |k: &str, v: &str| drop(s.insert(k.to_owned(), v.to_owned()));
    if !series_s {
        match res {
            "1440" => set("VICTORY_NATIVE_1440P", "1"),
            "1080to1440" => set("VICTORY_RENDER_1080P", "1"),
            _ => {}
        }
    }
    let (mut dlss_on, mut framegen_x) = (false, None);
    if pc_fsr {
        set("VICTORY_PC_FSR", "1");
        set("VICTORY_DLSS_MODE", "quality");
    }
    if !pc_fsr && dlss != "off"
        && let Some(dir) = streamline
    {
        dlss_on = true;
        set("VICTORY_DLSS", "1");
        set("VICTORY_DLSS_MODE", dlss);
        set("VICTORY_STREAMLINE_DIR", &dir.to_string_lossy());
        if framegen {
            framegen_x = Some(times);
        } else if o.framegen_ready && !o.no_framegen_ready {
            framegen_x = Some(0); // ready, off
        }
        if let Some(x) = framegen_x {
            set("VICTORY_FRAMEGEN", "1");
            set("VICTORY_FRAMEGEN_X", &x.to_string());
        }
    }
    // Frame generation takes 1.5 to 2 GB of the card's memory, which the layer otherwise fills
    // with textures: on from the start it is left a fifth of the budget; ready but off, a little
    // less is held back. Asked for whether or not an upscaler is on: `--dlss off` (what
    // `docs/linux-proton.md` tells Linux users to run) left both switches unset, and the texture
    // line stayed at `line_for` — the widest the code has — with the card ending over its budget.
    if !dlss_on && !pc_fsr {
        // No upscaler: nothing above asked for this, and without it the line stays `line_for`.
        set("VICTORY_TEXTURE_ROOM_PERCENT", if framegen { "80" } else { "86" });
        set("VICTORY_FRAMEGEN_ROOM_RESERVE", "1");
    }
    // AMD FSR 3 frame generation, made ready as DLSS frame generation is: auto, the layer uses
    // it only where DLSS frame generation does not run; fsr, DLSS frame generation is not asked.
    // The layer checks the files and the card and says at the start what runs and why not.
    // Only with DLSS upscaling on (not DLAA, which runs at native resolution): it never runs
    // without DLSS's upscaling, and made ready without it (the
    // title's FidelityFX then left with AMD's files) the title stopped during the boot screens
    // (0x80000003 at +0x2219650, or exit code 3; #331, #459: --no-framegen-ready avoided it).
    let wants_fg = framegen || o.framegen_ready && !o.no_framegen_ready;
    if (pc_fsr || dlss_on && dlss != "dlaa" && fg_type != "dlss") && wants_fg {
        set("VICTORY_FSR_FRAMEGEN", if pc_fsr { "4" } else { "1" });
        if matches!(fg_type, "fsr" | "fsr4") {
            s.remove("VICTORY_FRAMEGEN");
        }
        let mut set = |k: &str, v: &str| drop(s.insert(k.to_owned(), v.to_owned()));
        let x = *framegen_x.get_or_insert(if framegen { times } else { 0 });
        set("VICTORY_FRAMEGEN_X", &x.to_string());
        if !s.contains_key("VICTORY_TEXTURE_ROOM_PERCENT") {
            s.insert("VICTORY_TEXTURE_ROOM_PERCENT".to_owned(), if framegen { "80" } else { "86" }.to_owned());
            s.insert("VICTORY_FRAMEGEN_ROOM_RESERVE".to_owned(), "1".to_owned());
        }
    }
    let mut set = |k: &str, v: &str| drop(s.insert(k.to_owned(), v.to_owned()));
    // Series S: its render targets held 0.8 to 1.45 GB, never half of the 3,072 MB kept for them,
    // so the room was never given back and new textures waited the whole session (12 GB card,
    // 2026-11-28: 1.6 to 2.2 GB kept). 1,536 MB is about what they take.
    if series_s {
        set("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "1536");
    }
    set("VICTORY_FRAME_INTERVAL_US", &(1_000_000.0 / f64::from(fps)).round().to_string());
    let mut dlss_mode_source = None;
    for (k, v) in menu.iter().filter(|(k, _)| !k.starts_with("VICTORY_MENU_")) {
        if k == "VICTORY_TEXTURE_ROOM_PERCENT" {
            s.remove("VICTORY_FRAMEGEN_ROOM_RESERVE");
        }
        if k == "VICTORY_DLSS_MODE" {
            dlss_mode_source = Some("victory-settings.txt");
        }
        if v.is_empty() {
            s.remove(k);
        } else {
            s.insert(k.clone(), v.clone());
        }
    }
    // `--noscreenshot`: over what the menu saved, under a `--set` of the switch itself.
    if o.no_screenshot {
        s.insert("VICTORY_SHOT_KEY".to_owned(), "0".to_owned());
    }
    for (k, v) in o.more.iter().filter_map(|m| m.split_once('=')) {
        let k = k.trim();
        if k == "VICTORY_TEXTURE_ROOM_PERCENT" {
            s.remove("VICTORY_FRAMEGEN_ROOM_RESERVE");
        }
        if k == "VICTORY_DLSS_MODE" {
            dlss_mode_source = Some("--set");
        }
        s.insert(k.to_owned(), v.trim().to_owned());
    }
    // For the menu: what it shows as the current choices.
    let mut set = |k: &str, v: &str| drop(s.insert(k.to_owned(), v.to_owned()));
    set("VICTORY_MENU_CONSOLE", if series_s { "series-s" } else { "series-x" });
    set("VICTORY_MENU_RES", res);
    set("VICTORY_MENU_S_RES", if dlss_on { s_res } else { "720" });
    // A failed SDK download disables the runtime for this start. F1 still edits the saved mode.
    set("VICTORY_MENU_DLSS", if dlss_on { dlss } else { saved_dlss.unwrap_or("off") });
    let menu_framegen = if pc_fsr && framegen { times } else { framegen_x.unwrap_or(0) };
    set("VICTORY_MENU_FRAMEGEN", &menu_framegen.to_string());
    set("VICTORY_MENU_FG_TYPE", fg_type);
    set("VICTORY_MENU_FPS", &fps.to_string());
    if !dlss_on {
        let mut off = Vec::new();
        if fg_type != "dlss" && (framegen || o.framegen_ready && !o.no_framegen_ready) {
            off.push("FRAME GEN OFF: DLSS IS OFF (FSR 3 NEEDS DLSS'S UPSCALING)");
        }
        if series_s && s_res != "720" {
            off.push("SERIES S PICTURE SET BACK TO 1280X720: OTHER SIZES NEED DLSS");
        }
        if !off.is_empty() {
            s.insert(DLSS_NOTE.to_owned(), off.join("\n"));
        }
    } else if let Some(source) = dlss_mode_source
        && s.get("VICTORY_DLSS").is_some_and(|value| value == "1")
        && let Some(mode) = s.get("VICTORY_DLSS_MODE").and_then(|value| victory_hle::streamline::Mode::from_name(value))
        && mode.name() != dlss
    {
        s.insert(DLSS_NOTE.to_owned(), format!(
            "DLSS uses {} for this run. VICTORY_DLSS_MODE from {source} overrides the F1 choice ({dlss}).", mode.name(),
        ));
    }
    (s, series_s)
}

/// `year-month-day-hour-minute-second` (UTC) of `seconds` since 1970.
fn stamp(seconds: u64) -> String {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // (Howard Hinnant's civil-from-days.)
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}{month:02}{day:02}-{:02}{:02}{:02}", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// A new log file's name under `logs`, the ten newest of ours kept. The
/// process id is part of it: two starts in one second (a test beside a
/// player's own start, 2026-11-26) had the same name, and one of them was
/// left without a log.
fn log_file(logs: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(logs).with_context(|| format!("creating {}", logs.display()))?;
    let mut old: Vec<PathBuf> = std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        // ("play-": the name before 2026-11-27; it sorts first, so goes first.)
        .filter(|e| e.file_type().is_ok_and(|kind| kind.is_file())
            && e.file_name().to_str().is_some_and(is_play_log_name))
        .map(|e| e.path())
        .collect();
    old.sort();
    for gone in old.iter().rev().skip(9) {
        let _ = std::fs::remove_file(gone);
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    Ok(logs.join(format!("{LOG_PREFIX}{}-{}.log", stamp(now), std::process::id())))
}

/// The start of the built-in launcher's log names (scripts\play-nvidia.ps1's
/// are `victory-nvidia-<date>-<time>.log`, kept apart from these).
const LOG_PREFIX: &str = "victory-nvidia-play-";

/// Match the launcher's log names so renamed logs and user files can sit
/// in the same directory without being picked up by rotation.
fn is_play_log_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".log") else { return false };
    let Some(stamp_and_pid) = stem.strip_prefix(LOG_PREFIX).or_else(|| stem.strip_prefix("play-")) else {
        return false;
    };
    let mut parts = stamp_and_pid.split('-');
    let digits = |part: &str, len| part.len() == len && part.bytes().all(|b| b.is_ascii_digit());
    if !parts.next().is_some_and(|date| digits(date, 8))
        || !parts.next().is_some_and(|time| digits(time, 6))
    {
        return false;
    }
    parts.next().is_some_and(|pid| pid.bytes().all(|b| b.is_ascii_digit()) && pid.parse::<u32>().is_ok())
        && parts.next().is_none()
}

/// Runs the fetcher: NVIDIA's files from NVIDIA's GitHub into `to`.
fn fetch(to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    let script = to.join("get-nvidia-sdks.ps1");
    std::fs::write(&script, FETCH).with_context(|| format!("writing {}", script.display()))?;
    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-To")
        .arg(to)
        .status()
        .context("starting Windows PowerShell")?;
    let _ = std::fs::remove_file(&script);
    anyhow::ensure!(
        status.success() && has_streamline(&to.join("Streamline").join("bin").join("x64")),
        "NVIDIA's files did not arrive (see above); the title runs without DLSS and frame generation"
    );
    Ok(())
}

/// `victory get-dlss`.
pub(crate) fn get_dlss() -> Result<()> {
    let to = nvidia_home()?;
    let _ = std::fs::remove_file(to.join("declined"));
    fetch(&to)
}

/// Asks once, at a start without NVIDIA's files, whether to fetch them.
/// `picked`: DLSS was turned on in the F1 menu, which says they are fetched at
/// the next start: they are, without asking, also after an earlier "no"
/// (players who said no and later picked DLSS in F1 saw it turn off again at
/// every start, #514).
fn offer_dlss(picked: bool) {
    let Ok(to) = nvidia_home() else { return };
    if picked {
        println!("DLSS was picked in the F1 menu: fetching NVIDIA's DLSS and frame generation files from");
        println!("github.com/NVIDIA-RTX/Streamline (NVIDIA's own, under NVIDIA's licences; about 70 MB, once).");
        let _ = std::fs::remove_file(to.join("declined"));
        if let Err(e) = fetch(&to) {
            println!("{e:#}");
        }
        return;
    }
    let declined = to.join("declined");
    if declined.exists() || !std::io::stdin().is_terminal() {
        println!("No NVIDIA files: running without DLSS and frame generation (`victory get-dlss` fetches them).");
        return;
    }
    println!("NVIDIA's DLSS and frame generation files are not on this PC yet. They are NVIDIA's own,");
    println!("under NVIDIA's licences, and come from github.com/NVIDIA-RTX/Streamline (about 70 MB, once).");
    print!("Download them now? [Y/n] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    if answer.trim().to_ascii_lowercase().starts_with('n') {
        let _ = std::fs::create_dir_all(&to);
        let _ = std::fs::write(&declined, "asked once; `victory get-dlss` fetches them\r\n");
        println!("Not downloaded. `victory get-dlss` does it later; the title runs with its own upscaling.");
    } else if let Err(e) = fetch(&to) {
        println!("{e:#}");
    }
}

/// Runs the AMD fetcher: AMD's FSR 3 files from AMD's GitHub into `to`.
fn fetch_fsr(to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    let script = to.join("get-amd-fsr.ps1");
    std::fs::write(&script, FETCH_FSR).with_context(|| format!("writing {}", script.display()))?;
    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-To")
        .arg(to)
        .status()
        .context("starting Windows PowerShell")?;
    let _ = std::fs::remove_file(&script);
    anyhow::ensure!(
        status.success() && has_fsr(to),
        "AMD's files did not arrive (see above); the title runs without FSR 3 frame generation"
    );
    Ok(())
}

/// `victory get-fsr`.
pub(crate) fn get_fsr() -> Result<()> {
    let to = amd_home()?;
    let _ = std::fs::remove_file(to.join("declined"));
    fetch_fsr(&to)
}

/// Asks once, at a start that would use FSR 3 without AMD's files, whether to fetch them.
fn offer_fsr(card: &str) {
    let Ok(to) = amd_home() else { return };
    let declined = to.join("declined");
    if declined.exists() || !std::io::stdin().is_terminal() {
        println!("No AMD FSR 3 files: frame generation stays off on this card (`victory get-fsr` fetches them).");
        return;
    }
    if card.is_empty() {
        println!("FSR 3 frame generation is chosen, and AMD's files for it are not on this PC yet.");
    } else {
        println!("This card ({card}) has no DLSS frame generation (it needs an RTX 40 or later), but AMD's");
        println!("FSR 3 frame generation runs on it (2x). AMD's files for it are not on this PC yet.");
    }
    println!("They are AMD's own, under AMD's licence, and come from github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK");
    println!("(about 30 MB, once).");
    print!("Download them now? [Y/n] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    if answer.trim().to_ascii_lowercase().starts_with('n') {
        let _ = std::fs::create_dir_all(&to);
        let _ = std::fs::write(&declined, "asked once; `victory get-fsr` fetches them\r\n");
        println!("Not downloaded. `victory get-fsr` does it later; the title runs without frame generation.");
    } else if let Err(e) = fetch_fsr(&to) {
        println!("{e:#}");
    }
}

/// `scripts\get-mfg-unlocker.ps1`, run by Windows PowerShell.
const FETCH_MFG: &str = include_str!("../../../scripts/get-mfg-unlocker.ps1");

/// The mod's DLL, under its own name: loaded by this program (main.rs, [`load_mfg`]), not by
/// Windows in place of one of its own, so nothing is renamed or put beside the game.
const MFG_DLL: &str = "MFGUnlocker.dll";

/// Where `victory get-mfg` puts MFG Unlocker.
fn mfg_home() -> Result<PathBuf> {
    Ok(home()?.join("mfg-unlocker"))
}

/// A GeForce RTX of the 20 or 30 series ("NVIDIA GeForce RTX 3080", "... RTX 2060 SUPER"): DLSS
/// runs, DLSS Frame Generation only with MFG Unlocker. (Its model number is read as the layer
/// reads it, past a mark in the name.) Not the workstation cards: an "RTX 2000 Ada Generation"
/// runs DLSS Frame Generation itself (#312).
fn older_rtx(name: &str) -> bool {
    victory_hle::streamline::rtx_generation(name).is_some_and(|(series, workstation)| !workstation && matches!(series, 20 | 30))
}

/// Runs the fetcher: MFG Unlocker from its author's GitHub release into `to`.
fn fetch_mfg(to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
    let script = to.join("get-mfg-unlocker.ps1");
    std::fs::write(&script, FETCH_MFG).with_context(|| format!("writing {}", script.display()))?;
    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-To")
        .arg(to)
        .status()
        .context("starting Windows PowerShell")?;
    let _ = std::fs::remove_file(&script);
    anyhow::ensure!(
        status.success() && to.join(MFG_DLL).is_file(),
        "MFG Unlocker did not arrive (see above); the game runs without it"
    );
    Ok(())
}

/// `victory get-mfg`: fetches it (F1's MFG UNLOCKER turns it on).
pub(crate) fn get_mfg() -> Result<()> {
    let to = mfg_home()?;
    let _ = std::fs::remove_file(to.join("declined"));
    fetch_mfg(&to)?;
    println!("Turn it on in the game: F1, MFG UNLOCKER, ON (or `victory play --set VICTORY_MFG_UNLOCKER=1`).");
    Ok(())
}

/// Asks once, on an RTX 20 or 30 card, whether to turn MFG Unlocker on. No is the default: it is
/// someone else's mod, NVIDIA does not support what it does, and it was not tested here.
/// `true`: turned on (saved in `menu_file`, as the F1 menu would).
fn offer_mfg(card: &str, menu_file: &Path) -> bool {
    let Ok(to) = mfg_home() else { return false };
    let declined = to.join("declined");
    if declined.exists() || !std::io::stdin().is_terminal() {
        return false;
    }
    println!("This card ({card}) runs DLSS, but NVIDIA's DLSS frame generation only on RTX 40 and later.");
    println!("MFG Unlocker, someone else's mod (github.com/dashdogy/MFG-Unlocker, MIT licence, about 5 MB),");
    println!("unlocks it on RTX 20 and 30 cards. NVIDIA does not support that, and it was not tested with");
    println!("this game. On, it is downloaded now and loaded by victory.exe at every start with DLSS frame");
    println!("generation on or ready; F1, MFG UNLOCKER turns it off again. Off, the game uses AMD's FSR 3");
    println!("frame generation (2x) on this card.");
    print!("Turn MFG Unlocker on? [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().read_line(&mut answer);
    let _ = std::fs::create_dir_all(&to);
    if !answer.trim().to_ascii_lowercase().starts_with('y') {
        let _ = std::fs::write(&declined, "asked once; F1, MFG UNLOCKER turns it on\r\n");
        println!("Left off. F1, MFG UNLOCKER turns it on later.");
        return false;
    }
    let mut text = std::fs::read_to_string(menu_file).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push_str("\r\n");
    }
    text.push_str("VICTORY_MFG_UNLOCKER=1\r\n");
    if let Err(e) = std::fs::write(menu_file, text) {
        println!("Could not save the choice ({e}); on for this start only.");
    }
    true
}

/// What FORCE 3X ON RTX 40 turns on in the start's settings when `VICTORY_FORCE_MFG_RTX40=1`
/// is active: MFG Unlocker, and 3x frame generation where it is on at 2x (off stays off; 4x to 6x stay).
fn force_mfg(s: &mut std::collections::BTreeMap<String, String>) {
    if !s.get("VICTORY_FORCE_MFG_RTX40").is_some_and(|v| v == "1") {
        return;
    }
    s.insert("VICTORY_MFG_UNLOCKER".to_owned(), "1".to_owned());
    if s.get("VICTORY_FRAMEGEN_X").is_some_and(|x| x == "2") {
        s.insert("VICTORY_FRAMEGEN_X".to_owned(), "3".to_owned());
        s.insert("VICTORY_MENU_FRAMEGEN".to_owned(), "3".to_owned());
    }
}

/// With MFG Unlocker on: the DLL, fetched first where it is missing (no question: turning it on
/// was the choice). `None`: not there (the reason said).
fn mfg_dll() -> Option<PathBuf> {
    let to = mfg_home().ok()?;
    let dll = to.join(MFG_DLL);
    if !dll.is_file() {
        println!("MFG UNLOCKER is on and not on this PC yet: downloading it.");
        if let Err(e) = fetch_mfg(&to) {
            println!("{e:#}");
            return None;
        }
    }
    Some(dll)
}

/// Whether a start with these settings loads MFG Unlocker: on (F1, MFG UNLOCKER), with DLSS frame
/// generation on or made ready (`VICTORY_FRAMEGEN=1`), the one thing it unlocks. Without that
/// (off, AMD's FSR 3 picked, or no DLSS) it would only be someone else's hooks in the game's
/// DirectX, for nothing: on an RTX 3060 with frame generation off, black and glitching textures
/// went away once it was off (#955).
fn mfg_loaded(s: &BTreeMap<String, String>) -> bool {
    let on = |k: &str| s.get(k).is_some_and(|v| v.trim() == "1");
    on("VICTORY_MFG_UNLOCKER") && on("VICTORY_FRAMEGEN")
}

/// Loads MFG Unlocker's DLL into this process, before the layer makes its device or loads
/// Streamline: it wraps NVIDIA's frame generation from there, as it would loaded by Windows in
/// place of `winmm.dll`. It writes its own logs and settings (`RTXMFG-...`) beside the program;
/// Backspace opens its menu.
fn load_mfg_dll(dll: &Path) {
    match victory_hle::streamline::load_mfg_unlocker(dll) {
        Ok(()) => println!("MFG Unlocker loaded ({}). Backspace opens its menu.", dll.display()),
        Err(code) => println!("MFG Unlocker did not load (Windows error {code}): running without it."),
    }
}

/// Loads MFG Unlocker (`VICTORY_MFG_UNLOCKER_DLL`, set by [`prepare`] with the option on).
pub(crate) fn load_mfg() {
    let Some(dll) = std::env::var_os("VICTORY_MFG_UNLOCKER_DLL").filter(|v| !v.is_empty()).map(PathBuf::from) else {
        return;
    };
    load_mfg_dll(&dll);
}

/// The same for `victory run` (what `scripts\play-nvidia.ps1` and the Steam program that runs
/// it start): that launcher only puts the F1 menu's `VICTORY_MFG_UNLOCKER=1` into the
/// environment and never named the DLL — that was `victory play`'s doing — so the mod was on in
/// the settings and never loaded in a game started from the script. Loaded under the condition
/// `victory play` uses (#955, #1089: with `VICTORY_FRAMEGEN=1`, the one thing it unlocks), and
/// with that off it is left out and not fetched either; the reason is said in this window and in
/// the start's log.
pub(crate) fn load_mfg_from_menu() {
    let on = |k: &str| std::env::var(k).is_ok_and(|v| v.trim() == "1");
    if !on("VICTORY_MFG_UNLOCKER") {
        return;
    }
    if !on("VICTORY_FRAMEGEN") {
        println!("MFG Unlocker is on but not loaded: this start has no DLSS frame generation (off, or");
        println!("AMD's FSR 3 picked), the one thing it unlocks. A start with it on or ready loads it.");
        return;
    }
    if let Some(dll) = mfg_dll() {
        load_mfg_dll(&dll);
    }
}

/// Loads every mod DLL of `%LOCALAPPDATA%\victory\mods`, by name, after MFG Unlocker's own
/// slot: mods that are not it, in their own place, each named in the log with the moments it
/// asks to be called at (`victory_gpu::mods`). A DLL that does not load says so and costs the
/// run nothing.
pub(crate) fn load_mods() {
    let Some(dir) = home().ok().map(|h| h.join("mods")) else {
        return;
    };
    let Ok(listed) = std::fs::read_dir(&dir) else {
        return;
    };
    let mut dlls: Vec<PathBuf> = listed
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll")))
        .collect();
    dlls.sort();
    for dll in dlls {
        let name = dll.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match victory_hle::mods::load(&dll) {
            Ok(hooks) if hooks.is_empty() => println!("Mod {name} loaded ({}).", dll.display()),
            Ok(hooks) => println!("Mod {name} loaded ({}): called at {}.", dll.display(), hooks.join(", ")),
            Err(code) => println!("Mod {name} did not load (Windows error {code}): running without it."),
        }
    }
}

/// `D3D12` beside this program: where Windows looks for Microsoft's newer
/// Direct3D 12 runtime (main.rs's `D3D12SDKPath`).
fn d3d12_dir() -> Result<PathBuf> {
    let program = std::env::current_exe().context("this program's own path")?;
    Ok(program.parent().map(Path::to_path_buf).unwrap_or_default().join("D3D12"))
}

/// The highest shader model the game's GPU runs, and that GPU's name, asked by
/// a process of our own (`victory shader-model`: a process keeps the first
/// Direct3D 12 runtime it loads, and this one is yet to choose). `None`: no
/// answer.
fn shader_model(planned: &BTreeMap<String, String>) -> Option<((u32, u32), Option<String>)> {
    let program = std::env::current_exe().ok()?;
    let out = shader_model_command(&program, planned)
        .env_remove("VICTORY_LOG_FILE")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    read_shader_model(&String::from_utf8_lossy(&out.stdout))
}

/// Match the adapter switches the renderer will see after the launcher
/// clears old switches and applies saved settings and `--set` overrides.
fn shader_model_command(program: &Path, planned: &BTreeMap<String, String>) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    command.arg("shader-model");
    for name in ["VICTORY_ADAPTER", "VICTORY_D3D12_WARP"] {
        // Windows treats the names as case-insensitive. The last value applied to
        // the renderer's environment wins if the settings contain both spellings.
        if let Some((_, value)) = planned.iter().rev().find(|(key, _)| key.eq_ignore_ascii_case(name)) {
            command.env(name, value);
        } else if stale_switch(name) {
            command.env_remove(name);
        }
    }
    command
}

/// What `victory shader-model` printed: the model (the last line) and the card it
/// asked (its `card ...` line), so that a refusal names the card it measured (#1035).
fn read_shader_model(text: &str) -> Option<((u32, u32), Option<String>)> {
    let (major, minor) = text.lines().last()?.trim().split_once('.')?;
    let card = text.lines().find_map(|l| l.trim().strip_prefix("card ")).map(str::trim).filter(|c| !c.is_empty());
    Some(((major.parse().ok()?, minor.parse().ok()?), card.map(str::to_owned)))
}

/// Runs the fetcher: Microsoft's D3D12Core.dll from nuget.org into `to`.
fn fetch_d3d12(to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("creating {} (beside victory.exe)", to.display()))?;
    let script = std::env::temp_dir().join(format!("victory-get-d3d12-{}.ps1", std::process::id()));
    std::fs::write(&script, FETCH_D3D12).with_context(|| format!("writing {}", script.display()))?;
    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-To")
        .arg(to)
        .status()
        .context("starting Windows PowerShell")?;
    let _ = std::fs::remove_file(&script);
    anyhow::ensure!(
        status.success() && to.join("D3D12Core.dll").is_file(),
        "Microsoft's Direct3D 12 runtime did not arrive (see above)"
    );
    Ok(())
}

/// `victory get-d3d12`.
pub(crate) fn get_d3d12() -> Result<()> {
    fetch_d3d12(&d3d12_dir()?)
}

/// Makes sure the GPU runs the translated shaders' model (6.6) before the
/// title starts: where Windows' own Direct3D 12 does not (Windows 10),
/// Microsoft's newer runtime is fetched beside this program, after asking.
/// Below 6.6 every pipeline is refused and the title closes within seconds,
/// so a start that still cannot run it stops here, saying why.
///
/// On Windows 10 the runtime is fetched even where its own reports 6.6 or
/// more (an up-to-date driver says 6.8): Windows 10's own Direct3D 12
/// refuses the root signatures the translated shaders need (descriptor
/// heaps indexed directly), and the title closed a second after its first
/// frame (2026-11-27, Windows 10 21H2 LTSC with an RTX 4060, issue #290;
/// #123 and discussion #186 found the same refusal).
///
/// Under Wine and Proton nothing is checked or fetched: Wine says Windows 10,
/// but its Direct3D 12 is vkd3d-proton, which never loads Microsoft's
/// D3D12Core.dll and takes those root signatures (and the fetcher needs a
/// PowerShell that Proton does not have, so it asked at every start).
fn check_shader_model(planned: &BTreeMap<String, String>) -> Result<Option<String>> {
    if crate::on_wine() {
        return Ok(None);
    }
    let needed = victory_hle::streamline::SHADER_MODEL_NEEDED;
    // None: no device was made at all (Windows 10 22H2 with main.rs's D3D12SDKVersion and no
    // D3D12\ beside victory.exe), so there is no shader model to answer: fetch as below 6.6.
    let asked = shader_model(planned);
    let on = asked.as_ref().and_then(|(_, card)| card.as_deref()).map(|c| format!(" on {c}")).unwrap_or_default();
    let found = asked.as_ref().map(|(model, _)| *model);
    let to = d3d12_dir()?;
    let had = to.join("D3D12Core.dll").is_file();
    let windows_10 = !had && crate::windows_build().is_some_and(|build| build < 22000);
    if found.is_some_and(|found| found >= needed) && !windows_10 {
        return Ok(asked.and_then(|(_, card)| card));
    }
    if !had {
        match found {
            Some(found) if found < needed => {
                println!("This PC's Direct3D 12 runs shader model {}.{}{on}, and the game's translated shaders need 6.6.", found.0, found.1);
                println!("Windows 10's own Direct3D 12 stops at 6.5; Microsoft's newer runtime (the D3D12 Agility SDK)");
                println!("runs 6.6.");
            }
            Some(_) => {
                println!("This is Windows 10: its own Direct3D 12 refuses root signatures the game's translated shaders");
                println!("need, and the game would close at the start. Microsoft's newer runtime (the D3D12 Agility SDK)");
                println!("takes them.");
            }
            None => {
                println!("No Direct3D 12 device could be made with this PC's own runtime, and the game's translated");
                println!("shaders need shader model 6.6. Microsoft's newer runtime (the D3D12 Agility SDK) runs 6.6.");
            }
        }
        println!("It is Microsoft's own, under Microsoft's licence, from nuget.org (about 22 MB, once),");
        println!("and goes into {}.", to.display());
        let yes = if std::io::stdin().is_terminal() {
            print!("Download it now? [Y/n] ");
            let _ = std::io::stdout().flush();
            let mut answer = String::new();
            let _ = std::io::stdin().read_line(&mut answer);
            !answer.trim().to_ascii_lowercase().starts_with('n')
        } else {
            true
        };
        if yes {
            match fetch_d3d12(&to) {
                Ok(()) => {
                    // This process is yet to load Direct3D 12: it asks for the file now there.
                    crate::match_d3d12_core();
                    match shader_model(planned) {
                        Some((now, card)) if now >= needed => {
                            println!("Shader model {}.{} with Microsoft's runtime. Starting the game.", now.0, now.1);
                            return Ok(card);
                        }
                        Some((now, card)) => {
                            let on = card.map_or(String::new(), |card| format!(" on {card}"));
                            println!("With Microsoft's runtime the GPU{on} still runs shader model {}.{}.", now.0, now.1);
                        }
                        None => println!("With Microsoft's runtime still no Direct3D 12 device could be made."),
                    }
                }
                Err(e) => println!("{e:#}"),
            }
        }
    }
    if found.is_some_and(|found| found >= needed) {
        println!("Starting with Windows 10's own Direct3D 12: the game may close at the start.");
        println!("`victory get-d3d12` fetches Microsoft's newer runtime later.");
        return Ok(asked.and_then(|(_, card)| card));
    }
    // No answer either way: the start goes on, as it always did, and the host's log says why.
    let Some((now, card)) = shader_model(planned).or(asked) else { return Ok(None) };
    if now >= needed {
        return Ok(card);
    }
    let on = card.map_or(String::new(), |card| format!(" on {card}"));
    anyhow::bail!(
        "this PC's Direct3D 12 runs shader model {}.{}{on}, and the game needs 6.6: every shader would be \
         refused and the game would close at once. {}",
        now.0,
        now.1,
        if to.join("D3D12Core.dll").is_file() {
            runtime_in_place_advice(crate::windows_build())
        } else {
            "`victory get-d3d12` fetches Microsoft's newer runtime into D3D12 beside victory.exe; \
             or use Windows 11"
                .to_owned()
        }
    )
}

/// What to do when Microsoft's runtime is beside victory.exe and the card still runs below 6.6,
/// on Windows `build`. Windows 10 loads that runtime only from version 1909 with its updates
/// (build 18363.1350, or 19041.789 for 2004 and 20H2; Microsoft's "Getting started with the
/// Agility SDK"), so there an older Windows is as likely as the driver: #1035 had the runtime
/// fetched and still 6.5, on a card whose driver runs 6.8.
fn runtime_in_place_advice(build: Option<u32>) -> String {
    match build {
        Some(build) if build < 22000 => format!(
            "Microsoft's newer runtime is in place (D3D12 beside victory.exe), and this Windows 10 \
             (build {build}) did not take it. Windows 10 loads it from version 1909 with its updates \
             (build 18363.1350, or 19041.789 for 2004 and 20H2; 1809 and LTSC 2019 not at all): \
             update Windows (Windows Update), or the graphics driver"
        ),
        _ => "Microsoft's newer runtime is in place (D3D12 beside victory.exe), so it is the graphics \
              driver: update it, or use Windows 11"
            .to_owned(),
    }
}

/// DLLs beside this program under the names of Windows' own that it loads (a
/// mod's proxy: MFG Unlocker as `winmm.dll` unlocks DLSS Frame Generation on
/// RTX 20 and 30 cards), for the log: a report then says what else ran.
fn mod_dlls(here: &Path) -> Vec<String> {
    const NAMES: [&str; 7] = ["winmm.dll", "version.dll", "dxgi.dll", "d3d12.dll", "xinput1_4.dll", "dinput8.dll", "winhttp.dll"];
    NAMES.iter().filter(|n| here.join(n).is_file()).map(|n| (*n).to_owned()).collect()
}

/// RAM and page file together, in GB, that the game needs at least: while it runs
/// foxhound's test PC commits about 48 GB in all (31 GB of RAM, the rest in its page
/// file), and past Windows' limit allocations fail and the title stops ("Failed to
/// allocate ...").
const MEMORY_NEEDED_GB: u64 = 52;

/// The most the page files may grow to, in MB, from `PagingFiles` ("path min max"
/// a file, in MB): `None` where Windows manages a size (it grows as needed:
/// `?:\pagefile.sys`, a path alone, or `0 0`) or an entry cannot be read; 0 with no
/// page file.
fn page_files_most_mb(files: &[String]) -> Option<u64> {
    let mut most = 0;
    for file in files {
        if file.starts_with('?') {
            return None;
        }
        // From the end: a path may hold spaces.
        let mut words = file.split_whitespace().rev();
        let (Some(max), Some(min), Some(_path)) = (words.next(), words.next(), words.next()) else { return None };
        let (Ok(min), Ok(max)) = (min.parse::<u64>(), max.parse::<u64>()) else { return None };
        if min == 0 && max == 0 {
            return None;
        }
        most += max;
    }
    Some(most)
}

/// The warning before a start where Windows can give programs less memory than
/// [`MEMORY_NEEDED_GB`] (`ram` bytes, the page files as [`page_files_most_mb`]
/// reads them); `None` where there is enough or Windows manages the page file's size.
/// (foxhound 0.2.0-pre.4's launcher asks before Play; this one says so and starts,
/// since its restarts open a console of their own where a question would wait.)
fn memory_warning(ram: u64, files: &[String]) -> Option<String> {
    let most_mb = page_files_most_mb(files)?;
    let ram_gb = ram as f64 / (1u64 << 30) as f64;
    let total_gb = ram_gb + most_mb as f64 / 1024.0;
    if total_gb >= MEMORY_NEEDED_GB as f64 {
        return None;
    }
    let file = if most_mb == 0 { "no page file".to_owned() } else { format!("a page file of at most {:.0} GB", most_mb as f64 / 1024.0) };
    let needed_mb = (MEMORY_NEEDED_GB as f64 - ram_gb).ceil() * 1024.0;
    Some(format!(
        "Windows can give programs at most {total_gb:.0} GB of memory on this PC: {ram_gb:.0} GB of RAM and {file}.\n\
         While the game runs it can take about 48 GB; when Windows runs out, the game stops, often with \"Failed to allocate\".\n\
         Fix: Start, type \"View advanced system settings\", then Performance: Settings, Advanced, Virtual memory: Change.\n\
         Tick \"Automatically manage paging file size for all drives\" (or set a maximum of at least {needed_mb:.0} MB),\n\
         then restart Windows."
    ))
}

/// The file that says this victory.exe (its bytes) had its first start, where
/// every shader was made before the game ran: `%LOCALAPPDATA%\victory\warmed\<hash>`.
/// `None`: the exe could not be read.
fn warmup_mark(home: &Path, program: &Path) -> Option<PathBuf> {
    mark_path(home, program).filter(|mark| !mark.is_file())
}

/// The warmed mark for this exe's bytes, there or not.
fn mark_path(home: &Path, program: &Path) -> Option<PathBuf> {
    let bytes = std::fs::read(program).ok()?;
    let hash = blake3::hash(&bytes).to_hex();
    Some(home.join("warmed").join(&hash.as_str()[..16]))
}

/// Keep paths as environment values when PowerShell starts the launcher again.
fn set_restart(
    settings: &mut BTreeMap<String, String>,
    program: &Path,
    exe: &Path,
    options: &Play,
) {
    settings.insert(
        "VICTORY_MENU_PLAY".to_owned(),
        program.to_string_lossy().into_owned(),
    );
    settings.insert(
        "VICTORY_MENU_EXE".to_owned(),
        exe.to_string_lossy().into_owned(),
    );
    // The title can change the process directory. Relative config paths must still
    // resolve from the directory in which the launcher was started.
    if let Ok(cwd) = std::env::current_dir() {
        settings.insert(
            "VICTORY_MENU_CWD".to_owned(),
            cwd.to_string_lossy().into_owned(),
        );
    }
    settings.insert("VICTORY_MENU_ARGS".to_owned(), restart_args(options));
}

/// Whether a start with no title named finds one (`prepare`): beside this program, else in
/// the current folder.
pub(crate) fn title_beside() -> bool {
    let here = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    [here.join(GAME), PathBuf::from(GAME)].iter().any(|p| p.is_file())
}

/// What a start needs once its settings are in the environment.
pub(crate) struct Ready {
    pub(crate) exe: PathBuf,
    pub(crate) series_s: bool,
    /// The first start of this victory.exe: every shader is made before the
    /// game runs (`preload`), since the driver has none of them yet.
    pub(crate) warmup_mark: Option<PathBuf>,
    /// That mark's path even when it is there (`None` with the warm-up restart):
    /// a cache without made pipelines is preloaded too ([`preload_needed`]).
    pub(crate) preload_mark: Option<PathBuf>,
    log: PathBuf,
}

impl Ready {
    /// Copy the terminal error into the play log before the process exits.
    /// The background tracing writer might not drain its queue before then.
    pub(crate) fn log_run_error(&self, error: &anyhow::Error) -> Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&self.log)
            .with_context(|| format!("opening {}", self.log.display()))?;
        file.write_all(format!("Error: {error:#}\n").as_bytes())
            .with_context(|| format!("writing {}", self.log.display()))
    }
}

/// The mark to preload with: this exe's first start, or a shader cache whose
/// pipeline book has no host pipelines made from it (deleted by hand, cleared,
/// or of an earlier translator).
pub(crate) fn preload_needed(ready: &Ready) -> Option<PathBuf> {
    if ready.warmup_mark.is_some() {
        return ready.warmup_mark.clone();
    }
    let cfg = victory_core::Config::load().ok()?;
    let empty = needs_pipelines(&cfg.cache_dir.join("pipelines"));
    if empty && ready.preload_mark.is_some() {
        println!("The shader cache has no pipelines made for this version: preloading shaders before the game starts.");
        println!("This can take a while.");
    }
    empty.then(|| ready.preload_mark.clone()).flatten()
}

/// The title's pipeline book is there (what a preload makes from) but no host
/// pipelines were made from it. Without a book a preload has nothing to make,
/// and the game records one as it plays.
fn needs_pipelines(pipelines: &Path) -> bool {
    fn made_in(dir: &Path) -> bool {
        std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                made_in(&e.path())
            } else {
                e.file_name().to_string_lossy().starts_with("host-pipelines.bin") && e.metadata().is_ok_and(|m| m.len() > 0)
            }
        })
    }
    pipelines.join("known-pipelines.bin").is_file() && !made_in(pipelines)
}

/// Finds the title, puts the settings into the environment and names the
/// log file (`VICTORY_LOG_FILE`). Called first thing, before any thread of
/// ours is started and before logging is set up.
pub(crate) fn prepare(o: &Play) -> Result<Ready> {
    let program = std::env::current_exe().context("this program's own path")?;
    let here = program.parent().map(Path::to_path_buf).unwrap_or_default();
    let exe = match &o.exe {
        Some(exe) => exe.clone(),
        None => [here.join(GAME), PathBuf::from(GAME)].into_iter().find(|p| p.is_file()).with_context(|| {
            format!(
                "no {GAME} beside this program ({}): put the program into your own dump's folder, \
                 or name the title's executable (`victory play <path to {GAME}>`)",
                here.display()
            )
        })?,
    };
    anyhow::ensure!(exe.is_file(), "no {}", exe.display());
    let exe =
        std::fs::canonicalize(&exe).map_or(exe, |canonical| without_verbatim_prefix(&canonical));

    let home = home()?;
    let menu_file = home.join("victory-settings.txt");
    let menu = parse_menu(&std::fs::read_to_string(&menu_file).unwrap_or_default());
    let (planned, _) = settings(o, &menu, Some(Path::new(".")));
    let probed_adapter = check_shader_model(&planned)?;
    let adapter_name = || probed_adapter.clone().or_else(victory_hle::streamline::adapter_name);
    if let Some((ram, files)) = victory_hle::streamline::ram_and_page_files()
        && let Some(warning) = memory_warning(ram, &files)
    {
        println!("{warning}");
    }

    std::fs::create_dir_all(&home).with_context(|| format!("creating {}", home.display()))?;
    let picked = menu.iter().rev().find(|(k, _)| k == "VICTORY_MENU_DLSS").map(|(_, v)| v.as_str());
    let uses_pc_fsr = planned.get("VICTORY_PC_FSR").is_some_and(|v| v == "1");
    if !uses_pc_fsr && planned.contains_key("VICTORY_DLSS") && streamline_dir(&here).is_none() {
        offer_dlss(picked.is_some_and(|d| DLSS_MODES.contains(&d)));
    }
    let streamline = streamline_dir(&here);
    let (mut s, series_s) = settings(o, &menu, streamline.as_deref());
    let dlss_note = s.remove(DLSS_NOTE).unwrap_or_default();
    // Mouse and keyboard (F1, MOUSE AND KEYBOARD; ItsMK1/VIctory-MnK-patches, GPL-3.0): the
    // bindings in `bindings.ini` here, written with the defaults the first time; a
    // VICTORY_MNK_BINDINGS already set (--set) names another file.
    if s.get("VICTORY_MNK").is_some_and(|v| v == "1") && !s.contains_key("VICTORY_MNK_BINDINGS") {
        let file = home.join("bindings.ini");
        let _ = default_bindings(&file);
        if file.is_file() {
            println!("mouse/keyboard on: keys and sensitivity in {}", file.display());
            s.insert("VICTORY_MNK_BINDINGS".to_owned(), file.to_string_lossy().into_owned());
        }
    }
    // FSR 3 made ready: AMD's files, asked for only where they would be used (FSR 3 chosen,
    // or a card without DLSS Frame Generation).
    if s.contains_key("VICTORY_FSR_FRAMEGEN") || uses_pc_fsr {
        if !uses_pc_fsr && fidelityfx_dir(&here).is_none() {
            let chosen = s.get("VICTORY_MENU_FG_TYPE").is_some_and(|t| matches!(t.as_str(), "fsr" | "fsr4"));
            let card = adapter_name().unwrap_or_default();
            if chosen || !victory_hle::streamline::dlss_framegen_card(&card) {
                offer_fsr(if chosen { "" } else { &card });
            }
        }
        if let Some(dir) = fidelityfx_dir(&here) {
            s.insert("VICTORY_FIDELITYFX_DIR".to_owned(), dir.to_string_lossy().into_owned());
        }
    }
    // MFG Unlocker (F1, MFG UNLOCKER): DLSS frame generation on RTX 20 and 30 cards. Asked once
    // on such a card with DLSS on, where the choice was never made and no mod DLL is beside us.
    let mods = mod_dlls(&here);
    if s.contains_key("VICTORY_DLSS")
        && !menu.iter().any(|(k, _)| k == "VICTORY_MFG_UNLOCKER")
        && !s.contains_key("VICTORY_MFG_UNLOCKER")
        && mods.is_empty()
        && let Some(card) = adapter_name().filter(|c| older_rtx(c))
        && offer_mfg(&card, &menu_file)
    {
        s.insert("VICTORY_MFG_UNLOCKER".to_owned(), "1".to_owned());
    }
    // F1's FORCE 3X ON RTX 40 (`VICTORY_FORCE_MFG_RTX40=1`): MFG Unlocker on, and frame generation
    // at 3x where it was on at 2x. The layer still asks Streamline how many frames the card gives
    // and keeps 2x if the mod did not raise that (`streamline.rs`, "more frames asked").
    force_mfg(&mut s);
    // Fetched once it is on, as turning it on said; loaded only where it unlocks something.
    if s.get("VICTORY_MFG_UNLOCKER").is_some_and(|v| v == "1")
        && let Some(dll) = mfg_dll()
    {
        if mfg_loaded(&s) {
            s.insert("VICTORY_MFG_UNLOCKER_DLL".to_owned(), dll.to_string_lossy().into_owned());
        } else {
            println!("MFG Unlocker is on but not loaded: this start has no DLSS frame generation (off, or");
            println!("AMD's FSR 3 picked), the one thing it unlocks. A start with it on or ready loads it.");
        }
    }
    // The first start of this victory.exe (no mark for its bytes yet): every shader is made
    // before the game runs (main.rs calls `preload`), so the driver has them all before the
    // title's first frame instead of making them while the world loads.
    // Only with DLSS Frame Generation ready or on: its swap chain (Streamline's) is what held
    // a first run at 14 fps (#515, #574); without it a first run plays at full speed.
    // `--set VICTORY_WARMUP_RESTART=<seconds>`: the warm-up restart instead. That one's mark is
    // written by the layer (crates\victory-gpu\src\host\menu.rs, `warmup`), which is told the
    // seconds and nothing else: the launcher has to name the mark, or no mark is ever written
    // and every start of this exe warms up and starts again.
    if s.contains_key("VICTORY_WARMUP_RESTART")
        && let Some(mark) = warmup_mark(&home, &program)
    {
        s.insert("VICTORY_WARMUP_MARK".to_owned(), mark.to_string_lossy().into_owned());
    }
    // `--set VICTORY_WARMUP_RESTART=<seconds>`: the warm-up restart instead.
    // With or without frame generation: draws wait for their pipelines
    // (VICTORY_PIPELINE_WAIT_ALL), so a start that makes them in the world stutters (#4176).
    // A named VICTORY_CACHE_DIR (benches, tests) preloads only when its pipelines are missing.
    let restart = s.contains_key("VICTORY_WARMUP_RESTART");
    let named_cache = std::env::var_os("VICTORY_CACHE_DIR").is_some();
    let warmup_mark = if restart || named_cache { None } else { warmup_mark(&home, &program) };
    let preload_mark = (!restart).then(|| mark_path(&home, &program)).flatten();
    if warmup_mark.is_some() {
        println!("First start of this version of victory.exe: preloading shaders before the game starts.");
        println!("This can take a while and is recorded once it succeeds.");
    }
    // Where the menu saves, and how it starts the title again: with this start's options.
    s.insert("VICTORY_MENU_FILE".to_owned(), menu_file.to_string_lossy().into_owned());
    set_restart(&mut s, &program, &exe, o);
    let logs = std::path::absolute(home.join("logs")).context("resolving the play log directory")?;
    let log = log_file(&logs)?;
    let console = if series_s { "series-s" } else { "series-x" };
    let line: Vec<String> = s.iter().map(|(k, v)| format!("{k}={v}")).collect();
    let mods_line = if mods.is_empty() {
        String::new()
    } else {
        println!("Beside this program, loaded in its place by Windows: {} (a mod, e.g. MFG Unlocker).", mods.join(", "));
        format!("# beside victory.exe (mods, loaded instead of Windows' own): {}\n", mods.join(" "))
    };
    let note_lines: String = dlss_note.lines().map(|l| format!("# {l}\n")).collect();
    for l in dlss_note.lines() {
        println!("{l}");
    }
    std::fs::write(&log, format!("# console={console} build=release switches: {}\n{mods_line}{note_lines}", line.join(" ")))
        .with_context(|| format!("writing {}", log.display()))?;
    println!("Log: {}", log.display());
    s.insert("VICTORY_LOG_FILE".to_owned(), log.to_string_lossy().into_owned());

    let leftover = leftovers(std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()));
    // SAFETY: the first thing this process does: no other thread of ours runs yet.
    unsafe {
        for k in leftover {
            std::env::remove_var(k);
        }
        for (k, v) in &s {
            std::env::set_var(k, v);
        }
    }
    keep_ram();
    Ok(Ready { exe, series_s, warmup_mark, preload_mark, log })
}

/// `VICTORY_KEEP_RAM_GB=<n>` (unset: nothing): a hard minimum of `n` GB for
/// this process's working set, so that Windows does not trim the game's
/// memory out to the page file under pressure. On a 32 GB PC the game
/// commits about 28 GB; when the PC ran low, Windows cut its working set
/// from 15 GB to 2 GB at once and the game ran at half speed for minutes
/// while it read its memory back from disk. Other programs are paged out
/// instead. Too large a number for the PC, and Windows refuses it (logged) —
/// and one it takes can still drive the PC out of memory: the minimum is
/// held even as the game's commit grows past what the PC can hold, its free
/// memory falls to nothing, host allocations begin to fail, and the title
/// dies of it (RTX 5070 12 GB, 31 GB RAM, 20 GB kept: the PC at 980 MB
/// free, 43 GB committed, 202 host allocations refused, and the title's own
/// code reading through a NULL pointer 4 minutes 49 seconds in;
/// #2464's reporter lost the device the same way, its 32 GB of page file
/// had kept the host's own allocations alive). So the maximum is left as
/// Windows keeps it by default: the memory manager may trim the set back
/// under pressure, where the old `QUOTA_LIMITS_HARDWS_MAX_DISABLE` here
/// forbade it and the process then claimed the whole PC. And while the game
/// runs, the PC's free memory is watched: under [`KEEP_RAM_DISARM_UNDER`],
/// the hard minimum is let go (logged), and Windows trims the game again as
/// it would without the switch, before the PC runs out. Once let go it
/// stays off, whatever the PC's memory does later: arming the two policies
/// against each other again would thrash the game's pages between them.
fn keep_ram() {
    let Some(gb) = std::env::var("VICTORY_KEEP_RAM_GB")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|gb| *gb > 0)
    else {
        return;
    };
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetProcessWorkingSetSizeEx(process: isize, min: usize, max: usize, flags: u32) -> i32;
        fn GetLastError() -> u32;
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }
    // QUOTA_LIMITS_HARDWS_MIN_ENABLE: the minimum is kept even under
    // pressure. The maximum stays soft (no QUOTA_LIMITS_HARDWS_MAX_DISABLE):
    // under pressure the memory manager may trim back to it.
    const FLAGS: u32 = 0x1;
    let min = gb << 30;
    // SAFETY: our own process's pseudo handle and plain sizes.
    let (ok, error) = unsafe {
        let ok = SetProcessWorkingSetSizeEx(GetCurrentProcess(), min, min, FLAGS) != 0;
        (ok, if ok { 0 } else { GetLastError() })
    };
    if ok {
        println!("Memory: at least {gb} GB of the game's memory is kept in RAM (VICTORY_KEEP_RAM_GB).");
        let mut status = MemoryStatusEx::zeroed();
        // SAFETY: our own buffer, its length set first, as the call expects.
        let asked = unsafe { GlobalMemoryStatusEx(&mut status) } != 0;
        let total_gb = if asked { status.total_phys >> 30 } else { 0 };
        if total_gb > 0 && gb * 2 > total_gb {
            let disarm_gb = KEEP_RAM_DISARM_UNDER >> 30;
            println!(
                "Memory: {gb} GB is past half of this PC's memory ({total_gb} GB). It is kept, but a hard minimum the PC cannot spare drives the PC's memory out, and the game dies of it; it is let go below {disarm_gb} GB free."
            );
        }
        watch_ram_disarm(min);
    } else {
        println!("Memory: Windows refused to keep {gb} GB in RAM (error {error}); running without it.");
    }
}

/// The PC's free memory under which the hard working-set minimum
/// (`VICTORY_KEEP_RAM_GB`) is let go: holding it past this point is what
/// drove the PC's memory to nothing and the game to its death (see
/// [`keep_ram`]). 2 GB: enough for the driver and the desktop to breathe,
/// far under the 15 GB the switch's own case protects.
const KEEP_RAM_DISARM_UNDER: usize = 2 << 30;

/// Whether the hard working-set minimum is let go at `free` bytes of the
/// PC's free memory ([`KEEP_RAM_DISARM_UNDER`]).
fn keep_ram_let_go(free: usize) -> bool {
    free < KEEP_RAM_DISARM_UNDER
}

/// What [`GlobalMemoryStatusEx`] fills (MEMORYSTATUSEX, x86-64 pointers).
#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: usize,
    avail_phys: usize,
    total_page_file: usize,
    avail_page_file: usize,
    total_virtual: usize,
    avail_virtual: usize,
    avail_extended_virtual: usize,
}

impl MemoryStatusEx {
    fn zeroed() -> Self {
        // SAFETY: plain integers, nothing to preserve.
        let mut status: Self = unsafe { std::mem::zeroed() };
        status.length = std::mem::size_of::<Self>() as u32;
        status
    }
}

/// Watches the PC's free memory while the hard working-set minimum
/// (`VICTORY_KEEP_RAM_GB`) is held, and lets it go before the PC runs out:
/// the game dies of something else first if the PC's memory is gone (see
/// [`keep_ram`]). Runs for the rest of the process; a failed spawn only
/// means no watching, and the switch works as it did.
fn watch_ram_disarm(min: usize) {
    std::thread::Builder::new()
        .name("victory-keep-ram".to_owned())
        .spawn(move || {
            unsafe extern "system" {
                fn GetCurrentProcess() -> isize;
                fn SetProcessWorkingSetSizeEx(process: isize, min: usize, max: usize, flags: u32) -> i32;
                fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
            }
            // QUOTA_LIMITS_HARDWS_MIN_DISABLE | QUOTA_LIMITS_HARDWS_MAX_DISABLE,
            // with the sizes kept as they were set.
            const UNSET_HARD: u32 = 0x4 | 0x8;
            loop {
                std::thread::sleep(std::time::Duration::from_secs(5));
                let mut status = MemoryStatusEx::zeroed();
                // SAFETY: our own buffer, its length set first.
                if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
                    continue;
                }
                if !keep_ram_let_go(status.avail_phys) {
                    continue;
                }
                // SAFETY: our own process's pseudo handle.
                let let_go =
                    unsafe { SetProcessWorkingSetSizeEx(GetCurrentProcess(), min, min, UNSET_HARD) != 0 };
                if let_go {
                    println!(
                        "Memory: the PC is under {} GB free: the hard working-set minimum of VICTORY_KEEP_RAM_GB is let go, and Windows trims the game as it would without it.",
                        KEEP_RAM_DISARM_UNDER >> 30
                    );
                }
                return;
            }
        })
        .ok();
}

/// What a plain `victory play` puts into the environment, for `shaders`, `warm` and
/// `preload` run on their own: several of these switches are part of the shader cache
/// key, so translations and pipelines made without them are not the ones a start looks for.
/// Only for a command typed in a plain shell, and there only the variables it did not set
/// itself: `play`, the F1 restart and the script launchers mark their prepared environment
/// with `VICTORY_MENU_PLAY`, and adding the switches such a table left out would key a cache
/// that its game does not use (a launcher that starts the game with `victory run` may leave
/// some out on purpose).
pub(crate) fn apply_defaults() {
    if std::env::var_os("VICTORY_MENU_PLAY").is_some() {
        return;
    }
    #[derive(clap::Parser)]
    struct Plain {
        #[command(flatten)]
        play: Play,
    }
    use clap::Parser;
    let Ok(home) = home() else { return };
    let menu = parse_menu(&std::fs::read_to_string(home.join("victory-settings.txt")).unwrap_or_default());
    let (s, _) = settings(&Plain::parse_from(["play"]).play, &menu, None);
    // SAFETY: before anything else is set up: no other thread of ours runs yet.
    unsafe {
        for (k, v) in s.iter().filter(|(k, _)| std::env::var_os(k).is_none()) {
            std::env::set_var(k, v);
        }
    }
}

/// A PowerShell word holding `text` as it is.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// The arguments the warm-up and the F1 menu's restarts start the title
/// again with (`VICTORY_MENU_ARGS`, after `& $env:VICTORY_MENU_PLAY` in PowerShell):
/// this start's own options, so those given on the command line (`--series-s`,
/// `--dlss`, `--framegen`, `--set` ...) are kept. Values saved in the F1 menu
/// still win over them, as at every start. A preload is not asked again.
fn restart_args(o: &Play) -> String {
    let mut args = vec!["play".to_owned(), "$env:VICTORY_MENU_EXE".to_owned()];
    if o.series_s {
        args.push("--series-s".to_owned());
    }
    args.extend(["--res".to_owned(), quoted(&o.res), "--dlss".to_owned(), quoted(&o.dlss)]);
    if let Some(x) = o.framegen {
        args.extend(["--framegen".to_owned(), x.to_string()]);
    }
    if o.framegen_ready && !o.no_framegen_ready {
        args.push("--framegen-ready".to_owned());
    }
    if o.no_screenshot {
        args.push("--noscreenshot".to_owned());
    }
    args.extend(["--fg-type".to_owned(), quoted(&o.fg_type), "--fps".to_owned(), o.fps.to_string()]);
    for more in &o.more {
        args.extend(["--set".to_owned(), quoted(more)]);
    }
    args.join(" ")
}

/// The `VICTORY_...` variables to clear: every one but the kept paths.
/// Names compare without case, as Windows reads them: a differently cased
/// leftover would survive the clearing and still answer the settings'
/// lookups.
fn leftovers(names: impl Iterator<Item = String>) -> Vec<String> {
    names.filter(|k| stale_switch(k)).collect()
}

/// After a start that went wrong in a window of its own (a double click):
/// the text stays until a key is pressed.
pub(crate) fn hold_window() {
    if std::io::stdin().is_terminal() {
        print!("Press Enter to close this window.");
        let _ = std::io::stdout().flush();
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hard working-set minimum is let go under [`KEEP_RAM_DISARM_UNDER`]
    /// of the PC's free memory, and not at it or above: 0 goes, a byte below
    /// it goes, the line itself and everything past it stays.
    #[test]
    fn the_hard_minimum_is_let_go_when_the_pc_runs_out() {
        assert!(keep_ram_let_go(0));
        assert!(keep_ram_let_go(KEEP_RAM_DISARM_UNDER - 1));
        assert!(!keep_ram_let_go(KEEP_RAM_DISARM_UNDER));
        assert!(!keep_ram_let_go(KEEP_RAM_DISARM_UNDER + 1));
        assert!(!keep_ram_let_go(usize::MAX));
    }

    #[test]
    fn startup_error_is_appended_to_the_play_log() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("play.log");
        std::fs::write(&log, "# settings\n").unwrap();
        let ready = Ready { exe: PathBuf::new(), series_s: false, warmup_mark: None, preload_mark: None, log };
        let error = anyhow::anyhow!("invalid TOML").context("loading configuration");

        ready.log_run_error(&error).unwrap();

        assert_eq!(
            std::fs::read_to_string(&ready.log).unwrap(),
            "# settings\nError: loading configuration: invalid TOML\n"
        );
    }

    #[test]
    fn clearing_the_shader_cache_leaves_the_translated_title() {
        let cache = std::env::temp_dir().join(format!("victory-clear-shaders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        for (file, bytes) in [("shaders/00/a.bin", 3), ("shaders/01/b.bin", 4), ("pipelines/known-pipelines.bin", 5), ("images/title.dll", 7)] {
            let path = cache.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, vec![0u8; bytes]).unwrap();
        }
        assert_eq!(clear_shaders_in(&cache).unwrap(), 12);
        assert!(!cache.join("shaders").exists());
        assert!(!cache.join("pipelines").exists());
        assert!(cache.join("images/title.dll").is_file());
        // Again, with nothing left to clear.
        assert_eq!(clear_shaders_in(&cache).unwrap(), 0);
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn shaders_of_another_translator_are_deleted_once() {
        let cache = std::env::temp_dir().join(format!("victory-stale-shaders-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        let put = |file: &str, bytes: usize| {
            let path = cache.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, vec![0u8; bytes]).unwrap();
        };
        // A cache from before the mark: translated shaders and compiled host
        // pipeline artifacts are deleted; the title's pipeline book and
        // translated image stay so `preload` can rebuild host pipelines.
        put("shaders/00/a.bin", 4);
        put("pipelines/host-pipelines.bin", 6);
        put("pipelines/host-pipelines.next", 2);
        put("pipelines/host-pipelines.lock", 0);
        put("pipelines/host-pipelines.tmp-1", 3);
        put("pipelines/adapters/gpu0/host-pipelines.bin", 8);
        put("pipelines/warm-done.txt", 5);
        put("pipelines/warm-bad.txt", 1);
        let book = [
            "pipelines/known-pipelines.bin",
            "pipelines/known-shaders.bin",
            "pipelines/early-pipelines.txt",
            "pipelines/slow-pipelines.txt",
            "pipelines/static-samplers.txt",
        ];
        for file in book {
            put(file, 9);
        }
        put("images/title.dll", 7);
        assert_eq!(clear_stale_in(&cache, "new 1").unwrap(), Some(29));
        assert!(!cache.join("shaders").exists());
        for gone in [
            "pipelines/host-pipelines.bin",
            "pipelines/host-pipelines.next",
            "pipelines/host-pipelines.lock",
            "pipelines/host-pipelines.tmp-1",
            "pipelines/adapters",
            "pipelines/warm-done.txt",
            "pipelines/warm-bad.txt",
        ] {
            assert!(!cache.join(gone).exists(), "{gone} should be deleted");
        }
        for kept in book {
            assert!(cache.join(kept).is_file(), "{kept} should be kept");
        }
        assert!(cache.join("images/title.dll").is_file());
        // The pipelines a preload warms are named by what they hold: kept.
        assert!(cache.join("pipelines/known-pipelines.bin").is_file());
        // The same translator: what it made is kept.
        put("shaders/00/b.bin", 4);
        put("pipelines/adapters/gpu0/host-pipelines.bin", 8);
        assert_eq!(clear_stale_in(&cache, "new 1").unwrap(), None);
        assert!(cache.join("shaders/00/b.bin").is_file());
        assert!(cache.join("pipelines/adapters/gpu0/host-pipelines.bin").is_file());
        // Another one: deleted again, the pipeline book still kept, and the mark names it.
        assert_eq!(clear_stale_in(&cache, "newer 1").unwrap(), Some(12));
        for kept in book {
            assert!(cache.join(kept).is_file(), "{kept} should survive a second translator change");
        }
        assert_eq!(std::fs::read_to_string(cache.join(TRANSLATOR_MARK)).unwrap(), "newer 1");
        // Only the pipeline book present (no stale artifacts): nothing deleted, mark written.
        let _ = std::fs::remove_file(cache.join(TRANSLATOR_MARK));
        assert_eq!(clear_stale_in(&cache, "newest 1").unwrap(), None);
        assert_eq!(std::fs::read_to_string(cache.join(TRANSLATOR_MARK)).unwrap(), "newest 1");
        for kept in book {
            assert!(cache.join(kept).is_file());
        }
        // No cache yet: nothing to delete, the mark is written.
        let _ = std::fs::remove_dir_all(&cache);
        assert_eq!(clear_stale_in(&cache, "new 1").unwrap(), None);
        assert!(cache.join(TRANSLATOR_MARK).is_file());
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn an_unsuccessful_preload_is_retried_on_the_next_start() {
        use std::os::windows::process::ExitStatusExt;
        use std::process::ExitStatus;

        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("launcher");
        std::fs::write(&program, b"test launcher").unwrap();
        let mark = warmup_mark(dir.path(), &program).unwrap();
        assert!(!mark.exists());

        finish_preload(Err(std::io::ErrorKind::NotFound.into()), Some(&mark), 0.0, "");
        assert_eq!(warmup_mark(dir.path(), &program).as_deref(), Some(mark.as_path()));

        finish_preload(Ok(ExitStatus::from_raw(1)), Some(&mark), 0.0, "");
        assert_eq!(warmup_mark(dir.path(), &program).as_deref(), Some(mark.as_path()));

        finish_preload(Ok(ExitStatus::from_raw(0)), Some(&mark), 0.0, "");
        assert!(mark.is_file());
        assert!(warmup_mark(dir.path(), &program).is_none());
    }

    /// The default bindings are written where there is no file, and a file that is there is
    /// kept as it is, whatever it holds: also an empty one, and a folder of that name.
    #[test]
    fn the_default_bindings_are_never_written_over_a_file_that_is_there() {
        let home = std::env::temp_dir().join(format!("victory-default-bindings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let file = home.join("bindings.ini");
        default_bindings(&file).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), MNK_BINDINGS);
        for own in ["Y = E\nSensitivity = 0.3\n", ""] {
            std::fs::write(&file, own).unwrap();
            default_bindings(&file).expect("a file already there is not an error");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), own);
        }
        // no folder to write in: an error, and nothing made
        let nowhere = home.join("gone").join("bindings.ini");
        assert!(default_bindings(&nowhere).is_err());
        assert!(!nowhere.exists());
        let _ = std::fs::remove_dir_all(&home);
    }

    fn options() -> Play {
        Play {
            exe: None,
            series_s: false,
            res: "1440".to_owned(),
            dlss: "quality".to_owned(),
            framegen: None,
            framegen_ready: false,
            no_framegen_ready: false,
            no_screenshot: false,
            fg_type: "auto".to_owned(),
            fps: 1000,
            more: Vec::new(),
            preload: false,
            preload_all: false,
            preload_only: false,
        }
    }

    /// The clearing takes every `VICTORY_...` variable however it is
    /// cased, and leaves the kept paths: Windows reads the names without
    /// case, so `victory_framegen` would answer a `VICTORY_FRAMEGEN`
    /// lookup and survive the settings.
    #[test]
    fn a_differently_cased_victory_leftover_is_cleared_too() {
        let names = [
            "victory_framegen",
            "Victory_Fps",
            "VICTORY_GAME_DIR",
            "OTHER_VICTORY",
            "victory_lowercase",
        ];
        let gone = leftovers(names.into_iter().map(String::from));
        assert_eq!(
            gone,
            ["victory_framegen", "Victory_Fps", "victory_lowercase"]
        );
    }

    #[test]
    fn restart_arguments_keep_the_title_path_out_of_powershell_source() {
        let launcher = Path::new(r"C:\Player’s files\victory.exe");
        let title = Path::new(r"D:\Jeux 雪\Player's game.exe");
        let mut settings = BTreeMap::new();
        for (ready, disabled) in [(false, false), (true, false), (true, true)] {
            let o = Play {
                framegen_ready: ready,
                no_framegen_ready: disabled,
                no_screenshot: false,
                ..options()
            };
            set_restart(&mut settings, launcher, title, &o);
            assert_eq!(Path::new(&settings["VICTORY_MENU_PLAY"]), launcher);
            assert_eq!(Path::new(&settings["VICTORY_MENU_EXE"]), title);
            assert_eq!(
                Path::new(&settings["VICTORY_MENU_CWD"]),
                std::env::current_dir().unwrap()
            );
            let args = &settings["VICTORY_MENU_ARGS"];
            assert!(args.starts_with("play $env:VICTORY_MENU_EXE "));
            assert_eq!(
                args.split_whitespace().any(|arg| arg == "--framegen-ready"),
                ready && !disabled
            );
        }
    }

    #[test]
    fn a_restart_keeps_the_options_of_the_command_line() {
        use clap::Parser;
        #[derive(clap::Parser)]
        struct Line {
            #[command(flatten)]
            play: Play,
        }
        let first = [
            "x", "--series-s", "--dlss", "performance", "--framegen", "2", "--fg-type", "dlss", "--set", "VICTORY_MFG_UNLOCKER=1", "--set",
            "VICTORY_X=a b's", "--preload",
        ];
        let o = Line::try_parse_from(first).unwrap().play;
        let args = restart_args(&o);
        assert_eq!(
            args,
            r"play $env:VICTORY_MENU_EXE --series-s --res '1440' --dlss 'performance' --framegen 2 --fg-type 'dlss' --fps 1000 --set 'VICTORY_MFG_UNLOCKER=1' --set 'VICTORY_X=a b''s'"
        );
        // Read back as PowerShell reads it: the same options again, and no preload.
        let mut words: Vec<String> = Vec::new();
        let (mut word, mut open, mut chars) = (String::new(), false, args.chars().peekable());
        while let Some(c) = chars.next() {
            match c {
                '\'' if open && chars.peek() == Some(&'\'') => {
                    word.push('\'');
                    chars.next();
                }
                '\'' => open = !open,
                ' ' if !open => words.push(std::mem::take(&mut word)),
                _ => word.push(c),
            }
        }
        words.push(word);
        assert_eq!(words[1], "$env:VICTORY_MENU_EXE");
        let again = Line::try_parse_from(std::iter::once("x".to_owned()).chain(words.into_iter().skip(2))).unwrap().play;
        assert_eq!(restart_args(&again), args);
        assert!(o.preload && !again.preload);
        let plain = Line::try_parse_from(["x"]).unwrap().play;
        assert_eq!(
            restart_args(&plain),
            r"play $env:VICTORY_MENU_EXE --res '1440' --dlss 'quality' --fg-type 'auto' --fps 1000"
        );
    }

    #[test]
    fn the_verbatim_prefix_goes_and_a_share_keeps_its_server() {
        let plain = |p: &str| without_verbatim_prefix(Path::new(p));
        assert_eq!(
            plain(r"\\?\C:\Games\GTA6\game_scarlett_master.exe"),
            Path::new(r"C:\Games\GTA6\game_scarlett_master.exe")
        );
        // What `canonicalize` gives a title on a network share or mapped drive: still a share.
        assert_eq!(
            plain(r"\\?\UNC\nas\games\GTA6\game_scarlett_master.exe"),
            Path::new(r"\\nas\games\GTA6\game_scarlett_master.exe")
        );
        assert_eq!(
            plain(r"D:\dump\game_scarlett_master.exe"),
            Path::new(r"D:\dump\game_scarlett_master.exe")
        );
    }

    #[test]
    fn play_keeps_the_storage_paths_when_resetting_switches() {
        for name in ["VICTORY_HOME", "VICTORY_Home", "VICTORY_CACHE_DIR", "VICTORY_DATA_DIR"] {
            assert!(!stale_switch(name), "{name}");
        }
        assert!(stale_switch("VICTORY_PRELOAD"));
        assert!(stale_switch("VICTORY_LOG_FILE"));
    }

    #[test]
    fn a_plain_start_is_the_launchers() {
        let dir = Path::new(r"C:\nvidia");
        let (s, series_s) = settings(&options(), &[], Some(dir));
        assert!(!series_s);
        // the Series X leaves the targets' room to the layer
        assert_eq!(s.get("VICTORY_CARD_ROOM_FOR_TARGETS_MB"), None);
        for (k, v) in SETTINGS {
            assert_eq!(s.get(*k).map(String::as_str), Some(*v), "{k}");
        }
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!(get("VICTORY_NATIVE_1440P"), Some("1"));
        assert_eq!((get("VICTORY_DLSS"), get("VICTORY_DLSS_MODE")), (Some("1"), Some("quality")));
        assert_eq!(get("VICTORY_STREAMLINE_DIR"), Some(r"C:\nvidia"));
        // frame generation off and not made ready: no swap chain of Streamline's, no memory held back
        assert!(!s.contains_key("VICTORY_FRAMEGEN") && !s.contains_key("VICTORY_FRAMEGEN_X"));
        assert!(!s.contains_key("VICTORY_FSR_FRAMEGEN") && !s.contains_key("VICTORY_TEXTURE_ROOM_PERCENT"));
        // ready, off, with a little memory held back for it, when asked
        let mut o = options();
        o.framegen_ready = true;
        let (s, _) = settings(&o, &[], Some(dir));
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!((get("VICTORY_FRAMEGEN"), get("VICTORY_FRAMEGEN_X")), (Some("1"), Some("0")));
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("86"));
        assert_eq!(get("VICTORY_FRAMEGEN_ROOM_RESERVE"), Some("1"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("1000"));
        assert_eq!((get("VICTORY_MENU_DLSS"), get("VICTORY_MENU_FRAMEGEN")), (Some("quality"), Some("0")));
        assert_eq!((get("VICTORY_MENU_CONSOLE"), get("VICTORY_MENU_FPS")), (Some("series-x"), Some("1000")));
    }

    /// With no upscaler (`--dlss off`, what `docs/linux-proton.md` tells Linux users to run) the
    /// cap is still asked for: nothing else would ask, and the line stayed at `line_for`.
    #[test]
    fn no_upscaler_still_holds_memory_back_for_the_texture_line() {
        let mut o = options();
        o.dlss = "off".to_owned();
        o.no_framegen_ready = true;
        let (s, _) = settings(&o, &[], None);
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("86"));
        assert_eq!(get("VICTORY_FRAMEGEN_ROOM_RESERVE"), Some("1"));
        // No swap chain of Streamline's and no frames made ahead: only the line is asked for.
        assert!(!s.contains_key("VICTORY_FRAMEGEN") && !s.contains_key("VICTORY_FRAMEGEN_X"));
        // With an upscaler on, the plain start is unchanged: it is the launcher's.
        let (with, _) = settings(&options(), &[], Some(Path::new(r"C:\nvidia")));
        assert!(!with.contains_key("VICTORY_TEXTURE_ROOM_PERCENT"));
    }

    #[test]
    fn sampled_eviction_uses_the_adapter_unless_overridden() {
        let key = "VICTORY_SAMPLED_EVICT";
        let mut o = options();
        let (plain, _) = settings(&o, &[], None);
        assert_eq!(plain.get("VICTORY_SAMPLED_MARKS").map(String::as_str), Some("1"));
        assert!(!plain.contains_key(key));
        let menu = [(key.to_owned(), "0".to_owned())];
        assert_eq!(settings(&o, &menu, None).0[key], "0");
        o.more.push(format!("{key}=1"));
        assert_eq!(settings(&o, &menu, None).0[key], "1");
    }

    #[test]
    fn a_book_without_made_pipelines_is_preloaded() {
        let dir = std::env::temp_dir().join(format!("victory-needs-pipelines-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("adapters/gpu0")).unwrap();
        // No book: nothing to make.
        assert!(!needs_pipelines(&dir));
        std::fs::write(dir.join("known-pipelines.bin"), [1u8; 8]).unwrap();
        assert!(needs_pipelines(&dir));
        std::fs::write(dir.join("adapters/gpu0/host-pipelines.bin"), [1u8; 8]).unwrap();
        assert!(!needs_pipelines(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_nvidias_files_there_is_no_dlss() {
        let (s, _) = settings(&options(), &[], None);
        let get = |k: &str| s.get(k).map(String::as_str);
        assert!(!s.contains_key("VICTORY_DLSS") && !s.contains_key("VICTORY_FRAMEGEN"));
        assert_eq!(get("VICTORY_MENU_DLSS"), Some("off"));
        // nor FSR 3 frame generation, off and not made ready
        assert!(!s.contains_key("VICTORY_FSR_FRAMEGEN") && !s.contains_key("VICTORY_FRAMEGEN_X"));
        // No upscaler and no frame generation, which is this test's subject: the line is still
        // asked for. Not part of the Streamline path — it is the memory the texture queue holds
        // back on its own, and with no upscaler it used to stay at `line_for`.
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("86"));
        assert_eq!(get("VICTORY_FRAMEGEN_ROOM_RESERVE"), Some("1"));
        assert_eq!(get("VICTORY_MENU_FG_TYPE"), Some("auto"));
        // nor when asked: made ready without DLSS, the title's own FidelityFX check stopped the
        // game (#331, #459)
        let mut o = options();
        o.framegen_ready = true;
        let (s, _) = settings(&o, &[], None);
        assert!(!s.contains_key("VICTORY_FSR_FRAMEGEN") && !s.contains_key("VICTORY_FRAMEGEN_X"));
    }

    #[test]
    fn saved_dlss_is_shown_even_when_the_download_failed() {
        let mut o = options();
        o.dlss = "off".into();
        let menu = parse_menu("VICTORY_MENU_DLSS=quality\r\nVICTORY_MENU_DLSS=balanced\r\n");
        let (missing, _) = settings(&o, &menu, None);
        assert_eq!(missing["VICTORY_MENU_DLSS"], "balanced");
        assert!(!missing.contains_key("VICTORY_DLSS"));
        assert!(!missing.contains_key("VICTORY_DLSS_MODE"));
        let (installed, _) = settings(&o, &menu, Some(Path::new("sdk")));
        assert_eq!(installed["VICTORY_DLSS_MODE"], "balanced");
        assert_eq!(installed["VICTORY_DLSS"], "1");
    }

    #[test]
    fn a_dlss_mode_override_is_reported_when_it_masks_the_menu_choice() {
        let mut o = options();
        let menu = parse_menu("VICTORY_MENU_DLSS=balanced\r\nVICTORY_DLSS_MODE=performance\r\n");
        let sdk = Some(Path::new("sdk"));
        let (settings_from_file, _) = settings(&o, &menu, sdk);
        assert_eq!(
            settings_from_file.get(DLSS_NOTE).map(String::as_str),
            Some("DLSS uses performance for this run. VICTORY_DLSS_MODE from victory-settings.txt overrides the F1 choice (balanced)."),
        );

        o.more = vec!["VICTORY_DLSS_MODE = quality".to_owned()];
        let (settings_with_override, _) = settings(&o, &menu, sdk);
        assert_eq!(settings_with_override["VICTORY_MENU_DLSS"], "balanced");
        assert_eq!(settings_with_override["VICTORY_DLSS_MODE"], "quality");
        assert_eq!(
            settings_with_override.get(DLSS_NOTE).map(String::as_str),
            Some("DLSS uses quality for this run. VICTORY_DLSS_MODE from --set overrides the F1 choice (balanced)."),
        );
        assert!(!settings(&o, &menu, None).0.contains_key(DLSS_NOTE));

        o.more.push("VICTORY_DLSS_MODE=BALANCED".to_owned());
        assert!(!settings(&o, &menu, sdk).0.contains_key(DLSS_NOTE));
    }

    #[test]
    fn experimental_fsr4_uses_pc_upscaling_without_streamline() {
        let mut options = options();
        options.fg_type = "fsr4".to_owned();
        options.framegen = Some(2);
        let (settings, _) = settings(&options, &[], None);
        assert_eq!(settings["VICTORY_PC_FSR"], "1");
        assert_eq!(settings["VICTORY_FSR_FRAMEGEN"], "4");
        assert_eq!(settings["VICTORY_DLSS_MODE"], "quality");
        assert_eq!(settings["VICTORY_MENU_FRAMEGEN"], "2");
        assert!(!settings.contains_key("VICTORY_DLSS"));
        assert!(!settings.contains_key("VICTORY_FRAMEGEN"));
    }

    #[test]
    fn what_dlss_off_turns_off_is_said() {
        let note = |o: &Play, menu: &str, dir: Option<&Path>| settings(o, &parse_menu(menu), dir).0.remove(DLSS_NOTE);
        let mut o = options();
        assert_eq!(note(&o, "", None), None);
        (o.series_s, o.framegen, o.dlss) = (true, Some(2), "performance".to_owned());
        // (this fork starts Series S at 720 whatever was asked: nothing is set back, round 25)
        let said = note(&o, "", None).unwrap();
        assert!(said.contains("FRAME GEN OFF") && !said.contains("SERIES S PICTURE"), "{said}");
        // with the smaller sizes given back, the size set back is said too
        let mut below = o.clone();
        below.more = vec!["VICTORY_S_RES_BELOW_720=1".to_owned()];
        let said = note(&below, "", None).unwrap();
        assert!(said.contains("FRAME GEN OFF") && said.contains("SERIES S PICTURE"), "{said}");
        assert_eq!(note(&o, "", Some(Path::new("x"))), None);
        // DLSS off chosen, at the game's own 720: only frame generation is lost
        let said = note(&o, "VICTORY_MENU_DLSS=off\r\nVICTORY_MENU_S_RES=720\r\n", Some(Path::new("x"))).unwrap();
        assert!(said.contains("FRAME GEN OFF") && !said.contains("SERIES S PICTURE"), "{said}");
    }

    #[test]
    fn fsr_chosen_leaves_dlss_frame_generation_unasked() {
        let mut o = options();
        o.framegen = Some(3);
        let menu = parse_menu("VICTORY_MENU_FG_TYPE=fsr\r\n");
        let (s, _) = settings(&o, &menu, Some(Path::new("x")));
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!((get("VICTORY_DLSS"), get("VICTORY_FRAMEGEN")), (Some("1"), None));
        assert_eq!((get("VICTORY_FSR_FRAMEGEN"), get("VICTORY_FRAMEGEN_X")), (Some("1"), Some("3")));
        assert_eq!((get("VICTORY_MENU_FG_TYPE"), get("VICTORY_MENU_FRAMEGEN")), (Some("fsr"), Some("3")));
        // dlss: no FSR 3
        o.fg_type = "dlss".to_owned();
        let (s, _) = settings(&o, &[], Some(Path::new("x")));
        assert_eq!((s.get("VICTORY_FRAMEGEN").map(String::as_str), s.get("VICTORY_FSR_FRAMEGEN")), (Some("1"), None));
    }

    #[test]
    fn dlaa_does_not_enable_fsr_frame_generation() {
        // DLAA runs at native resolution (scale 1.0), not upscaling; FSR 3 frame generation
        // crashes without DLSS upscaling (0x80000003 at +0x2219650, #663).
        let mut o = options();
        o.dlss = "dlaa".to_owned();
        o.framegen = Some(3);
        let (s, _) = settings(&o, &[], Some(Path::new("x")));
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!(get("VICTORY_DLSS"), Some("1"));
        assert_eq!(get("VICTORY_DLSS_MODE"), Some("dlaa"));
        // FSR 3 must not be set: DLAA is not upscaling
        assert!(!s.contains_key("VICTORY_FSR_FRAMEGEN"));
        // DLSS frame generation itself is fine with DLAA
        assert_eq!(get("VICTORY_FRAMEGEN"), Some("1"));
    }

    #[test]
    fn what_the_menu_saved_goes_over_the_options() {
        let menu = parse_menu(
            "# Saved by the F1 menu\r\nVICTORY_MENU_FRAMEGEN=6\r\nVICTORY_MENU_CONSOLE=series-s\r\n\
             VICTORY_MENU_DLSS=performance\r\nVICTORY_MENU_FPS=60\r\nVICTORY_BVH_BUILDER=\r\n\
             VICTORY_AMBIENT=0.5\r\nVICTORY_EARLY_DEPTH=\r\nnot a setting=1\r\n",
        );
        let (s, series_s) = settings(&options(), &menu, Some(Path::new("x")));
        let get = |k: &str| s.get(k).map(String::as_str);
        assert!(series_s);
        // the Series S profile has no picture size of its own
        assert_eq!(get("VICTORY_NATIVE_1440P"), None);
        // (the saved performance mode is 540 on Series S: this fork starts at 720, quality)
        assert_eq!((get("VICTORY_DLSS_MODE"), get("VICTORY_FRAMEGEN_X")), (Some("quality"), Some("6")));
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("80"));
        // the Series S keeps 1,536 MB for render targets, not the layer's 3,072
        assert_eq!(get("VICTORY_CARD_ROOM_FOR_TARGETS_MB"), Some("1536"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("16667"));
        // a switch with a value is set, an empty one unset; the menu's own choices are not switches
        assert_eq!((get("VICTORY_AMBIENT"), get("VICTORY_EARLY_DEPTH")), (Some("0.5"), None));
        assert_eq!(get("VICTORY_BVH_BUILDER"), None);
        assert_eq!(get("VICTORY_MENU_FRAMEGEN"), Some("6"));
    }

    #[test]
    fn the_series_s_picture_sets_the_scene() {
        let get = |s: &BTreeMap<String, String>, k: &str| s.get(k).cloned();
        let s_menu = |more: &str| parse_menu(&format!("VICTORY_MENU_CONSOLE=series-s\r\n{more}"));
        // In this fork a Series S start is never under 720 (round 25): a smaller size or a
        // DLSS mode that means one starts at 720 with DLSS quality.
        for more in [
            "VICTORY_MENU_DLSS=balanced\r\n",
            "VICTORY_MENU_DLSS=quality\r\nVICTORY_MENU_S_RES=540\r\n",
            "VICTORY_MENU_DLSS=performance\r\n",
            "VICTORY_MENU_DLSS=quality\r\nVICTORY_MENU_S_RES=360\r\n",
        ] {
            let (s, _) = settings(&options(), &s_menu(more), Some(Path::new("x")));
            assert_eq!(get(&s, "VICTORY_MENU_S_RES").as_deref(), Some("720"), "{more}");
            assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("quality"), "{more}");
            assert_eq!(get(&s, "VICTORY_MENU_DLSS").as_deref(), Some("quality"), "{more}");
        }
        let mut o = options();
        (o.series_s, o.dlss) = (true, "performance".to_owned());
        let (s, _) = settings(&o, &[], Some(Path::new("x")));
        assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("quality"));
        // `VICTORY_S_RES_BELOW_720=1` gives the smaller sizes back, as upstream has them.
        let below = |more: &str| s_menu(&format!("VICTORY_S_RES_BELOW_720=1\r\n{more}"));
        // not saved yet: the DLSS mode's size, and the mode as it was
        let (s, _) = settings(&options(), &below("VICTORY_MENU_DLSS=balanced\r\n"), Some(Path::new("x")));
        assert_eq!(get(&s, "VICTORY_MENU_S_RES").as_deref(), Some("626"));
        assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("balanced"));
        // 540 with DLSS: its performance mode, whatever the DLSS line held
        let (s, _) = settings(&options(), &below("VICTORY_MENU_DLSS=quality\r\nVICTORY_MENU_S_RES=540\r\n"), Some(Path::new("x")));
        assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("performance"));
        assert_eq!(get(&s, "VICTORY_MENU_DLSS").as_deref(), Some("performance"));
        assert_eq!(get(&s, "VICTORY_FSR_PATH"), None);
        // 360 with DLSS: ultra performance
        let (s, _) = settings(&options(), &below("VICTORY_MENU_DLSS=quality\r\nVICTORY_MENU_S_RES=360\r\n"), Some(Path::new("x")));
        assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("ultraperformance"));
        assert_eq!(get(&s, "VICTORY_MENU_S_RES").as_deref(), Some("360"));
        // no DLAA on Series S (its game stops at that scene size): 720 at quality, from the
        // DLSS line, a 1080 saved before, or --dlss dlaa
        for more in ["VICTORY_MENU_DLSS=dlaa\r\n", "VICTORY_MENU_DLSS=dlaa\r\nVICTORY_MENU_S_RES=1080\r\n"] {
            let (s, _) = settings(&options(), &s_menu(more), Some(Path::new("x")));
            assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("quality"), "{more}");
            assert_eq!((get(&s, "VICTORY_MENU_S_RES").as_deref(), get(&s, "VICTORY_MENU_DLSS").as_deref()), (Some("720"), Some("quality")));
        }
        let mut o = options();
        (o.series_s, o.dlss) = (true, "dlaa".to_owned());
        let (s, series_s) = settings(&o, &[], Some(Path::new("x")));
        assert!(series_s);
        assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("quality"));
        // Series X keeps it
        let (s, _) = settings(&options(), &parse_menu("VICTORY_MENU_DLSS=dlaa\r\n"), Some(Path::new("x")));
        assert_eq!(get(&s, "VICTORY_DLSS_MODE").as_deref(), Some("dlaa"));
        // without DLSS (off, or no NVIDIA files): the game's 720, never the title's FidelityFX path
        for (more, dir) in [("VICTORY_MENU_DLSS=off\r\nVICTORY_MENU_S_RES=540\r\n", Some(Path::new("x"))), ("VICTORY_MENU_S_RES=540\r\n", None)] {
            let (s, _) = settings(&options(), &s_menu(more), dir);
            assert_eq!((get(&s, "VICTORY_DLSS"), get(&s, "VICTORY_FSR_PATH"), get(&s, "VICTORY_DLSS_MODE")), (None, None, None));
            assert_eq!(get(&s, "VICTORY_MENU_S_RES").as_deref(), Some("720"));
        }
        // 720 without DLSS: the game as it is
        let (s, _) = settings(&options(), &s_menu("VICTORY_MENU_DLSS=off\r\nVICTORY_MENU_S_RES=720\r\n"), None);
        assert_eq!((get(&s, "VICTORY_FSR_PATH"), get(&s, "VICTORY_DLSS_MODE")), (None, None));
        // Series X: the Series S size changes nothing
        let (s, series_s) = settings(&options(), &parse_menu("VICTORY_MENU_S_RES=540\r\n"), Some(Path::new("x")));
        assert!(!series_s);
        assert_eq!((get(&s, "VICTORY_DLSS_MODE").as_deref(), get(&s, "VICTORY_FSR_PATH")), (Some("quality"), None));
    }

    #[test]
    fn noscreenshot_turns_the_key_off_over_the_menu_and_survives_a_restart() {
        // not asked: the switch is left alone (the layer's default is on)
        let (s, _) = settings(&options(), &[], None);
        assert_eq!(s.get("VICTORY_SHOT_KEY"), None);
        assert!(!restart_args(&options()).contains("--noscreenshot"));
        let mut o = options();
        o.no_screenshot = true;
        // over what the menu saved
        let (s, _) = settings(&o, &parse_menu("VICTORY_SHOT_KEY=1\r\n"), None);
        assert_eq!(s.get("VICTORY_SHOT_KEY").map(String::as_str), Some("0"));
        assert!(restart_args(&o).contains("--noscreenshot"));
        // a `--set` of the switch itself is the last word
        o.more = vec!["VICTORY_SHOT_KEY=1".to_owned()];
        let (s, _) = settings(&o, &[], None);
        assert_eq!(s.get("VICTORY_SHOT_KEY").map(String::as_str), Some("1"));
    }

    #[test]
    fn options_and_set_are_applied() {
        let mut o = options();
        (o.res, o.dlss, o.framegen, o.fps) = ("1080to1440".to_owned(), "off".to_owned(), Some(4), 30);
        o.more = vec!["VICTORY_AMBIENT=0".to_owned(), "VICTORY_NEW = 2".to_owned()];
        let (s, _) = settings(&o, &[], Some(Path::new("x")));
        let get = |k: &str| s.get(k).map(String::as_str);
        assert_eq!((get("VICTORY_RENDER_1080P"), get("VICTORY_NATIVE_1440P")), (Some("1"), None));
        // no DLSS, so no frame generation either
        assert_eq!((get("VICTORY_DLSS"), get("VICTORY_FRAMEGEN")), (None, None));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("33333"));
        assert_eq!((get("VICTORY_AMBIENT"), get("VICTORY_NEW")), (Some("0"), Some("2")));
    }

    /// `--set` goes over the menu file, its `VICTORY_MENU_...` choices included: the fps it
    /// names is the one the frame interval is made from and the one the menu shows after.
    /// A later `--set` wins over an earlier one, spaces around the key and value aside.
    #[test]
    fn set_overrides_the_fps_the_menu_saved() {
        let mut o = options();
        o.more = vec!["VICTORY_MENU_FPS=60".to_owned(), " VICTORY_MENU_FPS = 30 ".to_owned()];
        let menu = parse_menu("VICTORY_MENU_FPS=120\r\n");
        let (s, _) = settings(&o, &menu, Some(Path::new(r"C:\nvidia")));
        assert_eq!(s["VICTORY_FRAME_INTERVAL_US"], "33333");
        assert_eq!(s["VICTORY_MENU_FPS"], "30");
    }

    /// A console `--set` goes over the profile the options chose, and over the file's
    /// choice: Series X on a `--series-s` start is the Series X picture.
    #[test]
    fn set_console_overrides_the_series_s_profile() {
        let mut o = options();
        (o.series_s, o.more) = (true, vec!["VICTORY_MENU_CONSOLE=series-x".to_owned()]);
        let menu = parse_menu("VICTORY_MENU_CONSOLE=series-s\r\n");
        let (s, series_s) = settings(&o, &menu, Some(Path::new("x")));
        assert!(!series_s);
        assert_eq!(s["VICTORY_MENU_CONSOLE"], "series-x");
        // The Series X scene knobs, which the Series S profile leaves out.
        assert_eq!(s["VICTORY_NATIVE_1440P"], "1");
    }

    /// A `--set` the filters would not take changes nothing: the start is the one without it.
    #[test]
    fn an_invalid_set_menu_value_falls_back_as_before() {
        let dir = Path::new(r"C:\nvidia");
        let (plain, _) = settings(&options(), &[], Some(dir));
        let mut o = options();
        o.more = vec!["VICTORY_MENU_RES=bogus".to_owned()];
        let (s, _) = settings(&o, &[], Some(dir));
        assert_eq!(s, plain);
    }

    /// A `--set` value the filters would not take is as if absent: it does not mask the
    /// menu file's choice, nor an earlier `--set` of the same key.
    #[test]
    fn an_invalid_set_value_does_not_mask_the_saved_one() {
        let dir = Path::new(r"C:\nvidia");
        // The file's 4k, not the option's 1440: `4k` turns no knob, `1440` sets this one.
        let menu = parse_menu("VICTORY_MENU_RES=4k\r\n");
        let (from_file, _) = settings(&options(), &menu, Some(dir));
        assert_eq!(from_file.get("VICTORY_NATIVE_1440P"), None);
        let mut o = options();
        o.more = vec!["VICTORY_MENU_RES=bogus".to_owned()];
        let (s, _) = settings(&o, &menu, Some(dir));
        assert_eq!(s, from_file, "a rejected --set must leave the file's value in force");
        // The last `--set` the filters take stays in force over the file.
        o.more = vec![
            "VICTORY_MENU_RES=1080to1440".to_owned(),
            "VICTORY_MENU_RES=bogus".to_owned(),
        ];
        let (s, _) = settings(&o, &menu, Some(dir));
        assert_eq!(s["VICTORY_RENDER_1080P"], "1");
        assert_eq!(s.get("VICTORY_NATIVE_1440P"), None);
    }

    #[test]
    fn an_explicit_texture_room_limit_is_not_marked_as_a_frame_generation_reserve() {
        let mut o = options();
        o.more = vec!["VICTORY_TEXTURE_ROOM_PERCENT=92".to_owned()];
        let (s, _) = settings(&o, &[], Some(Path::new(r"C:\nvidia")));
        assert_eq!(s.get("VICTORY_TEXTURE_ROOM_PERCENT").map(String::as_str), Some("92"));
        assert!(!s.contains_key("VICTORY_FRAMEGEN_ROOM_RESERVE"));
    }

    /// AMD's files are offered only to cards without DLSS Frame Generation (or FSR 3 chosen).
    #[test]
    fn cards_with_dlss_frame_generation() {
        use victory_hle::streamline::dlss_framegen_card as fg;
        assert!(fg("NVIDIA GeForce RTX 5070") && fg("NVIDIA GeForce RTX 4070 SUPER") && fg("NVIDIA GeForce RTX 5090 Laptop GPU"));
        assert!(!fg("NVIDIA GeForce RTX 3080 Ti") && !fg("NVIDIA GeForce RTX 2060") && !fg("NVIDIA GeForce GTX 1080"));
        assert!(!fg("AMD Radeon RX 7900 XTX") && !fg("Intel(R) Arc(TM) A770 Graphics") && !fg(""));
        // Workstation cards: the name says the generation, not the number (#312).
        assert!(fg("NVIDIA RTX PRO 4000 Blackwell SFF Edition") && fg("NVIDIA RTX PRO 6000 Blackwell Workstation Edition"));
        assert!(fg("NVIDIA RTX 2000 Ada Generation") && fg("NVIDIA RTX 6000 Ada Generation") && fg("NVIDIA RTX 3500 Ada Generation Laptop GPU"));
        assert!(!fg("Quadro RTX 5000") && !fg("NVIDIA Quadro RTX 4000") && !fg("NVIDIA RTX A4500") && !fg("NVIDIA RTX A500 Laptop GPU"));
    }

    #[test]
    fn rtx_generations_from_names() {
        use victory_hle::streamline::rtx_generation as rg;
        assert_eq!(rg("NVIDIA GeForce RTX 3070"), Some((30, false)));
        assert_eq!(rg("NVIDIA GeForce RTX 5090 Laptop GPU"), Some((50, false)));
        assert_eq!(rg("NVIDIA RTX PRO 4000 Blackwell SFF Edition"), Some((50, true)));
        assert_eq!(rg("NVIDIA RTX 2000E Ada Generation"), Some((40, true)));
        assert_eq!(rg("NVIDIA RTX A2000 12GB"), Some((30, true)));
        assert_eq!(rg("Quadro RTX 8000"), Some((20, true)));
        assert_eq!((rg("NVIDIA GeForce GTX 1080"), rg("AMD Radeon RX 7900 XTX"), rg("")), (None, None, None));
    }

    /// With Microsoft's runtime in place and still below 6.6, Windows 10 is told its floor for
    /// that runtime, not only the driver.
    #[test]
    fn the_runtime_in_place_advice_names_windows_10s_floor() {
        // Windows 10: its version is as likely as the driver (#1035).
        let ten = runtime_in_place_advice(Some(17763));
        assert!(ten.contains("build 17763") && ten.contains("1909") && ten.contains("18363.1350"), "{ten}");
        assert!(ten.contains("update Windows") && ten.contains("graphics driver"), "{ten}");
        // Windows 11, or the build unknown: the driver, as before.
        for build in [Some(22631), None] {
            let other = runtime_in_place_advice(build);
            assert!(other.contains("so it is the graphics driver") && !other.contains("1909"), "{other}");
        }
    }

    /// MFG Unlocker is offered only to RTX 20 and 30 cards.
    #[test]
    fn cards_offered_mfg_unlocker() {
        assert!(older_rtx("NVIDIA GeForce RTX 3080 Ti") && older_rtx("NVIDIA GeForce RTX 2060 SUPER") && older_rtx("NVIDIA GeForce RTX 3050 Laptop GPU"));
        assert!(!older_rtx("NVIDIA GeForce RTX 5070") && !older_rtx("NVIDIA GeForce RTX 4090") && !older_rtx("NVIDIA GeForce GTX 1080"));
        assert!(!older_rtx("NVIDIA RTX A2000") && !older_rtx("AMD Radeon RX 7900 XTX") && !older_rtx(""));
        assert!(!older_rtx("NVIDIA RTX 2000 Ada Generation") && !older_rtx("NVIDIA RTX 3500 Ada Generation Laptop GPU"));
        assert!(!older_rtx("NVIDIA RTX PRO 2000 Blackwell") && !older_rtx("Quadro RTX 5000"));
        // A mark in the name (#1028).
        assert!(older_rtx("NVIDIA GeForce RTX\u{2122} 3080") && !older_rtx("NVIDIA GeForce RTX\u{2122} 5080"));
        // Ada workstation cards numbered 2000 and 3000 have DLSS Frame Generation of their own.
        assert!(!older_rtx("NVIDIA RTX 2000 Ada Generation") && !older_rtx("NVIDIA RTX 3000 Ada Generation Laptop GPU"));
    }

    /// `victory shader-model`'s answer is read as the model and the card asked, so that a
    /// refusal names the card it measured (#1035); an answer without a card line still reads.
    #[test]
    fn the_shader_model_answer_names_its_card() {
        let answer = "card NVIDIA GeForce RTX 5070 Ti\r\nruntime C:\\WINDOWS\\SYSTEM32\\D3D12Core.dll\r\n6.8\r\n";
        assert_eq!(read_shader_model(answer), Some(((6, 8), Some("NVIDIA GeForce RTX 5070 Ti".to_owned()))));
        let older = "runtime C:\\Games\\D3D12\\D3D12Core.dll\r\n6.5\r\n";
        assert_eq!(read_shader_model(older), Some(((6, 5), None)));
        // no model: no answer, whatever else was printed
        let none = "card Intel(R) UHD Graphics 630\r\nruntime C:\\WINDOWS\\SYSTEM32\\D3D12Core.dll\r\nnone\r\n";
        assert_eq!(read_shader_model(none), None);
        assert_eq!(read_shader_model(""), None);
    }

    #[test]
    fn shader_model_probe_uses_the_launch_adapter_settings() {
        use std::ffi::OsStr;

        let program = Path::new("victory.exe");
        let mut o = options();
        let menu = parse_menu("VICTORY_ADAPTER=Radeon\r\nVICTORY_D3D12_WARP=1\r\n");
        let saved = settings(&o, &menu, None).0;
        let probe = shader_model_command(program, &saved);
        let env: BTreeMap<_, _> = probe.get_envs().collect();
        assert_eq!(env[OsStr::new("VICTORY_ADAPTER")], Some(OsStr::new("Radeon")));
        assert_eq!(env[OsStr::new("VICTORY_D3D12_WARP")], Some(OsStr::new("1")));

        o.more = vec!["victory_adapter= RTX 3060 ".to_owned(), "VICTORY_D3D12_WARP=0".to_owned()];
        let planned = settings(&o, &menu, None).0;
        let probe = shader_model_command(program, &planned);
        let env: BTreeMap<_, _> = probe.get_envs().collect();
        assert_eq!(env[OsStr::new("VICTORY_ADAPTER")], Some(OsStr::new("RTX 3060")));
        assert_eq!(env[OsStr::new("VICTORY_D3D12_WARP")], Some(OsStr::new("0")));

        let probe = shader_model_command(program, &BTreeMap::new());
        let env: BTreeMap<_, _> = probe.get_envs().collect();
        assert!(!env.contains_key(OsStr::new("VICTORY_ADAPTER")));
        assert_eq!(env[OsStr::new("VICTORY_D3D12_WARP")], None);
    }

    /// MFG Unlocker on is loaded only in a start with DLSS frame generation on or ready, the one
    /// thing it unlocks: not with it off, as in #955's run, nor with FSR 3 picked.
    #[test]
    fn mfg_unlocker_is_loaded_only_with_dlss_frame_generation() {
        let dir = Path::new(r"C:\nvidia");
        let on = parse_menu("VICTORY_MFG_UNLOCKER=1\r\n");
        let loaded = |o: &Play, menu: &[(String, String)]| mfg_loaded(&settings(o, menu, Some(dir)).0);
        let mut o = options();
        // frame generation off and not made ready, the default
        assert!(!loaded(&o, &on));
        o.framegen = Some(2);
        assert!(loaded(&o, &on));
        assert!(!loaded(&o, &parse_menu("VICTORY_MFG_UNLOCKER=1\r\nVICTORY_MENU_FG_TYPE=fsr\r\n")));
        // the option off: never asked, or turned off in the menu
        assert!(!loaded(&o, &[]));
        assert!(!loaded(&o, &parse_menu("VICTORY_MFG_UNLOCKER=1\r\nVICTORY_MFG_UNLOCKER=\r\n")));
        // ready but off: the F1 menu switches it on while playing, so the mod is there for it
        o.framegen = None;
        o.framegen_ready = true;
        assert!(loaded(&o, &on));
        // without NVIDIA's files there is no DLSS, nor its frame generation
        assert!(!mfg_loaded(&settings(&o, &on, None).0));
    }

    /// FORCE 3X ON RTX 40 follows the resolved settings: a later empty line in the menu file or a
    /// `--set` override that turns it off cancels an earlier `VICTORY_FORCE_MFG_RTX40=1`.
    #[test]
    fn force_mfg_follows_last_setting_and_set_overrides() {
        let dir = Path::new(r"C:\nvidia");
        let mut o = options();
        o.framegen = Some(2);
        let apply = |o: &Play, menu_text: &str| {
            let (mut s, _) = settings(o, &parse_menu(menu_text), Some(dir));
            force_mfg(&mut s);
            s
        };
        fn get<'a>(s: &'a BTreeMap<String, String>, k: &str) -> Option<&'a str> {
            s.get(k).map(String::as_str)
        }

        // Active in the menu file: turns on MFG Unlocker and lifts 2x to 3x.
        let on = apply(&o, "VICTORY_FORCE_MFG_RTX40=1\r\n");
        assert_eq!(get(&on, "VICTORY_MFG_UNLOCKER"), Some("1"));
        assert_eq!(get(&on, "VICTORY_FRAMEGEN_X"), Some("3"));
        assert_eq!(get(&on, "VICTORY_MENU_FRAMEGEN"), Some("3"));

        // Unset later in the menu file: earlier `=1` must not leak back.
        let unset = apply(&o, "VICTORY_FORCE_MFG_RTX40=1\r\nVICTORY_FORCE_MFG_RTX40=\r\n");
        assert_eq!(get(&unset, "VICTORY_MFG_UNLOCKER"), None);
        assert_eq!(get(&unset, "VICTORY_FRAMEGEN_X"), Some("2"));
        assert_eq!(get(&unset, "VICTORY_MENU_FRAMEGEN"), Some("2"));

        // `--set` override off (0 or empty) cancels `=1` from the menu file.
        for val in ["0", ""] {
            let mut o_off = options();
            o_off.framegen = Some(2);
            o_off.more = vec![format!("VICTORY_FORCE_MFG_RTX40={val}")];
            let over_off = apply(&o_off, "VICTORY_FORCE_MFG_RTX40=1\r\n");
            assert_eq!(get(&over_off, "VICTORY_MFG_UNLOCKER"), None);
            assert_eq!(get(&over_off, "VICTORY_FRAMEGEN_X"), Some("2"));
        }

        // `--set` override on (`=1`) applies even when the menu file unset it.
        let mut o_on = options();
        o_on.framegen = Some(2);
        o_on.more = vec!["VICTORY_FORCE_MFG_RTX40=1".to_owned()];
        let over_on = apply(&o_on, "VICTORY_FORCE_MFG_RTX40=\r\n");
        assert_eq!(get(&over_on, "VICTORY_MFG_UNLOCKER"), Some("1"));
        assert_eq!(get(&over_on, "VICTORY_FRAMEGEN_X"), Some("3"));

        // 4x frame generation and framegen-off keep their framegen state.
        let mut o_4x = options();
        o_4x.framegen = Some(4);
        let kept_4x = apply(&o_4x, "VICTORY_FORCE_MFG_RTX40=1\r\n");
        assert_eq!(get(&kept_4x, "VICTORY_MFG_UNLOCKER"), Some("1"));
        assert_eq!(get(&kept_4x, "VICTORY_FRAMEGEN_X"), Some("4"));

        let off_fg = apply(&options(), "VICTORY_FORCE_MFG_RTX40=1\r\n");
        assert_eq!(get(&off_fg, "VICTORY_MFG_UNLOCKER"), Some("1"));
        assert_eq!(get(&off_fg, "VICTORY_FRAMEGEN_X"), None);
    }

    /// Settings read again after `prepare` clears the others survive it.
    #[test]
    fn paths_and_the_named_card_are_kept() {
        for k in [
            "VICTORY_HOME",
            "VICTORY_ADAPTER",
            "VICTORY_CACHE_DIR",
            "VICTORY_DATA_DIR",
            "VICTORY_WHEEL_SCROLL_INVERT",
            "VICTORY_MAP_DRAG_SENS",
            "VICTORY_MAP_DRAG_INVERT",
            "VICTORY_MENU_MOUSE",
            "VICTORY_VEHICLE_AUTO_CENTER",
        ] {
            assert!(KEPT.contains(&k), "{k}");
        }
    }

    #[test]
    fn controller_menu_mode_survives_startup_cleanup() {
        assert!(KEPT.contains(&"VICTORY_MENU_PAD"));
        assert!(!KEPT.contains(&"VICTORY_MENU_ARGS"));
    }

    #[test]
    fn stamps_are_dates() {
        assert_eq!(stamp(0), "19700101-000000");
        assert_eq!(stamp(1_795_753_200), "20261127-042000");
        assert_eq!(stamp(951_782_400), "20000229-000000");
    }

    #[test]
    fn play_log_rotation_keeps_renamed_logs_and_other_files() {
        let logs = tempfile::tempdir().unwrap();
        let kept_by_user = [
            "victory-nvidia-play-20261127-042000-1-backup.log",
            "victory-nvidia-play-20261127-042000-1.log.bak",
            "victory-nvidia-play-20261127-042000.log",
            "play-20261127-042000.log",
            "play-notes.log",
            "play-20261127-042000-notes.log",
        ];
        for name in kept_by_user {
            std::fs::write(logs.path().join(name), "keep").unwrap();
        }
        let legacy = logs.path().join("play-20261127-042000-1.log");
        std::fs::write(&legacy, "").unwrap();
        for second in 0..10 {
            let name = format!("{LOG_PREFIX}20261128-0420{second:02}-1.log");
            std::fs::write(logs.path().join(name), "").unwrap();
        }

        log_file(logs.path()).unwrap();

        for name in kept_by_user {
            let contents = std::fs::read_to_string(logs.path().join(name))
                .unwrap_or_else(|err| panic!("reading {name} after rotation: {err}"));
            assert_eq!(contents, "keep");
        }
        assert!(!legacy.exists());
        assert!(!logs.path().join(format!("{LOG_PREFIX}20261128-042000-1.log")).exists());
        for second in 1..10 {
            assert!(logs.path().join(format!("{LOG_PREFIX}20261128-0420{second:02}-1.log")).is_file());
        }
    }

    /// The page files' most, as Windows keeps them; a size Windows manages is none.
    #[test]
    fn page_files_as_windows_keeps_them() {
        let files = |f: &[&str]| f.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(page_files_most_mb(&[]), Some(0), "no page file");
        assert_eq!(page_files_most_mb(&files(&[r"C:\pagefile.sys 16384 32768"])), Some(32768));
        assert_eq!(page_files_most_mb(&files(&[r"C:\pagefile.sys 1024 2048", r"D:\page files\pagefile.sys 4096 8192"])), Some(10240));
        // Managed by Windows: on every drive, for a drive, or "System managed size".
        assert_eq!(page_files_most_mb(&files(&[r"?:\pagefile.sys"])), None);
        assert_eq!(page_files_most_mb(&files(&[r"C:\pagefile.sys"])), None);
        assert_eq!(page_files_most_mb(&files(&[r"C:\pagefile.sys 0 0"])), None);
        assert_eq!(page_files_most_mb(&files(&[r"C:\pagefile.sys 1024 2048", r"D:\pagefile.sys 0 0"])), None);
        // Not read: no warning.
        assert_eq!(page_files_most_mb(&files(&[r"C:\pagefile.sys some 2048"])), None);
    }

    /// The warning before a start: RAM and page file under 52 GB, a size Windows manages never.
    #[test]
    fn memory_warned_under_52_gb() {
        const GB: u64 = 1 << 30;
        let files = |f: &[&str]| f.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let warning = memory_warning(32 * GB, &files(&[r"C:\pagefile.sys 4096 8192"])).expect("40 GB in all");
        assert!(warning.contains("at most 40 GB") && warning.contains("32 GB of RAM and a page file of at most 8 GB"), "{warning}");
        assert!(warning.contains("at least 20480 MB"), "{warning}");
        assert!(memory_warning(16 * GB, &[]).expect("16 GB in all").contains("no page file"));
        assert_eq!(memory_warning(32 * GB, &files(&[r"C:\pagefile.sys 16384 20480"])), None, "52 GB");
        assert_eq!(memory_warning(64 * GB, &[]), None);
        assert_eq!(memory_warning(16 * GB, &files(&[r"?:\pagefile.sys"])), None);
    }
}
