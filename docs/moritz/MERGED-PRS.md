# Runde 17 (2026-11-30, upstream/main + offene PRs)

Grafikkarte jetzt PCIe Gen3 x16 (vorher x4): FPS-Zahlen davor nicht vergleichbar.
Upstream main 84bd61e2c (386 Commits) gemergt, 49 Konfliktdateien von Hand (Details: docs/moritz-low-vram-handoff.md im Repo).
Von Upstream statt unserer Fassung: host/send.rs ganz (unsere direkten Sends, pack_scatter, Spare-Low-Water, #3881 damit weg); Ruecknahme von #2580 (schwarze Schattenflaechen nach erstem Start mit leerem Cache), unser Hurry-Code darauf entfernt; Refresh/Sift-Pfad (REFRESH_INLINE/REFRESH_GRAIN obendrauf); Port 1 in xmem ungesetzt aus; nur mimalloc.
Raus: #3798 (BCPack AVX-512, passt nicht mehr, CPU ohne AVX-512). Bleiben zurueckgenommen: #1581, #2623, #3871.
Offene Upstream-PRs: 767 offen, 221 schon drin, 107 sauber, 415 Konflikt, 24 Entwurf. Gemergt (87): #1971 #1988 #2201 #2351 #2358 #2359 #2482 #2504 #2543 #2569 #2682 #2685 #2809 #2894 #2904 #2916 #2993 #3104 #3122 #3123 #3127 #3258 #3376 #3514 #3700 #3702 #3712 #3749 #3751 #3753 #3788 #3790 #3793 #3795 #3820 #3833 #3939 #3941 #3942 #3963 #3971 #3974 #3975 #3978 #3979 #3999 #4001 #4004 #4006 #4014 #4026 #4027 #4037 #4053 #4066 #4085 #4096 #4143 #4148 #4153 #4154 #4155 #4177 #4178 #4179 #4199 #4200 #4201 #4204 #4210 #4212 #4221 #4223 #4226 #4227 #4228 #4232 #4233 #4247 #4256 #4265 #4271 #4272 #4274 #4278 #4285 #4294.
Ausgelassen: Linux/Proton/Wine und AMD/FSR (17), #4203 (Label-Bot); Konflikt nach frueheren Merges: #2500, #4255.
Nachgezogen: #2359 brachte ambient_gathered doppelt, #3700 alter Funktionsname, #4096 Pad-Test.

# Runde 16 (2026-11-30, Bildfehler-Runde)

Basis Runde 15 + README. Ziel: Bildfehler, FPS nicht bewertet (PCIe x4 noch nicht behoben).
Upstream: #3874 (Schattenstrahlen ohne BVH verdeckt: kein weisses Punktgitter im Schatten), #3686 (per Index gewaehlte View hinter den Host-Slots liest den Null-Slot statt einer fremden Tabelle; Tests an unsere Slot-Klassen angepasst), #3918 (nur Slot-Eviction-Linien folgen der Texturqueue: keine grauen Texturen in Cutscenes), #3881 (SUBMIT_SPLIT-Race beim Hash-Pass), #3894 (Dword-Zugriffe wie die Konsole), #3531.
Forks: OGShotz/VIctory-Turing ba6e5be107 (Wasser auf 32-Lane-Karten: keine dunklen Bloecke, bis 8,5 ms Karte).
Eigener Port: Kern von #3475 (nyxctura): eine Host-Kopie, die in den letzten 10 s von Liste/Slot gehalten oder von einem Slot genannt wurde, bleibt (VICTORY_SWEEP_HELD_GRACE_S; Textur-Flackern zum grauen Ersatz).
Nicht: #3917 (kollidiert mit launched_mask), #3699 (Fehler bei uns nicht vorhanden), #3792 (Seed-Kopie umgebaut, spaeter).

# Runde 15 (2026-11-30)

Basis Runde 14. Upstream: #3896 (Partikel-Lichtatlas als lokale Waves statt gefaltet), #3809 (Play-Standards: SUBMIT_SPLIT, LAZY_COMPARE_MB=64, LAZY_NARROW, TABLE_SAME), #3895 #3888 #3868 #3627, #3889 (Konflikt geloest: Tiers-Idle-Logik behalten, gemappte Fenster mit).
Eigener Fix: Fenster der Titel-Allokatoren auch auf 8-GB-Karten auf der Karte (Schwelle 6,5 statt 8 GiB Budget; 2080 SUPER: 649 MB statt 0).
Wieder heraus: #3871 (eigener IR-Vorbedingungstest rot auf unserer Basis; #3896 faltet die Lichtatlas-Programme ohnehin nicht mehr). Nicht: #3848 (Konflikt mit unserer Slot-Plan-Logik), #3863 #3858 #3902 #3852 #3650 #3501 #3503 (gross bzw. Konflikte), #3859 (AMD).
Befund: GPU laeuft mit PCIe Gen3 x4 statt x16 (Hardware/BIOS, vor Ort zu pruefen).

# Runde 14 (2026-11-30)

Basis Runde 13. Upstream: #3840 (verzoegerte Texturwechsel), #3850 (VICTORY_MAP_ONCE, opt-in), #3833 und #3851 (Frame-Pacing, opt-in; Konflikte geloest, beide Seiten behalten).
Nicht: #3858 (10 Konflikte, upstream hat eigenes VICTORY_SWEEP_ASIDE), #3844 (mehr GPU-Durchlaeufe, Struktur weicht ab), #3854 #3857 #3859 (AMD, sehr gross bzw. Port 1).
Autotest: Mauszeiger vor jedem Lauf zentriert; Bilder mit -Every in Sekundenbruchteilen, -AfterSync und -ForSeconds.

# Runde 13 (2026-11-30)

Basis Runde 12. Upstream: #2240 #2234 (sauber, ohne Loeschungen geprueft), #3818 (Konflikt geloest).
Nicht: #3832 (Kern schon upstream), #3816 (Code upstream umgebaut), Konflikte #3792 #3750 #3711, gross #3828 #3830, #3819 (SCREEN_WAIT_MS=0).

# Runde 12 (2026-11-30)

Basis Runde 11. Upstream: #3799 #3785 #3798. Eigener Port: Licht-Stand-in mittelt nach Zeit (VICTORY_AMBIENT_SETTLE=250, nach Belobug 9576c45f1/b4ba4bbb3).
Wieder heraus: #1944 (loescht Residency-Prioritaet, State-Tests rot), #3804 (macht sie opt-in), #3808 (toggled! waere ungesetzt aus). Nicht: #3788 (SCREEN_WAIT_MS=0).
Gemessen, nicht uebernommen: Belobug PORT_CBV, PORT_DESCRIPTORS+JOURNAL, foxhound-Schalter-Rest, CARD_BUFFERS_MB=2048.

# Runde 11 (2026-11-30)

Basis Runde 10 + Runde 11a (Fork-Commits blacksonlight a2ded4edc1c7 cc54ad5e2185, breathnature dc4363ef 464a8195, stasadance a14500e1, Ahmedx360 95d6c44a).
Upstream: alle sauber mergebaren offenen PRs (150) ausser Linux/Proton/Wine und AMD/FSR: #3780 #3779 #3776 #3767 #3757 #3749 #3727 #3723 #3664 #3632 #3628 #3627 #3616 #3591 #3589 #3587 #3585 #3583 #3581 #3572 #3459 #3454 #3444 #3442 #3438 #3363 #3354 #3351 #3326 #3293 #3292 #3278 #3265 #3235 #3219 #3091 #3086 #3085 #3075 #3071 #3067 #3066 #3063 #3048 #3027 #2968 #2960 #2954 #2934 #2923 #2904 #2899 #2859 #2852 #2851 #2846 #2840 #2825 #2809 #2805 #2803 #2802 #2799 #2788 #2785 #2773 #2760 #2751 #2744 #2713 #2697 #2694 #2689 #2665 #2651 #2646 #2636 #2628 #2615 #2599 #2588 #2585 #2583 #2581 #2576 #2571 #2495 #2482 #2475 #2461 #2458 #2450 #2448 #2443 #2439 #2386 #2368 #2336 #2331 #2321 #2302 #2301 #2299 #2298 #2266 #2246 #2245 #2207 #2203 #2179 #2143 #2113 #2108 #2104 #2095 #2077 #2076 #2074 #2062 #2056 #2035 #2034 #1989 #1985 #1946 #1944 #1929 #1928 #1926 #1897 #1887 #1853 #1851 #1843 #1780 #1756 #1753 #1749 #1748 #1746 #1705 #1679 #1674 #1638 #1634 #1583 #1570 #1448 #1331 #1319.
Konflikte von Hand eingearbeitet: #3063 (RT: BVH-Schleifenlimit, +15 % fps mit RT), #2246, #1853, #2785. Eigene Merge-Fixes: SLOW_CHANGED-Umbenennung (library.rs), RecordedSteps-Test.
Wieder heraus (Tests rot): #3472 (spanisches Menue unvollstaendig), #2330 (eigener Test rot), #1581 (Shader-Cache-Test rot).
Nicht: #1487 (mimalloc, ersetzt Absturz-Heap), #3248 #2866 (upstream schon anders geloest), #2894 #2734 (gegen neues Input-Routing), #3672 #2982 #2824 #2755 #3215 #2798 #2632 (CI/Launcher/Doku/Sprache).

# Runde 10 (2026-11-30)

Basis Runde 9 + Fix Kartenpuffer frueh. Upstream: #3729 #3743 #3759 #2678 #3762 #3753 #3730 #3751 #3747 #3740 #2689.
Wieder heraus: #3760 (Watch-Race-Test rot). Nicht: #3749 #3757 #3742 #3723.

# Runde 9 (2026-11-30)

Basis Runde 8. Upstream: #3717 #3702 #3698 #3718 #3712 #3722 #2938 #3726. Eigener Fix: VICTORY_LIGHT_LOOP_LOCAL im Shader-Cache-Key.
Nicht: Konflikte #3699 #3700 #3474 #3108 #3705 #3697 #2783 #3711 #3703 #3701, #3723, #3706 (RT).

# Runde 8 (2026-11-30)

Basis Runde 7. Upstream: #3695 #3694 #3681 #2102 #3675 #3690 #3689 #3673 #3670 #3671 #3668.
Nicht: #128 (Fat LTO), Konflikte #3524 #3686 #3103 #1561 #3411 #3604 #2927 #3677 #2600. CPU-Worker 6/4/4 gemessen, kein Gewinn.

# Runde 7 (2026-11-30)

Basis Runde 6. Upstream: #3603 #3607 #3596 #3592 #3612 #3584 #3657 #3618 #3630 #3634 #3574 #3649 #3588 #2689 #3458.
Wieder heraus: #3582 (Test rot, falsche Bytes), #3599 (Loader-Tests flaky). Schon drin: #3454. Konflikt, spaeter: #3631 #3650 #3602 #3524 #3476 #3626 #2188 #3578.

# Runde 6 (2026-11-30)

Basis Runde 5. Upstream: #3551 #3043 #3389 #3553 #3126 #3533 #3065 #3073 #2804 #3523 (Merges, sauber).
Forks: HQasper 945ff6e9c, rubenalkapov b0387a6fa 8af618372, seninhas a968a7b2e. Eigene Fixes: shader_cache-Test (veraltete Schalternamen), Diagnose-Build (shadow.rs Buffers.map).
Nicht: iclytiktok CPU-Paket, #3524 #3561 #3476 #2587 (Konflikte, folgen), Ahmedx360 (unnoetig).

# Runde 5 (2026-11-30)

Basis 4.1. Upstream: #3487 #3480 #3486 #3478 #2605 #2764 (Merges), #3514 (Merge, Konflikt geloest), #3500 (alle 3 Commits portiert), #3501 (6 von 7), #3502 (8 von 11), #3503 (0feb746c).
Forks: JustOptimize 07ff09fb, KingDariusStim 659cb2f6, edge2labs 71bfdec5, gabrielsouza250g ee39faf6 dd91ffef a7112dce, yassirboudir 658c88fd.
Nicht: #3501 2d113517, #3502 6ec7160e 92a46db2, #3503 ReBAR-Kette, #3508, #2623 (bleibt revertiert). Details: RUNDE5-HANDOFF.md.
# Runde 4 und 4.1 (2026-11-30)

Basis: upstream main 41adb551 (v2026.11.29.05). Zuerst: #3402 3399 3347 3126 3353 3127 3389 2018 3369 3309 3332 3381 3043 3380 3376, #3398, #3408 (Konflikte geloest).
4.1: #2580 (Port), #2462, #2487, #3097. Zurueckgenommen: #2623 (Barriere fehlte). Nicht: #3395, #3406, #3081.

## Aus den sauberen PRs (Bloecke A-C)

- #2173 fix(gpu): restore !busy check in slot_evict
- #2305 draw: clear the host tracking when the host list or its epoch changed
- #2402 HLE: preserve non-S_OK success HRESULTs in xasync::finished
- #2423 HLE: wait for in-flight lifecycle callbacks on unregister
- #2426 hle(dsp): synchronize XDspSubmitCommand and publish Status atomically
- #2398 Loader: clear XMM0 in ReturnZero thunk stubs for floating-point imports
- #2430 PE: require IAT slots to lie inside a file-backed section
- #2435 HLE: succeed DisableThreadLibraryCalls for pseudo-module handles
- #2437 HLE: reject failed GetLogicalDrives() mask when mounting virtual drives
- #2441 HLE: retain DirectStorage file references across queued reads
- #2447 Run, HLE: keep late-loaded title DLLs private until DllMain succeeds and unload on bind failure
- #2381 Loader: verify OpenThread owner PID before reading thread stack
- #2390 hle: the title's VirtualProtect forwards only the CPU protection; the GPU bits are noted either way
- #2414 Preserve the current frame's graphics pipeline wait budget
- #2531 GPU: clear unused RTFormats slots and clamp NumRenderTargets
- #2532 Compose: keep filtered source rectangles inside their crop
- #2542 GPU: keep bound render and depth targets alive on command lists
- #2556 GPU: bound shadow buffer lookup by maximum registered size instead of 64 entries
- #2650 Watch: range_lock's first read does not undo a set_range_lock that came in meanwhile
- #2654 Files: CreateFileW and CreateFile2 no longer crash on a null path
- #2725 Reserve Windows placeholders with PAGE_NOACCESS
- #2862 GPU: count one alias-seed subresource per Texture3D mip
- #2879 hle(kernel): return FALSE from GetModuleHandleExW/A when module is not found
- #3049 gpu(menu): retire old Buffers on format/scale change instead of mem::forget
- #3131 gpu(host): close Win32 event handle in Host::read_defrag_counters
- #3140 hle(files): signal overlapped.hEvent when bounced_read completes
- #3145 hle(dstorage): clean up WALLS_FILES on File drop and fix open_file checks
- #3272 resource: check unmapped_only instead of host_idle.is_some() in let_go_idle
- #3277 queue, host: exclude skipped PageRange runs in land_before_remap
- #3281 gpu(book): drop Notice on SetPrivateDataInterface failure instead of leaking
- #3413 Preserve relay fence context on GPU device loss
- #2249 Preserve pending pipeline records on write failure
- #2256 Preserve F1 settings when a save fails
- #2227 Keep the play log writing when the console stalls
- #2586 compilemem: skip learning when private bytes are unavailable (#2408)
- #2638 Play: the kept RAM's hard minimum is let go before the PC runs out
- #2826 fix(cache): recover cleared roots and verify publication
- #2433 gpu: join copy_beside before placed_copy/publish in submit split and note batch writes on shader_writes
- #2917 Shaders: a translator panic is a refusal, and the translation switches are put back after one
- #2103 Submissions: a reused batch empties its forwards and kept copies, and a forward takes a kept copy only if the fill fits (host.rs slice panic)
- #1709 Present: two planes are put together in the scene's own format, not 8-bit
- #1952 Shaders: a skip around a loop stays only where lanes reach the scalars (#1914)
- #1979 Shaders: read PSV0 interpolation for MS outputs and arbitrary PS inputs
- #2043 Preserve coverage exports when applying early depth
- #2059 shader: intersect v_cndmask_b32 active masks with partial_active on 32-lane hosts
- #2165 Translator: lower six scalar and vector ALU instructions
- #2220 Preserve packed Wave32 scalar words in the adaptive shadow pass
- #2265 Keep folded Wave64 branches converged across EXEC restores
- #2365 Shaders: lower v_mov_b32 and v_cndmask_b32 abs/neg modifiers bitwise
- #2380 Shaders/IR: give buffer_gl0_inv and buffer_gl1_inv no register effects
- #2387 shader: v_fmac/v_mac's accumulator takes its VOP3 abs/neg bits; a level query reads no array slice
- #2389 shader: lane_uniform no longer calls lane-dependent results alike
- #2468 Formats: recover texel coordinates in configured XOR texture layouts
- #2473 Shaders: bind a zero dword for empty root-constant slices
- #2479 Shaders: multiply all three PSV0 thread dimensions and keep output maxima in mesh_stride
- #2484 Shaders: evaluate centroid reads with evalCentroid when mixed with center
- #2501 Shaders: lower ds_permute_b32 and ds_nop
- #2664 Cutscene faces on AMD: reads after a group barrier see other waves' writes
- #2676 Preserve Z offsets in 3D texture samples
- #2955 GPU: preserve the shape of implicit depth-stencil views
- #3038 Compare descriptor records at their fixed slot widths
- #3044 Ambient: raise stays inside the image it writes (Xid 13 under Vulkan at DLSS Performance)
- #3066 Draw: a table UAV a shader's buffer stores do not name is not written back
- #3106 shader(opt): update barrier state on Op::VolatileLoad
- #3225 XG: every tail mip names its position, 3D tail mips are placed by it, element offsets count from the plane
- #3257 fix: keep XOR textures on CPU detiling
- #1930 GPU: bound ambient air inscattering by local surface luminance (#1395)
- #2764 Reflections: clear the left-out miss program's output instead of leaving earlier frames' bytes (#2440)
- #2248 Fading trees fix, and PC FSR 4 actually turning on for Series X
- #1773 Water and Light Probe Shader Fix (Wave32 LDS Safety Proofs)
- #1273 Indirect dispatches: NVIDIA cards run the title's wide tile lists too
- #3065 GPU: the ambient depth table bound by the resolve only, and frame generation asked again when DLSS-G allows more frames
- #3258 Keep tiled mip levels opt-in on 8 GB cards
- #1998 Shadow: the arenas' card room follows the budget on a card of 12 GiB or less (#1962)
- #1279 perf(gpu): optimize card_steps planner, batched fill-to lookup, sorted writer search
- #1358 perf(gpu): offload bury() COM drops off relay thread and batch dynamic slot releases
- #1397 perf(host): parallelize HostList prelude recording and skip empty copying map
- #1553 perf(host): honor VICTORY_WAIT_RESIDENT=textures for buffer pools and coalesce mapped() waits
- #1633 Host: batch multi-span card rehash/compare passes (CARD_COMPARE_BATCH) and bitset piece joins
- #2311 Shaders: reduce DXIL bitcode writer overhead
- #2357 shader: fold shift-mask, masked bitwise, associative mul, and complement ops in DXIL opt
- #2359 gpu: deduplicate per-list ambient gather, scope UAV barriers, and widen mean/gather warps
- #2360 gpu: scope indirect clamp UAV barriers to source, count, and budget buffers
- #2510 perf(list): hash duplicate-list lookups
- #2554 Avoid temporary allocations when binding render targets
- #2606 gpu: scope card-compare and card-steps prelude UAV barriers to touched buffers
- #2623 shader: coalesce single-pred blocks and fold dead diamonds in DXIL opt
- #2702 shader: deduplicate sampled-texture marks along dominated IR paths
- #2703 shader: fold guarded-demand selects, bitcast-through-select, and known-And/Or nested selects
- #2796 Plan front refreshes in the submission list walk
- #2797 Avoid creating the GPU detiler for CPU texture staging
- #2870 GPU: batch sparse texture working-set queries and retain per-page fallback
- #2936 Reuse the raw inflater across SGD5 records
- #3039 Pack each scatter offset and word in one upload store
- #3104 perf(descriptor): defer TextureQueue WRITE ops to per-heap pending inbox with inline QueueBatch
- #3382 watch, shadow: use O(1) PageEpochs::collect_range in asked/writes and guard pending lock in update_ranges
- #3416 perf(cores): avoid pinning shared workers on hybrid CPUs
- #1203 GPU: decode each shader once for both store classifications (#1055)
- #2174 descriptor: write-back strides/view-addresses table and lock-free placed address lookup in sync_heaps
- #2226 texture: SEEDS and HOST_WRITTEN behind a RwLock — asked of every texture read on every recording thread (3–5× cheaper under contention)
- #3267 Memory line: take the texture census on a thread of its own, in chunks, every 60 s
- #2508 perf(pipeline): cap workers on tight-RAM hosts
- #3080 GPU: make command-list timestamps opt-in in production builds
- #2720 gpu(descriptor): atomic sparse candidate index for HostHeap::slots_showing (#1644)

## Uebersprungen (Konflikt)

- #2416 conflict: crates/victory-hle/src/modules/xasync.rs
- #2535 conflict: crates/victory-gpu/src/pipeline/host.rs
- #2547 conflict: crates/victory-gpu/src/draw.rs
- #2618 conflict: crates/victory-gpu/src/shadow.rs
- #2730 conflict: crates/victory-gpu/src/draw.rs
- #2927 conflict: crates/victory-hle/src/modules/xasync.rs
- #3154 conflict: crates/victory-hle/src/modules/dstorage.rs
- #3103 conflict: crates/victory-gpu/src/host.rs
- #2462 conflict: crates/victory-shader/src/emit/valu_tests.rs
- #2465 conflict: crates/victory-gpu/src/pipeline/host.rs
- #2487 conflict: crates/victory-shader/src/emit/valu_tests.rs
- #2491 conflict: crates/victory-shader/src/emit/valu_tests.rs
- #2543 conflict: crates/victory-formats/src/texture.rs
- #3064 conflict: crates/victory-shader/src/emit/lower.rs
- #3097 conflict: crates/victory-shader/src/emit/folded_tests.rs
- #2853 conflict: crates/victory-shader/src/emit/lower.rs
- #1561 conflict: crates/victory-gpu/src/host/card_steps.rs
- #2072 conflict: crates/victory-pipeline/src/cache.rs
- #2512 conflict: crates/victory-gpu/src/host.rs
- #2529 conflict: crates/victory-gpu/src/draw.rs
- #2812 conflict: crates/victory-gpu/src/host/card_steps.rs
- #2856 conflict: crates/victory-gpu/src/host.rs
- #2881 conflict: crates/victory-gpu/src/host.rs
- #2935 conflict: crates/victory-gpu/src/pipeline.rs
- #2335 conflict: crates/victory-gpu/src/pipeline/make.rs
- #1937 conflict: crates/victory-gpu/src/descriptor/host.rs
- #3138 conflict: crates/victory-formats/src/texture.rs crates/victory-gpu/src/shadow.rs

# Was in diesem victory.exe steckt

Branch `moritz-low-vram` im Fork `moritz-eckhard-nickel/VIctory-NVIDIA`. Basis: upstream `main`
`7995b81b` (2026-11-29 spaet, eingemergt). Jeder Upstream-PR ist ein eigener Merge-Commit,
eigene Fixes je ein Commit. Details: `docs/moritz-low-vram-handoff.md` im Repo.

## Runde 1 (8 PRs, 3 Fixes)

| PR | Was | Stand |
|---|---|---|
| [#2983](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2983) | Vorzeichen negativer Inline-Konstanten (Wave64) | drin |
| [#2917](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2917) | Translator-Panic wird eine Ablehnung | drin |
| [#2886](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2886) | oft verschobene Pipeline: niedrigerer Commit-Floor | drin |
| [#2910](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2910) | Window Growing + Card-Memory-Ledger | drin, + Fix C |
| [#2940](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2940) | freier Texture-Pool-Platz angerechnet | drin, + Fix A |
| [#2890](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2890) | Slot-Eviction-Lookup per Raw-Key | **revertiert** (haette Slot-Eviction abgeschaltet) |
| [#2888](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2888) | Mesh-Pipeline nach E_OUTOFMEMORY erneut versuchen | drin, + Fix B |
| [#2956](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2956) | Descriptor-Sync auf den gespiegelten Bereich | drin |

Fix A `548e7e8b`, Fix B `c570235e`, Fix C `8260e8f8`, Fix D `8ec29cb9` (BC7-Test-Orakel, nur Test).

## Runde 2 (15 PRs, 4 Commits aus #1944, Fix E)

Ausgesucht aus allen 593 offenen PRs fuer: mehr FPS auf einer vollen 8-GB-Karte, keine neuen
Bildfehler. Was Upstream wegen Flackern abgeschaltet hat (Sampled Eviction, Levels on Demand,
kleine Pool-Bloecke), bleibt aus.

| PR | Was es bei dir aendert | Zurueck mit |
|---|---|---|
| [#2392](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2392) | Memory Guard zaehlt, was die Auslagerungsdatei noch wachsen kann: keine verschobenen Compiles mehr, nur weil sie gerade klein ist | `--set VICTORY_COMMIT_GROWTH=0` |
| [#2743](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2743) | ein verschobener Compile zaehlt nicht als abgelehnte Pipeline; F2 sagt "NO MEMORY" statt "CANNOT BE CONVERTED" | - |
| [#2616](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2616) | eine wegen Speicher abgelehnte Pipeline wird bis zu 3x nach 1 s neu versucht statt fuer den ganzen Lauf zu fehlen (fehlende Objekte) | - |
| [#3125](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3125) | Log: Speicherlage beim ersten OOM je Stufe | - |
| [#2411](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2411) | BC7-Mips nicht mehr verschoben, Packed-RGB-Groessen richtig (Texturfehler) | - |
| [#2412](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2412) | Teil-Readback ueberschreibt keine Nachbarpixel | - |
| [#2413](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2413) | Textur gilt erst als ungenutzt, wenn die Rueckmeldung der Karte da ist | - |
| [#2347](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2347) | erster Textur-Upload wird erst nach der Zulassung angerechnet | - |
| [#2349](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2349) | Textur nach kurzem E_OUTOFMEMORY wird spaeter gebaut statt fuer immer tot | - |
| [#2724](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2724) | Eviction prueft den ganzen Speicher der Textur, nicht nur die erste Seite | - |
| [#2877](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2877) | Slot, den ein anderer Thread baut, wird nicht geraeumt; 5-s-Adressraum-Scan (Ruckler) aus | `--set VICTORY_PROCESS_MEMORY=1` |
| [#2240](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2240) | bis 256 MB ungenutzte Detile-Puffer gehen bei voller Karte zurueck | - |
| [#1911](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1911) | Series S haelt 1.536 statt 3.072 MB fuer Render-Targets frei: mehr Platz fuer Texturen | `--set VICTORY_CARD_ROOM_FOR_TARGETS_MB=3072` |
| [#2770](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2770) | Draws, die Depth nur testen, kopieren den Depth-Twin nicht mehr; Lock der Textur-Queue entlastet | - |
| [#2549](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2549) | Textur-Sweep je Lauf auf 8.192 Texturen / 4 ms begrenzt, leere Slot-Eviction pausiert 15 s (CPU-Spitzen) | `--set VICTORY_TEXTURE_SWEEP=whole` |
| [#1944](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1944) (nur 4 Commits) | Render-Targets/Depth bekommen bei Windows hohe Residency-Prioritaet: ist die Karte voll, lagert Windows zuerst Texturen aus (4060 Ti 8 GB: 3,4 auf 14,9 FPS). Ab 24 GB RAM an | `--set VICTORY_RESIDENCY_PRIORITY=0` |

**Fix E** (eigener Commit, zu #2616): das OOM-Flag ist pro Thread, wie `memguard`s `DEFERRED`;
mit einem Flag fuer den ganzen Prozess hat ein Pipeline-Worker die Ablehnung eines anderen
geschluckt.

Von #1944 bewusst **nicht**: "keine ersten Uploads ueber Budget" (bringt FPS, aber neue
Texturen blieben dann grau/schwarz).

## Runde 3 (upstream main, 3 PRs): Texturen auf voller Karte

Runde 2 im Spiel: keine fehlenden Pipelines mehr, aber die Karte laeuft voll (7,8 GB bei
6,8 GB Budget), alte Texturen gingen nicht weg, neue (ferne Baeume, Map) warteten fuer immer.

| PR | Was es bei dir aendert | Zurueck mit |
|---|---|---|
| upstream `main` `7995b81b` | XMem haelt 8 GiB des Spiel-Fensters frei | - |
| [#3124](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3124) | Fix: keine Textur mehr im Slot einer neuen Heap an alter Adresse | - |
| [#3128](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3128) | Sampled Eviction an (Karten bis 10 GB): Texturen, die kein Shader mehr liest, gehen weg, in deinem Log ca. 1,3 GB. Kann Laub kurz flackern lassen | `--set VICTORY_SAMPLED_EVICT=0` |
| [#2493](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2493) | Textur ohne Platz kommt in kleinen Mips (unscharf) statt gar nicht (gruen/lila/schwarz) und wird scharf, wenn Platz ist | `--set VICTORY_SMALL_WHEN_FULL=0` |

Nicht drin: Marvisak #3817 (Sichtweiten-Schalter) enthaelt Maschinencode aus der Spiel-Exe,
das darf nicht ins Repo. Andere Forks (Marvisak, fxceless, DexNom) haben eine zu alte Basis.

## Rueckfall-Schalter aus Runde 1

| Verdacht | Schalter |
|---|---|
| Flackern durch wachsende Fenster (#2910) | `--set VICTORY_WINDOW_GROW=0` |
| Fenster in Shared-Bloecken wie vorher (#2910) | `--set VICTORY_WINDOWS_POOLED=1` |
| Ledger-Logzeile aus (#2910) | `--set VICTORY_CARD_MEMORY=0` |
| Starved-Floor hoeher/niedriger (#2886) | `--set VICTORY_STARVED_COMMIT_FLOOR_MB=2048` |
| Slot-Eviction aus | `--set VICTORY_SLOT_EVICT=0` |

Der erste Start eines neuen Builds uebersetzt alle Shader neu; die Skripte bauen sie vorher.
