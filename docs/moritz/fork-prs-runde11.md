# VIctory-NVIDIA – neue Änderungen aus Forks

**12 priorisierte Kandidaten** für die RTX 2080 SUPER mit 8 GB, den i5-10400F und moritz-low-vram. Darunter stehen 206 weitere Commits für die vertiefte Sichtung. Erfasst am 30.11.2026, 07:03 Uhr (Berlin).

Geprüfter [Upstream-Stand](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/41adb55167fa778fcaa5dc36fa18a1fa8dacd657) und [Zielstand moritz-low-vram](https://github.com/moritz-eckhard-nickel/VIctory-NVIDIA/commit/b5363dcaab08a868ab8b2329a7d5c20dc87daeec). Der Zielstand enthält bereits Runde 9.

Alle 2938 von GitHub direkt gelisteten Forks (30 API-Seiten) wurden auf PR-Aktivität seit der letzten PR-Liste geprüft. Zudem habe ich alle Branches in 247 Forks mit Pushes seit der ersten Sichtung abgefragt (30.11.2026, 00:23 Uhr Berlin). So kommen auch direkte Pushes und bisher ausgelassene Branches in Betracht.

Die alten Listen und bekannte Upstream-Commits, reine Übernahmen aus Upstream-PRs, erkennbare Reverts und bereits auf dem Zielstand erkannte Änderungen sind herausgefiltert. Der Abgleich mit Upstream-PRs umfasste Commit-IDs und Titel der 300 jüngsten erfassten PRs, zusätzlich zu den bereits bekannten PR-Heads. Inhaltlich gleiche, umbenannte oder anders zerlegte Patches können trotzdem übrig bleiben.

**Patch-Status** 30 passen per git apply --check auf den Zielstand, 186 brauchen einen Port oder Vorläufer, bei 2 war der Patch-Check offen. Keine Builds oder FPS-Messungen ausgeführt.

## Erste Kandidaten zum Analysieren

Die verlinkten Quellcommits dieser Auswahl deklarieren GPL-3.0-or-later. Für die übrigen Branches vor dem Einbauen Lizenz und Diff separat prüfen.

### Write-Watch-Bereiche ohne zusätzlichen Vektor zusammenführen

Verdichtet die sortierten Seitenbereiche direkt im bestehenden Vektor. Spart eine Allokation in einem Pfad, der bei Submissions läuft. Kein neuer Schalter.

- **Port** Patch passt · `watch.rs`. Niedrig. Bei der Übernahme die Sortier- und Randfalltests ausführen.
- **Quelle** breathnature-coder/VIctory-NVIDIA-5070ti · `perf/29.05-5070ti` · [dc4363ef8cd2](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/commit/dc4363ef8cd242aad7d44e9a5c8ab5cd344d59d9)

### Identische fehlgeschlagene Write-Watch-Abfrage überspringen

Wenn ein Teilbereich exakt der bereits fehlgeschlagenen Sammelabfrage entspricht, fragt der Code denselben Bereich nicht noch einmal beim Kernel ab. Die Fallunterscheidung für kleinere Teilbereiche bleibt erhalten.

- **Port** Patch passt · `watch.rs`. Niedrig bis mittel. Win32-Fehlerpfade und gemappte Bereiche testen.
- **Quelle** breathnature-coder/VIctory-NVIDIA-5070ti · `perf/29.05-5070ti` · [464a8195cf5c](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/commit/464a8195cf5c6620af10c234f3bc5d2aa947e553)

### Descriptor-Freigaben am Listenende bündeln

Mehrere dynamische Descriptor-Bereiche unter einer Allocator-Sperre freigeben. Der vollständige Pfad braucht die Folgecommits am Listenende. Das ist der interessante Teil von v1.0.8 für den i5, unabhängig vom Zen-2-Spezialpfad.

- **Port** Port nötig · `host.rs`. Mittel. Freigabereihenfolge und Heap-ID beim Port prüfen.
- **Quelle** iclytiktok/VIctory-NVIDIA · `perf/v1.0.8-zen2-hotpaths` · [0909d941901c](https://github.com/iclytiktok/VIctory-NVIDIA/commit/0909d941901c0c368d3882a596d076b1c71b9db6)
- **Zugehörige Änderungen** [c621b7bcc382](https://github.com/iclytiktok/VIctory-NVIDIA/commit/c621b7bcc3820c1b784390c886bc057579285cef) · [3b5a18c82869](https://github.com/iclytiktok/VIctory-NVIDIA/commit/3b5a18c82869997aaf4212101089151e481f2cf5) · [bcbe0025b437](https://github.com/iclytiktok/VIctory-NVIDIA/commit/bcbe0025b4372e0047c34d8b2286174e25dea4c2) · [Fork-PR #13](https://github.com/iclytiktok/VIctory-NVIDIA/pull/13)

### Refresh-Liste ohne zweite Allokation filtern

Die bereits gesichtete Refresh-Liste wird am Ort gekürzt. Reihenfolge und Flags bleiben erhalten, der zusätzliche Vektor entfällt.

- **Port** Port nötig · `host.rs`. Niedrig bis mittel. Der Fork setzt genau ein Flag pro Refresh voraus. Die Invariante im Zielpfad vor dem Port bestätigen.
- **Quelle** blacksonlight/VIctory-NVIDIA-2070 · `experimental/rtx2070-performance` · [8a266437bd29](https://github.com/blacksonlight/VIctory-NVIDIA-2070/commit/8a266437bd29a1e4764c2941be73134fb2bfb95f)

### Pipeline-Cache bei einem Kaltstart früher sichern

Der erste reguläre Save kann nach 30 Sekunden stattfinden. VICTORY_LIBRARY_SAVE_MADE löst standardmäßig nach 64 neuen Pipelines einen Save aus, 0 schaltet diese Schwelle ab. Hilft beim nächsten Start, wenn der erste Lauf früh abstürzt.

- **Port** Patch passt · `library.rs`. Niedrig bis mittel. Zusätzliche Platte-/Treiberarbeit am Save-Zeitpunkt gegen kürzere Neustarts messen.
- **Quelle** stasadance/VIctory-NVIDIA · `perf/v10k` · [a423791e6102](https://github.com/stasadance/VIctory-NVIDIA/commit/a423791e61021b77d4fcbcdd0e9ebefac2203ed0)

### VRAM-Fenster-Cache auf 8-GB-Karten begrenzen

Deaktiviert seine VRAM-Fenster-Speicherreserve standardmäßig bei höchstens 8 GB, solange F1 oder --set keinen Wert für VICTORY_CARD_WINDOWS_MB setzt. Der Fork beschreibt einen Regressionstest auf einer 4060 Ti mit dem alten Cache.

- **Port** Port nötig · `play.rs`. Mittel. Erst als Profil-A/B prüfen, weil Kopieraufwand und Residency sich gegensätzlich verschieben können.
- **Quelle** iclytiktok/VIctory-NVIDIA · `perf/v1.0.9-8gb-residency` · [c605e1a0ec5f](https://github.com/iclytiktok/VIctory-NVIDIA/commit/c605e1a0ec5f2e234ae6c7cade0aa5ba0050f124)
- **Zugehörige Änderungen** [2bc763cd4ccf](https://github.com/iclytiktok/VIctory-NVIDIA/commit/2bc763cd4ccffd5e29e4075c7be4ddadba0e04ea)

### Shadow-Refresh-Kopien zusammenfassen

Spart überflüssige Shadow-Sperren und fasst Kopien zusammen. Berührt anders als der Zen-2-spezifische SSE2-Patch den allgemeinen Refresh-Pfad.

- **Port** Port nötig · `shadow.rs`. Mittel. Korrektheit an Kopiergrenzen und Texturflackern kontrollieren.
- **Quelle** iclytiktok/VIctory-NVIDIA · `perf/v1.0.8-zen2-hotpaths` · [43d8086aab4e](https://github.com/iclytiktok/VIctory-NVIDIA/commit/43d8086aab4ed86415012924b3bf3f167e304f09)

### OOM-Retry pro Pipeline-Thread isolieren

Macht das Retry-Signal threadlokal und verwirft es bei einem Panic. Fügt Tests für konkurrierende Builds und Panic-Fälle hinzu.

- **Port** Port nötig · `refused.rs`, `make.rs`. Mittel. Beim Port mit den vorhandenen OOM-Retry-Regeln auf dem Zielbranch abgleichen.
- **Quelle** slyd3/VIctory-NVIDIA · `fix-oom-retry-thread-isolation` · [4af352135aa3](https://github.com/slyd3/VIctory-NVIDIA/commit/4af352135aa3f9f16c94a4ed5c059cde65864974) · [Fork-PR #1](https://github.com/superboynick/VIctory-NVIDIA/pull/1)

### Größte Textur-Mip unter VRAM-Druck aufschieben

VICTORY_PRESSURE_MIP_DROP ist ein Opt-in für kleine Budgets. Eine große Top-Mip darf zurückstehen, wenn die kleinere Kette vollständig verfügbar ist und die Textur keine GPU-Writes hat. Der Branch enthält Folgeänderungen für komprimierte Texturen und Tests.

- **Port** Port nötig · `tiles.rs`, `resource.rs`. Mittel bis hoch. Rückkehr zur vollen Detailstufe und Pop-in gegen VRAM-Gewinn prüfen.
- **Quelle** LeonardWernke/VIctory-NVIDIA · `combined-split-residency` · [d73180aaa0ef](https://github.com/LeonardWernke/VIctory-NVIDIA/commit/d73180aaa0efc07d522971270710807705836aa7)
- **Zugehörige Änderungen** [919ab6e8164c](https://github.com/LeonardWernke/VIctory-NVIDIA/commit/919ab6e8164cb6047ea257a956e7fb5ab9db250f) · [c15cfadf14cf](https://github.com/LeonardWernke/VIctory-NVIDIA/commit/c15cfadf14cfeefe77ab46fcaf65db87b1d8ac18)

### Parallele Shadow-Refreshes ohne verschachtelte Worker blockieren

Gruppiert disjunkte Refresh-Bereiche pro Shadow. Relevant, wenn parallele Refreshes am Zielstand bislang an Deadlocks oder langen Waits hängen.

- **Port** Port nötig · `host.rs`. Hoch. Gruppenbildung und Ausführungsreihenfolge im Zielbranch nachvollziehen.
- **Quelle** ForthtuN/VIctory-NVIDIA · `ps5-layout-05-perf4` · [15e8cb3c971e](https://github.com/ForthtuN/VIctory-NVIDIA/commit/15e8cb3c971eebd1b6ad4e11aab93d2ec646e015)

### Ambient-Depth-Lesezugriff an die tatsächliche View anpassen

Begrenzt Depth-Loads zusätzlich auf die Abmessung der gebundenen View. Das vermeidet Reads außerhalb der View, die besonders bei Proton/Vulkan undefiniert sind.

- **Port** Patch passt · `ambient.rs`. Niedrig bis mittel. Eine betroffene Szene und Alias-/Mip-Views als Regression prüfen.
- **Quelle** stasadance/VIctory-NVIDIA · `perf/v10k` · [a14500e12f40](https://github.com/stasadance/VIctory-NVIDIA/commit/a14500e12f406f6272e0b976cc2da6a155d10828)

### Textur-Sweep vom Submit-Thread entkoppeln

Verschiebt das Durchsuchen freigebbarer Texturen auf einen Helfer. VICTORY_SWEEP_THREAD=0 stellt den bisherigen Ablauf wieder her. Relevant bei periodischen Framezeitspitzen.

- **Port** Port nötig · `host.rs`. Hoch. Der Lebenszyklus des Helfers und konkurrierende Slot- und Residency-Änderungen brauchen Tests.
- **Quelle** leo-pansonato/VIctory-NVIDIA · `lowmem` · [6511d80a47d6](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/6511d80a47d6a12902498d8705a48ebd71f9125d)

## Weitere Fork-Commits

Commit-Titel, wichtigste geänderte Dateien und Patch-Status. Bei einem verlinkten PR bezieht sich der Patch-Status auf den einzelnen Commit.

### Weitere Forks

#### [Ahmedx360/VIctory-NVIDIA](https://github.com/Ahmedx360/VIctory-NVIDIA)

- Optimize changed-run collection allocation · `main` · Patch passt · `shadow.rs` · [95d6c44a54d5](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/95d6c44a54d56204f897cb1aa10e4a667446f322)
- Mirror list scratch reads into device-local VRAM · `main` · Port nötig · `host.rs` · [efcc79758884](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/efcc7975888413bf96672ded7bcc6f0051a3e8a7)
- Fix scratch tuple use in placed copies · `main` · Patch passt · `place.rs` · [b86c20f05b2b](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/b86c20f05b2b6853a5e0e127a30ec7cad7bf866a)
- Give the render-target reserve back and stop cutting the view heap in half · `perf/log-driven-optimizations` · Port nötig · `resource.rs`, `host.rs` · [1349713d60b6](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/1349713d60b672eaecbbb60d15b7e1ace8121271)
- Remember pipeline first-use order for warm-up scheduling · `perf/xmem-inspired-nvidia-optimizations` · Port nötig · `library.rs` · [74e959960e33](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/74e959960e3357e9f4b85b18e4be08611ab8cde1)
- Prioritize early pipeline warm-up by historical use order · `perf/xmem-inspired-nvidia-optimizations` · Port nötig · `make.rs` · [8d63f7b3e987](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/8d63f7b3e987e6c64833924bba2d4ba42221ee1e)
- Set pipeline queue states in ordering tests · `perf/xmem-inspired-nvidia-optimizations` · Port nötig · `make.rs` · [4dd3a03e5695](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/4dd3a03e56957e8dafc006b20c82d2f72d64870a)
- Let the many threads run on the slow cores, and keep them at normal priority · `perf/log-driven-optimizations` · Port nötig · `cores.rs`, `host.rs` · [f42be5235d95](https://github.com/Ahmedx360/VIctory-NVIDIA/commit/f42be5235d95b5eda83fd08a01a26380ee3d84bc) · [Fork-PR #1](https://github.com/Ahmedx360/VIctory-NVIDIA/pull/1)

#### [ALENCARTE/VIctory-NVIDIA](https://github.com/ALENCARTE/VIctory-NVIDIA)

- shadow: log why host copies of title memory are kept (VICTORY_SHADOW_CENSUS) · `shadow-census` · Patch passt · `shadow.rs` · [eb0682c29ee9](https://github.com/ALENCARTE/VIctory-NVIDIA/commit/eb0682c29ee9e490ba8340a4b77d96bef7b34964)
- shadow: let host copies of title memory go sooner on 32 GB PCs (untested) · `blind-ram-release` · Port nötig · `shadow.rs` · [124251237d05](https://github.com/ALENCARTE/VIctory-NVIDIA/commit/124251237d055b47b134cc7333ee5e6a56595af6)

#### [Alxspb/VIctory-NVIDIA](https://github.com/Alxspb/VIctory-NVIDIA)

- Broadside-RT port: submit thread, lean memory, parallel submit, streaming · `sync/20261130` · Port nötig · `memory.rs`, `lean.rs` · [e2e100eab2bc](https://github.com/Alxspb/VIctory-NVIDIA/commit/e2e100eab2bcae4851532df4ad02719f1b059f93)
- Misc (1/2): frame pacing, pipeline waits, view heaps, CI · `sync/20261130` · Port nötig · `host.rs`, `release-win.yml` · [28a643b460b6](https://github.com/Alxspb/VIctory-NVIDIA/commit/28a643b460b6fcd0d5b3c9529b3863734b9404ac)
- Misc (2/2): the view-heap remap, panics in the log, the crash report · `sync/20261130` · Port nötig · `host.rs`, `shader.rs` · [04b0720a4589](https://github.com/Alxspb/VIctory-NVIDIA/commit/04b0720a4589b2ca764a4ba2bf8c34ea1726e32c)

#### [atox07/VIctory-NVIDIA-Equinox](https://github.com/atox07/VIctory-NVIDIA-Equinox)

- Instrument seven verified host.rs hunks only: timestamp boundaries and wait telemetry, preserving all queue operations and fence ordering · `series-x-draw-cap-test` · Port nötig · `host.rs` · [93f4b864d709](https://github.com/atox07/VIctory-NVIDIA-Equinox/commit/93f4b864d7093ca94ce0e8f0ed0389c50bc525d5)
- Change only three verified hunks in State::dispatch: opt-in exact CS bypass and paired GPU timing; all other draw.rs lines verified identical · `series-x-draw-cap-test` · Port nötig · `draw.rs` · [f4544db3ff3e](https://github.com/atox07/VIctory-NVIDIA-Equinox/commit/f4544db3ff3e81cdfeb632ae228cfa0d8911151e)
- Add 16 verified reporting-only lines for GPU dispatch top five; allocator and copy modes verified byte-identical · `series-x-draw-cap-test` · Port nötig · `copystat.rs` · [0d1f745b3e0c](https://github.com/atox07/VIctory-NVIDIA-Equinox/commit/0d1f745b3e0c3a5769e7831980591b1a50396850)
- Extend GPU frame telemetry only; verified all unrelated source lines unchanged · `series-x-draw-cap-test` · Port nötig · `draw.rs` · [cfe96be477d3](https://github.com/atox07/VIctory-NVIDIA-Equinox/commit/cfe96be477d35759683dedecfa33cc83f0a1e97a)
- Emit GPU profile with existing QPC submit and fence measurements · `series-x-draw-cap-test` · Port nötig · `frame_profiler.rs` · [c32e94e4eeaf](https://github.com/atox07/VIctory-NVIDIA-Equinox/commit/c32e94e4eeafd3ded2dc19a99773d65a8d421f3a)

#### [BaRian29/VIctory-NVIDIA](https://github.com/BaRian29/VIctory-NVIDIA)

- victory launcher: every word of its window in English · `on-upstream` · Port nötig · `launcher.rs` · [0086a4472706](https://github.com/BaRian29/VIctory-NVIDIA/commit/0086a4472706a0b81b280c6bff10d792d7f6d062)

#### [bigboss22869/VIctory-RTX5070Ti](https://github.com/bigboss22869/VIctory-RTX5070Ti)

- Launchers: DirectStorage on 6 threads at the lowest priority (camera turning 21.5-21.9 fps against 20.8-20.9, frames over 100 ms a quarter); publish gives up on a held lock (VICTORY_PUBLISH_TRY=1, off); placed textures made outside the table's lock (VICTORY_PLACED_OUTSIDE=1, off) · `rtx5070ti` · Port nötig · `resource.rs`, `watch.rs` · [f2ceb531a2e0](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/f2ceb531a2e009395b112aebe67f2a880dad845a)
- Placed textures made outside the table's lock: the build fix (the lock taken again in the same branch) · `rtx5070ti` · Port nötig · `resource.rs` · [998fb86cfde0](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/998fb86cfde078df438d7c28db602f7c3f12b6ed)
- Launchers: VICTORY_READBACK_POOL=1 by default (camera turning, four pairs about +2%) · `rtx5070ti` · Port nötig · `play.rs`, `play-foxhound.ps1` · [d04c942882ca](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/d04c942882ca700b47f5a4bf689522d6c9a20687)
- Placed textures' answers kept on each thread (VICTORY_PLACED_CACHE=1, off); list threads above normal (VICTORY_LIST_RAISED=1, off). Both measured with no gain · `rtx5070ti` · Port nötig · `resource.rs`, `thin.rs` · [374713b63de0](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/374713b63de0396787166c37cb4968d6d98bf1b3)
- Write watch: upstream 897b0f92 (refused ranges kept unasked; VICTORY_REFUSED_KEEP=1, off here), 06ff01a6 (texture refreshes ask only whether anything is newer), 9780f5c4 (written page parts coalesced into copy runs) · `rtx5070ti` · Port nötig · `watch.rs`, `texture.rs` · [0bf5bf09da4d](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/0bf5bf09da4d643297198af67d388c6bd590b0e4)
- Launchers: VICTORY_GUARD_SPIN=200 by default (camera turning 21.7-22.0 fps against 20.9-21.4) · `rtx5070ti` · Port nötig · `play.rs`, `play-foxhound.ps1` · [820a1e213ba5](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/820a1e213ba58a5fe48d24a2ec44b2769a201180)
- Swap chain buffers (VICTORY_SWAP_BUFFERS=‹2..4›, 2 by default): with frame generation the submitting thread stood in the present waiting for a buffer · `rtx5070ti` · Port nötig · `host.rs` · [bd73c5ad5494](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/bd73c5ad549474453ef855dbdc36f660fc92c61a)
- ask_early: the diagnostics switch only in diagnostics builds (the release build did not compile) · `rtx5070ti` · Port nötig · `watch.rs` · [43ea1a7a1545](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/43ea1a7a1545f570ccab6a2a8fc2e024db5ebb86)
- Streamline: VICTORY_REFLEX_MODE=‹0..2› (1 by default) and VICTORY_REFLEX_ASIDE=1 (slReflexSleep on a thread of its own, off) · `rtx5070ti` · Port nötig · `streamline.rs`, `abi.rs` · [18ef10541d68](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/18ef10541d68faea42bcd43f329b3eab12f57df3)
- Launchers: VICTORY_TITLE_AFFINITY=0 and VICTORY_TITLE_BOOST_KEEP=1 by default (camera turning 23.0-23.1 fps against 22.0-22.6) · `rtx5070ti` · Port nötig · `play.rs`, `play-foxhound.ps1` · [07d08694ee23](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/07d08694ee23ea4dc48ad4a6519f93cfedcbe99f)
- VICTORY_PROCESS_PRIORITY=high: the high class, a try (camera turning 20.9 / 22.0 fps against 23.0 / 23.1 above normal: not taken) · `rtx5070ti` · Patch passt · `runtime.rs` · [4bd2db4bb176](https://github.com/bigboss22869/VIctory-RTX5070Ti/commit/4bd2db4bb17645fa58a9460e29caeba9ea1fcd3c)

#### [blacksonlight/VIctory-NVIDIA-2070](https://github.com/blacksonlight/VIctory-NVIDIA-2070)

- perf: make per-shader first-bind logging optional · `experimental/rtx2070-performance` · Patch passt · `pipeline.rs` · [a2ded4edc1c7](https://github.com/blacksonlight/VIctory-NVIDIA-2070/commit/a2ded4edc1c7f3b9acac9d8d5d93094e058d4af8)
- perf: suppress repetitive buffer allocation logs in quiet benchmark mode · `experimental/rtx2070-performance` · Patch passt · `shadow.rs` · [cc54ad5e2185](https://github.com/blacksonlight/VIctory-NVIDIA-2070/commit/cc54ad5e2185e2e32030ad6532c07cf9aa4121db)

#### [breathnature-coder/VIctory-NVIDIA-5070ti](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti)

- ci: exercise memory benchmarks in separate sync and relay processes and report GPU skips · `perf/29.05-5070ti` · Port nötig · `5070ti-diagnostics.yml` · [22daffcc2dc1](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/commit/22daffcc2dc10ca8b554db2044fa41373d002772)
- ci: run GPU-independent page range coverage regression test · `perf/29.05-5070ti` · Port nötig · `5070ti-diagnostics.yml` · [c23302cec58e](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/commit/c23302cec58ee6aa44f276da0aca0404f35d44b0)
- ci: compare relay steady-state buffer recycling on and off · `perf/29.05-5070ti` · Port nötig · `5070ti-diagnostics.yml` · [a35bc38de664](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/commit/a35bc38de66428272485a07de2a2bb0229a34d43)
- perf(recycle): expose bounded per-kind buffer pool budget for A/B testing · `perf/29.05-5070ti` · Patch passt · `recycle.rs` · [bff233af3310](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/commit/bff233af3310affd1779dcba86c5753cb618381b)

#### [cachenetworks/VIctory-NVIDIA](https://github.com/cachenetworks/VIctory-NVIDIA)

- Persist shader pipeline cache and align warmup settings · `main` · Port nötig · `library.rs`, `make.rs` · [0cf1fa076d3c](https://github.com/cachenetworks/VIctory-NVIDIA/commit/0cf1fa076d3cee056f2c2149beebb9091b1a1fd9)

#### [choochiiix/Code-Lyoko-](https://github.com/choochiiix/Code-Lyoko-)

- Fix shader atomic subtraction after upstream PR integration · `main` · Port nötig · `bitcode.rs` · [a621490db51b](https://github.com/choochiiix/Code-Lyoko-/commit/a621490db51b07ec2b2457f030981a597a56ed3b)
- Reconcile GPU code and fixtures from the upstream PR integration · `main` · Port nötig · `shadow.rs`, `card_steps.rs` · [40bc0e08f982](https://github.com/choochiiix/Code-Lyoko-/commit/40bc0e08f98271ef22bb014f8ef8c244c9e711aa)
- Reduce frame preparation and copy-back overhead · `main` · Port nötig · `host.rs`, `land.rs` · [06829da31f80](https://github.com/choochiiix/Code-Lyoko-/commit/06829da31f80aa2c9024f54bd5b39862bead0ed2)
- Place the fullscreen backdrop behind the game at creation · `build/integrated-windows` · Port nötig · `lifecycle.rs` · [8e58236bbaf0](https://github.com/choochiiix/Code-Lyoko-/commit/8e58236bbaf035b782d549240293e6591cd16ff6) · [Fork-PR #1](https://github.com/choochiiix/Code-Lyoko-/pull/1)

#### [CwWwWwW/VIctory-NVIDIA](https://github.com/CwWwWwW/VIctory-NVIDIA)

- GPU memory: trim command allocators by default on a small host, and count them in the ledger · `feat/pc-native-memory` · Port nötig · `host.rs`, `residency.rs` · [4f862713cf35](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/4f862713cf35f2e735cb8e42e5afcb14bf775b21)
- GPU memory: the copies' CPU mirrors live in file pages by default on a small host · `feat/pc-native-memory` · Port nötig · `shadow.rs` · [2ad9018ee7c8](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/2ad9018ee7c86c5c1d4003939ce313a9711e5fb7)
- GPU memory: the compile floors and the screen pass wait are set for the host · `feat/pc-native-memory` · Port nötig · `memguard.rs`, `make.rs` · [e5e0d3876044](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/e5e0d3876044feaf82b62af8df910c314071539b)
- GPU memory: every new default comes from the host, not from the test laptop · `feat/pc-native-memory` · Port nötig · `host.rs`, `memguard.rs` · [7ab404538518](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/7ab4045385181addd71f2b6917aee0f243fff99b)
- GPU memory: D1 phase 1 lands - a take-mode merge, behind its A/B switch · `feat/pc-native-memory` · Port nötig · `safecopy.rs`, `land.rs` · [de845756f387](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/de845756f387844a88f61bffafe8f5ed62806452)
- GPU memory: the take-mode A/B, recorded, and what the default flip still needs · `feat/pc-native-memory` · Port nötig · `land.rs` · [2803b1351bee](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/2803b1351beed65ef95ee24d88bef05e0a6e920c)
- GPU memory: the take-mode merge is withdrawn - the CPU side is the reference, not a bridge · `feat/pc-native-memory` · Port nötig · `safecopy.rs`, `tests.rs` · [e153b5ca54fa](https://github.com/CwWwWwW/VIctory-NVIDIA/commit/e153b5ca54fa6f416b58a0a3c0b183f371e04030)

#### [Dastano/VIctory-NVIDIA](https://github.com/Dastano/VIctory-NVIDIA)

- shader: native RT starts a peeled ray query without the title's root word; diagnostics for reading a trace's path · `fox/master` · Port nötig · `DXR-PORT.md`, `rayquery_lower.rs` · [d7b92a9e9f8f](https://github.com/Dastano/VIctory-NVIDIA/commit/d7b92a9e9f8fc87871da2fc03455fbcc4819515e)
- shader: the gather programs' AnyHit traversals lift (step test against an immediate, address proof past a masked write, deeper lane search); AnyHit lifting is the default under native RT · `fox/master` · Port nötig · `address.rs`, `rayquery_lift.rs` · [1c57fa8c80c7](https://github.com/Dastano/VIctory-NVIDIA/commit/1c57fa8c80c7a3a73fa57884b82ebbc578ca7fd5)
- shader: native RT gives the scalar root word of a shared top level too (the sun's and the distant shadow traces never started); docs: the gather traces in the game (r240-r246) · `fox/master` · Port nötig · `DXR-PORT.md`, `lower.rs` · [bcfeb0f20d81](https://github.com/Dastano/VIctory-NVIDIA/commit/bcfeb0f20d81ca7e63e7fd03bcadb7ed4117daf1)
- ambient: VICTORY_AMBIENT_RT=‹least›[,‹most›], the band the traced diffuse light is kept in under native RT (default 1,4: as before) · `fox/master` · Port nötig · `ambient.rs` · [b56c8d8404b2](https://github.com/Dastano/VIctory-NVIDIA/commit/b56c8d8404b2891f26d901a916db43358088dc0e)

#### [deivca/VIctory-NVIDIA](https://github.com/deivca/VIctory-NVIDIA)

- Lean: enable menu feature (F5 box draws) + reflection estimate on (fix pink glass) · `lean` · Port nötig · `Cargo.toml`, `Cargo.toml` · [d1ffad9c451e](https://github.com/deivca/VIctory-NVIDIA/commit/d1ffad9c451eb58267625e4a2755d4bfceead6f7)

#### [DkNabeel/victory-nvidia](https://github.com/DkNabeel/victory-nvidia)

- Resolve Cargo.lock without compiling before locked CI checks · `main` · Port nötig · `ci.yml` · [bb120ae72ad8](https://github.com/DkNabeel/victory-nvidia/commit/bb120ae72ad8cb896b31e85c952b6a863e19fd52)
- Remove obsolete shader cache switch from key coverage · `main` · Port nötig · `shader_cache.rs` · [0a53e21b3597](https://github.com/DkNabeel/victory-nvidia/commit/0a53e21b3597a2cada46692e6007f98d963fb251)
- Correct shader cache key switch count · `main` · Port nötig · `shader_cache.rs` · [25c1a216bc22](https://github.com/DkNabeel/victory-nvidia/commit/25c1a216bc22a0ce7f56bcf4cdf460b024a92246)
- Fix card-steps test access to learned pages · `main` · Port nötig · `card_steps.rs` · [7e833b7922cf](https://github.com/DkNabeel/victory-nvidia/commit/7e833b7922cf4a3ec76d7e404722fb6348924b71)
- Remove stale oracle variables from shader switch test · `main` · Port nötig · `shader_cache.rs` · [38b1493adbfb](https://github.com/DkNabeel/victory-nvidia/commit/38b1493adbfbb208c1400ed9a588e920a4a800a8)
- Make shared scratch GPU fill test robust to host scheduling · `main` · Patch passt · `card_steps.rs` · [5dcb00942ab3](https://github.com/DkNabeel/victory-nvidia/commit/5dcb00942ab38b551a9d9fc1c92d40cabc64b7a1)
- Make cross-wave GPU test tolerate unavailable CI hardware · `main` · Patch passt · `intersect_tests.rs` · [12b6f9a15ade](https://github.com/DkNabeel/victory-nvidia/commit/12b6f9a15ade1ea7e775d44ee29a5819b1bf66fd)
- Skip hardware-only shader references when CI has no compatible GPU · `main` · Patch passt · `wave64_tests.rs` · [90e8c95aac92](https://github.com/DkNabeel/victory-nvidia/commit/90e8c95aac923ceac6c48f747ce1692f32724530)

#### [dmitthedazed/VIctory-NVIDIA](https://github.com/dmitthedazed/VIctory-NVIDIA)

- Laptop build: Raptor Lake code, thin LTO, GitHub Actions workflow and Proton launcher · `laptop-build` · Patch passt · `laptop-build.yml`, `play-laptop.sh` · [4acd86c4ab0c](https://github.com/dmitthedazed/VIctory-NVIDIA/commit/4acd86c4ab0cc2b6161285dc1f0840cc853dca49)
- play-laptop.sh: VRAM budget 7200 MB, nearly all of the card [skip ci] · `laptop-build` · Port nötig · `play-laptop.sh` · [77280d8ca509](https://github.com/dmitthedazed/VIctory-NVIDIA/commit/77280d8ca509daf674450cd805786afb99abf043)
- Write-combined copies: one side in mapped card memory by default on small-RAM hosts · `laptop-build` · Patch passt · `shadow.rs` · [1793860ae0ed](https://github.com/dmitthedazed/VIctory-NVIDIA/commit/1793860ae0ed47adbb2b5050c8615ab123c9438b)
- play-laptop.sh: preload mode (play --preload with the same settings) [skip ci] · `laptop-build` · Port nötig · `play-laptop.sh` · [901903e996d4](https://github.com/dmitthedazed/VIctory-NVIDIA/commit/901903e996d41c5268c31609884f0709adb047b3)

#### [docerol/VIctory-NVIDIA](https://github.com/docerol/VIctory-NVIDIA)

- proton: vkd3d-proton git, view-tree wineserver, FSR fetcher, mission 8 reports · `mission8/upstream-sync` · Patch passt · `VICTORY_NVIDIA_MISSION7_BASELINE.md`, `VICTORY_NVIDIA_MISSION8_UPSTREAM_SYNC.md` · [10d0db830248](https://github.com/docerol/VIctory-NVIDIA/commit/10d0db830248d2022692bbaa85a317e8b71c836f)

#### [dyshay/VIctory-NVIDIA](https://github.com/dyshay/VIctory-NVIDIA)

- Renderer port 6 (VICTORY_PORT_GUARD=1, off by default, A/B-able): a refresh makes the blocks it guards read-only with the guards' lock let go; the guards' lock held and waited per frame by line · `port-guard` · Port nötig · `watch.rs`, `copystat.rs` · [ca21195b2b08](https://github.com/dyshay/VIctory-NVIDIA/commit/ca21195b2b086483d9d49715bf8b2936bb739dc9)

#### [erickgarciasoftensistemas-commits/VIctory-NVIDIA](https://github.com/erickgarciasoftensistemas-commits/VIctory-NVIDIA)

- Publish tested scene-stability source snapshot from local 8312dd39 · `eval/scene-stability` · Port nötig · `list.rs`, `list_memory.rs` · [d09c51ffaaa3](https://github.com/erickgarciasoftensistemas-commits/VIctory-NVIDIA/commit/d09c51ffaaa3d0b2744e18a6c9c22cdefe33028f)

#### [ForthtuN/VIctory-NVIDIA](https://github.com/ForthtuN/VIctory-NVIDIA)

- Recover idle textures under combined RAM/VRAM pressure and reduce descriptor churn · `ps5-layout-build` · Port nötig · `resource.rs`, `shadow.rs` · [f3ac174c0dad](https://github.com/ForthtuN/VIctory-NVIDIA/commit/f3ac174c0dad832e316f4e1f68dea58bcc761b4a)
- Batch descriptor retirements inside list chunks and skip declared CBV listing · `ps5-layout-05-perf2` · Port nötig · `host.rs`, `draw.rs` · [eeab41f7e974](https://github.com/ForthtuN/VIctory-NVIDIA/commit/eeab41f7e9741540cc273aca8b6c3d11d600a5dd)
- Skip empty submit and prelude bookkeeping, cache command-list interfaces · `ps5-layout-05-perf2` · Port nötig · `host.rs`, `card_steps.rs` · [b4d108648f13](https://github.com/ForthtuN/VIctory-NVIDIA/commit/b4d108648f130fbdc6ef59fc1041fe4a67102503)
- Stream refresh spans, linearize stale-page scans and preserve pending texture marks · `ps5-layout-05-perf2` · Port nötig · `host.rs`, `shadow.rs` · [443bc6789189](https://github.com/ForthtuN/VIctory-NVIDIA/commit/443bc6789189d6d29cacf05ae82d240abd19137c)
- Adapt PR 3474: retry memory-refused pipelines and serialize compiles under pressure · `ps5-layout-05-perf3` · Port nötig · `compilemem.rs`, `library.rs` · [7b5ab1e9f750](https://github.com/ForthtuN/VIctory-NVIDIA/commit/7b5ab1e9f7502b50902efe58e3ca904152d4c3df)
- Refresh exact named memory runs and batch descriptor writes; use guarded heap journal · `ps5-layout-05-perf3` · Port nötig · `host.rs`, `descriptor.rs` · [33e497b7f6a9](https://github.com/ForthtuN/VIctory-NVIDIA/commit/33e497b7f6a9c4872a2ef5fae5e9dd78cc8df5d4)
- Protect quick host-only texture refaults and resume budgeted sweep slices · `ps5-layout-05-perf4` · Port nötig · `resource.rs`, `copystat.rs` · [7ef4da904fd5](https://github.com/ForthtuN/VIctory-NVIDIA/commit/7ef4da904fd52577b9dd660a9550f59933fac67c)

#### [gabrielsouza250g/VIctory-NVIDIA](https://github.com/gabrielsouza250g/VIctory-NVIDIA)

- Sampled marks: what is not read back yet does not make a texture unread · `gabriel-05` · Port nötig · `sampled.rs` · [5034e99d8414](https://github.com/gabrielsouza250g/VIctory-NVIDIA/commit/5034e99d8414c9d660cfc6a6e92ae584aacc438a)
- GPU: host lists share command allocators, staging grows later on small hosts · `gabriel-05` · Port nötig · `alloc_census.rs`, `host.rs` · [d17fc273b234](https://github.com/gabrielsouza250g/VIctory-NVIDIA/commit/d17fc273b2343ed67c67ecded05a70563b44fc40)

#### [Gauss999/VIctory-NVIDIA](https://github.com/Gauss999/VIctory-NVIDIA)

- formats/bcpack: align ref_oracle BC7 dictionary indices with Tables::parse · `fix/bc7-oracle-parity` · Port nötig · `bcpack.rs` · [4abb9c0385d7](https://github.com/Gauss999/VIctory-NVIDIA/commit/4abb9c0385d731bb723a5983fb7f6d6313c0c087)

#### [ghptc/VIctory-NVIDIA](https://github.com/ghptc/VIctory-NVIDIA)

- GPU: release an idle pipeline waiter after memory cooldown expires · `integration/linux` · Port nötig · `make.rs` · [f363b8ac66f2](https://github.com/ghptc/VIctory-NVIDIA/commit/f363b8ac66f2bdfb3673328a4843e035ffa25b0c)
- GPU: keep unlocked relay waits out of the submit clock · `candidate/driving-5330` · Port nötig · `gaps.rs`, `host.rs` · [a67df5c9f7f4](https://github.com/ghptc/VIctory-NVIDIA/commit/a67df5c9f7f4dace8acd3d2b24722db62b77b869)

#### [Hellwire/VIctory-NVIDIA](https://github.com/Hellwire/VIctory-NVIDIA)

- Specialize the compute texture tile and inspect actual snapshot backing · `perf/series-s-benchmark` · Port nötig · `compute_texture_tile.rs`, `compute_tile_alias_profile.rs` · [2990cc6d3515](https://github.com/Hellwire/VIctory-NVIDIA/commit/2990cc6d3515d4f74b6a837cda09d01897cad064)
- Trim one proven unused gap from a large graphics shadow refresh · `perf/series-s-benchmark` · Port nötig · `front_span_profile.rs`, `host.rs` · [d3daa058c5e7](https://github.com/Hellwire/VIctory-NVIDIA/commit/d3daa058c5e781ec22c77187af4f58ad5047bd77)
- Limit optional GPU timestamps to selected pipeline names · `perf/series-s-benchmark` · Patch passt · `cardmeter.rs` · [e60404ff34dd](https://github.com/Hellwire/VIctory-NVIDIA/commit/e60404ff34dd58e270e656348c1dcb8c7523523b)
- Trace title copy aliases in graphics shadow refreshes · `perf/series-s-benchmark` · Port nötig · `inplace.rs`, `front_span_profile.rs` · [f3ff451493b1](https://github.com/Hellwire/VIctory-NVIDIA/commit/f3ff451493b17d68a4f7e312a5eaa4d8cd7c59bc)
- Reuse verified mesh and pixel shader residency marks · `perf/series-s-benchmark` · Port nötig · `pixel_sampled_marks.rs`, `mesh_loop_sampled_marks.rs` · [74aac8f2d9e2](https://github.com/Hellwire/VIctory-NVIDIA/commit/74aac8f2d9e23ac353a4ef51763bdc7271b944b1)
- Trace origins and costs of full graphics shadow refreshes · `perf/series-s-benchmark` · Port nötig · `front_span_profile.rs`, `host.rs` · [68cc2222d136](https://github.com/Hellwire/VIctory-NVIDIA/commit/68cc2222d136bc6d02b3e9cca16b814280bfad8d)
- Identify descriptor readers requesting full graphics refreshes · `perf/series-s-benchmark` · Port nötig · `front_descriptor_profile.rs`, `draw.rs` · [1710949203f7](https://github.com/Hellwire/VIctory-NVIDIA/commit/1710949203f70ad0beec8ee49ad827d1d5d81b71)

#### [icher06/VIctory-NVIDIA](https://github.com/icher06/VIctory-NVIDIA)

- Integrate benchmark v5 with shared QPC telemetry · `integration/benchmark-v5-telemetry` · Port nötig · `bench_telemetry.py`, `tests.rs` · [aae748611052](https://github.com/icher06/VIctory-NVIDIA/commit/aae7486110526e0e868d0cdab18b10ee3bfdbfee) · [Fork-PR #10](https://github.com/icher06/VIctory-NVIDIA/pull/10)

#### [iclytiktok/VIctory-NVIDIA](https://github.com/iclytiktok/VIctory-NVIDIA)

- Use SSE2 for small fault-safe copies on Zen 2 CPUs · `perf/v1.0.8-zen2-hotpaths` · Port nötig · `safecopy.rs` · [3e5e545c125e](https://github.com/iclytiktok/VIctory-NVIDIA/commit/3e5e545c125e65a7d44157479d92f8cac1dd8a63)
- Batch dynamic descriptor releases across heap lists · `perf/v1.0.8-zen2-hotpaths` · Port nötig · `descriptor.rs` · [c621b7bcc382](https://github.com/iclytiktok/VIctory-NVIDIA/commit/c621b7bcc3820c1b784390c886bc057579285cef)
- Use batched descriptor releases at list completion · `perf/v1.0.8-zen2-hotpaths` · Port nötig · `draw.rs` · [3b5a18c82869](https://github.com/iclytiktok/VIctory-NVIDIA/commit/3b5a18c82869997aaf4212101089151e481f2cf5)
- Move retired GPU resource cleanup off the submission thread · `perf/v1.0.8-zen2-hotpaths` · Port nötig · `host.rs` · [0c1572171278](https://github.com/iclytiktok/VIctory-NVIDIA/commit/0c1572171278c69a048147c2f85df7670d839c32)
- Parallelise many medium copy runs when they form multiple jobs · `perf/v1.0.8-zen2-hotpaths` · Port nötig · `shadow.rs` · [a4ef7670acb0](https://github.com/iclytiktok/VIctory-NVIDIA/commit/a4ef7670acb019f9536c67afac7e4e91030d5e94)
- Retain single-range release adapter for allocator unit tests · `perf/v1.0.8-zen2-hotpaths` · Port nötig · `host.rs` · [bcbe0025b437](https://github.com/iclytiktok/VIctory-NVIDIA/commit/bcbe0025b4372e0047c34d8b2286174e25dea4c2) · [Fork-PR #13](https://github.com/iclytiktok/VIctory-NVIDIA/pull/13)
- Tune texture pooling and helper priority for 8 GB cards · `perf/v1.0.9-8gb-residency` · Port nötig · `play.rs` · [70470d97f274](https://github.com/iclytiktok/VIctory-NVIDIA/commit/70470d97f274672a63b2a0c1a334e1d87162589f)
- Expose physical RAM for GPU residency policy · `perf/v1.0.9-8gb-residency` · Port nötig · `residency.rs` · [8454e592393f](https://github.com/iclytiktok/VIctory-NVIDIA/commit/8454e592393facd05529d869110bde1958987fb7)
- Prioritise committed local render targets under 8 GB VRAM pressure · `perf/v1.0.9-8gb-residency` · Port nötig · `host.rs` · [2bc763cd4ccf](https://github.com/iclytiktok/VIctory-NVIDIA/commit/2bc763cd4ccffd5e29e4075c7be4ddadba0e04ea)

#### [iGlideForever/VIctory-iGL-NVIDIA](https://github.com/iGlideForever/VIctory-iGL-NVIDIA)

- Launcher: 524,288 dynamic descriptor slots, the most it takes (VICTORY_DYNAMIC_SLOTS) · `RTX5080Laptop` · Port nötig · `play-foxhound.ps1`, `README.md` · [d035e49e41eb](https://github.com/iGlideForever/VIctory-iGL-NVIDIA/commit/d035e49e41ebdde06661a652edf1056075d2eca1)

#### [JoeFloresXv/VIctory-NVIDIA](https://github.com/JoeFloresXv/VIctory-NVIDIA)

- Disable automatic texture-slot eviction for .05 comparison · `test/slot-eviction-off` · Port nötig · `play.rs` · [c19ff3bb4de5](https://github.com/JoeFloresXv/VIctory-NVIDIA/commit/c19ff3bb4de5d101bd6df279a4998f60f960ad85)

#### [JustOptimize/VIctory-Enhanced](https://github.com/JustOptimize/VIctory-Enhanced)

- scripts: build and Proton test scripts take CARGO_TARGET_DIR (and VICTORY_REPO for the build) from the environment · `main` · Port nötig · `build-stall-fix.sh`, `test-placeholder-proton.sh` · [f7defb51c759](https://github.com/JustOptimize/VIctory-Enhanced/commit/f7defb51c7598caec9745062da6c91e37a1a4f5c)
- scripts: batch-checks.sh (clippy gates, release build, Proton tests) and VICTORY_TEST_PKG for the Proton test script · `main` · Port nötig · `batch-checks.sh`, `test-placeholder-proton.sh` · [6e125fda8fb6](https://github.com/JustOptimize/VIctory-Enhanced/commit/6e125fda8fb609df63653b68875e88e734ad17ac)
- GameInput tests: no unwrap() on a Some built two lines earlier (clippy, from PR #2734's test) · `main` · Port nötig · `gameinput.rs` · [2341fe452ced](https://github.com/JustOptimize/VIctory-Enhanced/commit/2341fe452cedfac7909c4e650f289626e905d0e6)
- shader_cache: KEYED holds 47 names (PR #2372 added VICTORY_SAMPLED_PROTECT to 46) · `main` · Port nötig · `shader_cache.rs` · [0da109aba8bf](https://github.com/JustOptimize/VIctory-Enhanced/commit/0da109aba8bf1d7dc3f2db6d013b89883957c485)

#### [KapoorMedicos/VIctory-NVIDIA](https://github.com/KapoorMedicos/VIctory-NVIDIA)

- Tile the ambient lighting gather shader · `perf/frame-time` · Port nötig · `ambient.rs` · [16d5bd35f61d](https://github.com/KapoorMedicos/VIctory-NVIDIA/commit/16d5bd35f61d5c73146dbcda88256e4175ed88ea)
- Retry host pipeline creation after allocation failures · `perf/frame-time` · Port nötig · `make.rs`, `host.rs` · [48acebeddfff](https://github.com/KapoorMedicos/VIctory-NVIDIA/commit/48acebeddfff02bc4e34a6989a646f5abf50e6e8)
- Reduce redundant shader cache work · `perf/frame-time` · Port nötig · `shader_cache.rs`, `codec.rs` · [e048750b4dae](https://github.com/KapoorMedicos/VIctory-NVIDIA/commit/e048750b4daea23d0446d5dff8c2662d693938ca)
- Merge VIctory-NVIDIA v2026.11.29.05 into perf/frame-time · `perf/frame-time` · Patch-Check offen · `host.rs`, `shadow.rs` · [44a4b38a7125](https://github.com/KapoorMedicos/VIctory-NVIDIA/commit/44a4b38a712505f6c3fb5f248db0e8f7ebfb38cb) · [Fork-PR #1](https://github.com/KapoorMedicos/VIctory-NVIDIA/pull/1)

#### [leo-pansonato/VIctory-NVIDIA](https://github.com/leo-pansonato/VIctory-NVIDIA)

- State prelude: recorded again on a new allocator after E_OUTOFMEMORY · `lowmem` · Port nötig · `host.rs`, `texture.rs` · [8b8bd9441c0b](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/8b8bd9441c0b2f760c0530f29ce277329afd0b96)
- Slot eviction: textures picked by index go by a longer unsampled time · `lowmem` · Port nötig · `resource.rs`, `descriptor.rs` · [9c8b23986735](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/9c8b23986735728286a1de8a7113985afb132e14)
- Renderer port 1: the title memory's side follows the card's default · `lowmem` · Port nötig · `lib.rs`, `xmem.rs` · [8920945bebb4](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/8920945bebb483b01c086eaef297252790753ffd)
- Textures: VICTORY_TEXTURE_SKIP_LEVELS leaves the top levels of large ones out · `lowmem` · Port nötig · `resource.rs`, `membench.rs` · [1a6db88192e4](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/1a6db88192e4a09152a71ee2c74cd00e0a94fcbf)
- Pool: VICTORY_POOL_BLOCK_MB sets the size of the texture and staging blocks · `lowmem` · Port nötig · `pool.rs` · [f8e36a1653ff](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/f8e36a1653ff23d3de0ea4d3ec4a7a7ddce0d485)
- Windows' card line and a heap walk for the memory line · `lowmem` · Port nötig · `procmem.rs`, `shadow.rs` · [282130f28f71](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/282130f28f71f04c844a6a73227fcdc25f34a052)
- Under memory pressure the process heaps give back what they keep free · `lowmem` · Port nötig · `host.rs` · [5a90169d4dbf](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/5a90169d4dbf4c669bbaa2b9bf3c5f13520987dd)
- lowmem: trim host lists' tables on reset, cap pipeline names per list · `lowmem` · Port nötig · `host.rs`, `draw.rs` · [1b62ef99bd2c](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/1b62ef99bd2c1ee4b64f2de078511f179a9554cd)
- lowmem: the pipeline-name cap applies unless pipelines are metered · `lowmem` · Port nötig · `host.rs` · [368f4725b181](https://github.com/leo-pansonato/VIctory-NVIDIA/commit/368f4725b181e68f20e0d0bbf7bc501a3f7f1753)

#### [LeonardWernke/VIctory-NVIDIA](https://github.com/LeonardWernke/VIctory-NVIDIA)

- Bake texture room defaults into direct Victory launches · `combined-split-residency` · Port nötig · `resource.rs`, `main.rs` · [3b13057ea672](https://github.com/LeonardWernke/VIctory-NVIDIA/commit/3b13057ea672c820245bf81525734377cdc69a1b)
- Check pressure mip deferral and regrowth with GPU readback · `combined-split-residency` · Patch passt · `tiles.rs` · [c15cfadf14cf](https://github.com/LeonardWernke/VIctory-NVIDIA/commit/c15cfadf14cfeefe77ab46fcaf65db87b1d8ac18)
- Limit pressure mip reduction to large compressed textures · `combined-split-residency` · Port nötig · `tiles.rs`, `resource.rs` · [919ab6e8164c](https://github.com/LeonardWernke/VIctory-NVIDIA/commit/919ab6e8164cb6047ea257a956e7fb5ab9db250f)

#### [lordra9-svg/VIctory-NVIDIA](https://github.com/lordra9-svg/VIctory-NVIDIA)

- gpu: treat off/false/no as off for VICTORY_* switches · `main` · Patch passt · `switch.rs` · [30fc7caf94a5](https://github.com/lordra9-svg/VIctory-NVIDIA/commit/30fc7caf94a5e59609efa9490ea292fb7ab135c0)

#### [luk3h/VIctory-AMD](https://github.com/luk3h/VIctory-AMD)

- Linux launcher: set winebus DisableHidraw back to 0 so PlayStation pads are seen · `stable-low` · Port nötig · `play-linux.sh` · [9d10ca7fb453](https://github.com/luk3h/VIctory-AMD/commit/9d10ca7fb45352b3b203f133d8cd2dc73db3d353)

#### [Lyrnc/VIctory-NVIDIA](https://github.com/Lyrnc/VIctory-NVIDIA)

- Copies in the card's memory: a census line by size, and a list's passes as one ExecuteIndirect over a table (VICTORY_CARD_ONE_PASS, off by default) · `perf/card-copy-batch` · Port nötig · `host.rs`, `indirect.rs` · [cea7519c0007](https://github.com/Lyrnc/VIctory-NVIDIA/commit/cea7519c0007200649a4afd39a81c639af8bd528)
- Refreshes: requests known to copy nothing are left out where they are queued (VICTORY_QUEUE_SIFT) · `perf/refresh-noops` · Port nötig · `host.rs`, `watch.rs` · [8ca818dedbf5](https://github.com/Lyrnc/VIctory-NVIDIA/commit/8ca818dedbf565c69ec0fda8ad4343d839f13b0e)
- Slot eviction: let go of the copies no slot shows, say why each candidate stays, wait after looks that let nothing go · `perf/slot-evict-frees` · Port nötig · `resource.rs`, `descriptor.rs` · [c2b164e377d9](https://github.com/Lyrnc/VIctory-NVIDIA/commit/c2b164e377d9bfbeae1333db94ff3e85c0b1ffd8)

#### [ma4715/VIctory-NVIDIA](https://github.com/ma4715/VIctory-NVIDIA)

- Added hair physics from another gta 5 mod. This allowed to get hair to render as quick as importing the github source. · `mesh-fallback` · Port nötig · `host.rs`, `rect.rs` · [a33d64c8b4bc](https://github.com/ma4715/VIctory-NVIDIA/commit/a33d64c8b4bc8beec12ecf5e66d2299c6a3a4265)

#### [manga321/VIctory-NVIDIA-Nitrov15](https://github.com/manga321/VIctory-NVIDIA-Nitrov15)

- fix(nitro): distinguish allocator trim and validate assisted WPR · `experiment/upstream-2026.11.29.02` · Port nötig · `nitro-benchmark-wpr.ps1`, `nitro-benchmark-analysis.tests.ps1` · [48a4686234e6](https://github.com/manga321/VIctory-NVIDIA-Nitrov15/commit/48a4686234e6abf48b36808ea9b18a4057f3b629)

#### [Maverick0351a/VIctory-NVIDIA](https://github.com/Maverick0351a/VIctory-NVIDIA)

- perf(gpu): keep readback pool under pressure, offload relay bury, and batch landing notes · `local/rtx5080-all-fixes` · Port nötig · `land.rs`, `inplace.rs` · [15a96d824480](https://github.com/Maverick0351a/VIctory-NVIDIA/commit/15a96d8244801def059ee9c2697acdd94e03e68e)

#### [Melsinus/VIctory-NVIDIA](https://github.com/Melsinus/VIctory-NVIDIA)

- examples/bcpack_bench: times the BCPack decoder on kept streams and tells where they differ · `v7` · Patch passt · `bcpack_bench.rs` · [ebc8a34083ab](https://github.com/Melsinus/VIctory-NVIDIA/commit/ebc8a34083abe7f73c20fcccfc06a13ab9e1f4d3)
- v7: the card's steps keep what holds a fill's bytes past copies elsewhere (fork v6.7) · `v7` · Port nötig · `card_steps.rs` · [eb8d98847946](https://github.com/Melsinus/VIctory-NVIDIA/commit/eb8d98847946a99dce4ed3df08803e059d5b0112)

#### [Nakedmidgetman/VIctory-NVIDIA](https://github.com/Nakedmidgetman/VIctory-NVIDIA)

- Index refresh coverage, group descriptor jobs and default dev card steps off · `rtx5080-rendering` · Port nötig · `watch.rs`, `play.rs` · [b2c5a85ecbc1](https://github.com/Nakedmidgetman/VIctory-NVIDIA/commit/b2c5a85ecbc1572b31d57283547b66a18f7d0a4f)
- Restore constant-buffer GPU acceleration and streamline dependency planning · `rtx5080-rendering` · Port nötig · `host.rs`, `card_steps.rs` · [eb40d46f8e51](https://github.com/Nakedmidgetman/VIctory-NVIDIA/commit/eb40d46f8e51f72f81b7d016a873dd58742ae44f)

#### [nishantnigam-van/Not_Victory](https://github.com/nishantnigam-van/Not_Victory)

- Fix for 8Gb vram a · `main` · Patch passt · `Play-14900HX-8GB.cmd`, `play.rs` · [ed5f8378cb70](https://github.com/nishantnigam-van/Not_Victory/commit/ed5f8378cb70c35cdbf69a4931d7aecaf9a5efec)

#### [nithinkvGitHub/VIctory-NVIDIA](https://github.com/nithinkvGitHub/VIctory-NVIDIA)

- fix(gpu): respect pagefile growth in memguard, cap 32GB compile workers, and add 30s room-line VRAM eviction · `main` · Port nötig · `make.rs`, `resource.rs` · [ebc0b7c4f44d](https://github.com/nithinkvGitHub/VIctory-NVIDIA/commit/ebc0b7c4f44de64e0878895a3c3db03e358ca035)

#### [OGShotz/VIctory-NVIDIA](https://github.com/OGShotz/VIctory-NVIDIA)

- promoted_cbvs in the lds_sub test HostShader (CBV port meets main's new test) · `ogshotz/next-main6` · Port nötig · `lds_sub_tests.rs` · [f0d61d08cc99](https://github.com/OGShotz/VIctory-NVIDIA/commit/f0d61d08cc992bc01b6c37545dfb74e6a2ed32da)
- tiles test: without room the smallest held levels get tiles (#3602) · `ogshotz/next-main7` · Port nötig · `tiles.rs` · [0cb231e6c178](https://github.com/OGShotz/VIctory-NVIDIA/commit/0cb231e6c178326750ab3cf72c3d065728fc5fce)
- card_steps test: forget() reads STATE, as #3524 left it (#3668 was written against PAGES) · `ogshotz/next-main8` · Patch passt · `card_steps.rs` · [11596001bddd](https://github.com/OGShotz/VIctory-NVIDIA/commit/11596001bddd0d663e2dedc9c13a0b7825bee097)

#### [omeyasawant/RbitPort](https://github.com/omeyasawant/RbitPort)

- fix: scope pipeline timeouts to cache fingerprint · `codex/nvidia-wave32-optimization` · Port nötig · `warm.rs`, `known.rs` · [8acb144436b0](https://github.com/omeyasawant/RbitPort/commit/8acb144436b050fe0d343d68c441d92903f49f9c)
- fix: retry pipelines after timeout limit increases · `codex/nvidia-wave32-optimization` · Port nötig · `REGRESSION_RESULTS.json`, `COVERAGE_MATRIX.json` · [4349bc58ef2c](https://github.com/omeyasawant/RbitPort/commit/4349bc58ef2ce3a54687b985260b393c2760773e)
- fix(gpu): check serialized compute container sizes · `codex/nvidia-wave32-optimization` · Port nötig · `pipeline.rs`, `device.rs` · [b1a752384b83](https://github.com/omeyasawant/RbitPort/commit/b1a752384b83d7c3cb73396ce5121962a6ff2848)
- fix: widen audited Wave64 reduction shaders · `codex/nvidia-wave32-optimization` · Port nötig · `mod.rs` · [61d870cbfd92](https://github.com/omeyasawant/RbitPort/commit/61d870cbfd92d3d49825229543bbd834280e9d0f)
- fix: narrow Wave64 allowlist commit to audited shaders · `codex/nvidia-wave32-optimization` · Port nötig · `mod.rs` · [8bac43cd4321](https://github.com/omeyasawant/RbitPort/commit/8bac43cd43215c6a5a58d41e0af908859a56d6d7)

#### [oreo1298/VIctory-NVIDIA-Proton](https://github.com/oreo1298/VIctory-NVIDIA-Proton)

- Proton: only the first process takes VICTORY_OUTPUT_FILE; no colour codes in it · `main` · Port nötig · `main.rs`, `logging.rs` · [74caed7a4dea](https://github.com/oreo1298/VIctory-NVIDIA-Proton/commit/74caed7a4dea4a528ec64842189a7b43eab6ca66)
- Proton: Microsoft's DXC for the helper shaders (scripts/get-dxc.sh, play-nvidia.sh get-dxc) · `main` · Port nötig · `get-dxc.sh`, `play-nvidia.sh` · [81cb113ea832](https://github.com/oreo1298/VIctory-NVIDIA-Proton/commit/81cb113ea832a076f3f896b4aadb2911a139af0b)
- DXC fallback: compile as HLSL 2018, the language the system's compiler takes · `main` · Port nötig · `hlsl.rs` · [594499eed275](https://github.com/oreo1298/VIctory-NVIDIA-Proton/commit/594499eed275ead7e7aba36cc4e3294160a37e81) · [Fork-PR #5](https://github.com/oreo1298/VIctory-NVIDIA-Proton/pull/5)
- hlsl-check: a shader with no root signature of its own shows its pair's · `main` · Port nötig · `rootsig.rs` · [0bdef4e11930](https://github.com/oreo1298/VIctory-NVIDIA-Proton/commit/0bdef4e119307a135fd8ee38338b104dec23adf2) · [Fork-PR #6](https://github.com/oreo1298/VIctory-NVIDIA-Proton/pull/6)
- play-nvidia.sh: the window shows progress, not every shader and pipeline · `main` · Port nötig · `play-nvidia.sh`, `README.md` · [36e069a0c655](https://github.com/oreo1298/VIctory-NVIDIA-Proton/commit/36e069a0c655459fa5900daffa07bce504188276) · [Fork-PR #7](https://github.com/oreo1298/VIctory-NVIDIA-Proton/pull/7)
- play-nvidia.sh: make the shader caches' folders before the start · `main` · Port nötig · `play-nvidia.sh` · [44f2cadda498](https://github.com/oreo1298/VIctory-NVIDIA-Proton/commit/44f2cadda498c8d7b8f1ab0529bcb9868706cf61) · [Fork-PR #8](https://github.com/oreo1298/VIctory-NVIDIA-Proton/pull/8)

#### [Rafa23xz/AconteseNvidia](https://github.com/Rafa23xz/AconteseNvidia)

- MFG Unlocker liberado no F1 e no launcher (opcional, desligado por padrão) · `acontese-nvidia` · Port nötig · `get-mfg-unlocker.ps1`, `launch.rs` · [3c7dcdbec914](https://github.com/Rafa23xz/AconteseNvidia/commit/3c7dcdbec91411aa11eca1a8d513b09a1b3b5372)
- Launcher: atualizar de um arquivo .zip baixado à mão · `acontese-nvidia` · Port nötig · `atualizar.rs`, `mod.rs` · [5f7f72a9619b](https://github.com/Rafa23xz/AconteseNvidia/commit/5f7f72a9619b06d81602f02c7c46bf0af1596a31)

#### [Ran-Mewo/VictoryCatgirlsEdition-NVIDIA](https://github.com/Ran-Mewo/VictoryCatgirlsEdition-NVIDIA)

- The store keeps per physical page what may not be on the card yet; by-address reads find stored copies; what the title touches of held memory is named · `wip` · Port nötig · `store.rs`, `shadow.rs` · [5c189e8aca5e](https://github.com/Ran-Mewo/VictoryCatgirlsEdition-NVIDIA/commit/5c189e8aca5e34b2cfacd47d47295e6f908b076b)
- The title's watchdog is told to quit (upstream aee4c45a, on the owner's word) · `wip` · Port nötig · `run.rs`, `MERGING_FROM_UPSTREAM.md` · [a4b1a659c04b](https://github.com/Ran-Mewo/VictoryCatgirlsEdition-NVIDIA/commit/a4b1a659c04b8f90d4fdf505b3f6fe838d5a7b72)

#### [remijn/VIctory-NVIDIA](https://github.com/remijn/VIctory-NVIDIA)

- copystat.rs as the merge of main should have left it: no reformatting · `belobug-3080` · Port nötig · `copystat.rs` · [c1b42de51651](https://github.com/remijn/VIctory-NVIDIA/commit/c1b42de516517833243a6d5f0049110b3c47c888)

#### [rubenalkapov/VIctory-NVIDIA](https://github.com/rubenalkapov/VIctory-NVIDIA)

- shadow : word_runs_and_update_vec pour la fusion en une passe de #3582 (nom de main de trustno1) · `main` · Port nötig · `shadow.rs` · [71d12f3fbb7a](https://github.com/rubenalkapov/VIctory-NVIDIA/commit/71d12f3fbb7a0158f3483206ea6ad5e35c6e8eb8)

#### [Skillter/VIctory-NVIDIA](https://github.com/Skillter/VIctory-NVIDIA)

- Launcher: cap pipeline workers at 8, trim quotes from SDK paths · `main` · Port nötig · `play-foxhound.ps1` · [8e4ce158c770](https://github.com/Skillter/VIctory-NVIDIA/commit/8e4ce158c770e5d67c42f42d1ad4ce32b5c488f8)

#### [SkyLord089/Victory-580](https://github.com/SkyLord089/Victory-580)

- Fix synthetic mesh descriptor table address · `arena/52f4845a-victory-580` · Port nötig · `translated_mesh_buffer.rs`, `Roadmap.md` · [4585643551ba](https://github.com/SkyLord089/Victory-580/commit/4585643551bac14976b42c411ef96701fbc103ba)
- Add opt-in CPU mesh translation census · `arena/52f4845a-victory-580` · Port nötig · `mesh_translate_census.rs`, `pipeline.rs` · [ef51f768da38](https://github.com/SkyLord089/Victory-580/commit/ef51f768da38726d9ac00a7cf8927710578e5256)
- Batch bounded mesh checks and CPU DXIL diagnostics · `arena/52f4845a-victory-580` · Port nötig · `validation_census.rs`, `mesh_compute_probe.rs` · [9e44418cec0d](https://github.com/SkyLord089/Victory-580/commit/9e44418cec0de2d4644e62b069ee4d18485dd43c)
- Preserve textures during busy slot eviction · `arena/52f4845a-victory-580` · Port nötig · `resource.rs`, `validation_census.rs` · [de2bed562cf3](https://github.com/SkyLord089/Victory-580/commit/de2bed562cf3698d495bc81f5a4baf68bfdd89c2)

#### [sRt0rt1t42/FloridaVI](https://github.com/sRt0rt1t42/FloridaVI)

- Build for this PC: fat LTO, one codegen unit, target-cpu=native · `main` · Patch passt · `config.toml`, `Cargo.toml` · [f324d8054a6b](https://github.com/sRt0rt1t42/FloridaVI/commit/f324d8054a6b5aa0f98c7839343ff1eba2a47375)
- Declare the GPU's writes to in-place title memory (VICTORY_PORT_DECLARE) · `main` · Port nötig · `shadow.rs`, `FORK.md` · [4302258fff87](https://github.com/sRt0rt1t42/FloridaVI/commit/4302258fff87b2cc6022778f30b49875af723c7f)
- Renderer port 1 on by default, Ampere cards too (VICTORY_PORT_CONSTANTS) · `main` · Port nötig · `port.rs`, `xmem.rs` · [eb1e27e3dfa6](https://github.com/sRt0rt1t42/FloridaVI/commit/eb1e27e3dfa622a5564b0c48fec3b62274d047ed)
- A core of its own for the submitting thread (VICTORY_SUBMIT_CORE_ALONE on) · `main` · Port nötig · `cores.rs`, `FORK.md` · [29cfc582997a](https://github.com/sRt0rt1t42/FloridaVI/commit/29cfc582997a1e85f9922741dbb0e8f1d977898d)
- The submitting thread's core shared again (VICTORY_SUBMIT_CORE_ALONE off) · `main` · Port nötig · `cores.rs`, `FORK.md` · [aa414b7b5abb](https://github.com/sRt0rt1t42/FloridaVI/commit/aa414b7b5abb53b4701bc892a2fab4b2e670f9dc)

#### [stasadance/VIctory-NVIDIA](https://github.com/stasadance/VIctory-NVIDIA)

- Linux/Wine: VICTORY_STREAMLINE_FAKE_HWS reports GPU hardware scheduling on to Streamline (Wine's D3DKMT does not), for DLSS Frame Generation · `perf/v10k` · Port nötig · `hws.rs`, `streamline.rs` · [b5b1b7401aee](https://github.com/stasadance/VIctory-NVIDIA/commit/b5b1b7401aee2573dd097bd89f3e937c075c2bb9)
- Static samplers: each sampler of the list also gets a kept compute pipeline that reads through it, so vkd3d-proton's embedded samplers (descriptor heaps) take the list's places in every run (VICTORY_SAMPLER_PIPELINES=0: root signatures alone) · `perf/v10k` · Patch passt · `samplers.rs` · [b4947bcb96f9](https://github.com/stasadance/VIctory-NVIDIA/commit/b4947bcb96f9fd8561d1211222c22ad6c5091ea6)
- Textures: mapped_bytes asks Wine about a texture's 64 KiB blocks together · `perf/v10k` · Port nötig · `texture.rs` · [1005c1056938](https://github.com/stasadance/VIctory-NVIDIA/commit/1005c1056938da42c2e55cbbcc4445044a01d03d)
- Ambient: the raise scales the title's own light up to the estimate instead of replacing it · `perf/v10k` · Port nötig · `ambient.rs` · [7747ca6e059c](https://github.com/stasadance/VIctory-NVIDIA/commit/7747ca6e059c62d76c3ca2415bb1e40973ec5fa9)
- F1 menu restarts under Wine: start victory.exe directly, without PowerShell (#2768) · `perf/v10r` · Patch passt · `menu.rs`, `main.rs` · [f81ba4c40dd8](https://github.com/stasadance/VIctory-NVIDIA/commit/f81ba4c40dd8a00d49bc64245b89a94183240c49)
- Pipeline library: new pipelines go in a side library saved alone on the clock; the library is written whole once, at the end of the run · `perf/v10r` · Port nötig · `library.rs` · [21f7196ca0d1](https://github.com/stasadance/VIctory-NVIDIA/commit/21f7196ca0d196dfd212533c73c78a3dd5ca1b08)
- Window: the proportions are kept for the window manager's resizes too (move-and-size, and after a size that came without one); the library is written whole at the end only once its fresh pipelines take 256 MB · `perf/v10r` · Port nötig · `lifecycle.rs`, `library.rs` · [49bfafbe20e0](https://github.com/stasadance/VIctory-NVIDIA/commit/49bfafbe20e099eba9ad03d834c85026d681cc9b)

#### [stitchisme/VIctory-NVIDIA](https://github.com/stitchisme/VIctory-NVIDIA)

- Custom build: fat LTO, one codegen unit, target-cpu=native · `custom` · Patch passt · `config.toml`, `Cargo.toml` · [ba768c1d075a](https://github.com/stitchisme/VIctory-NVIDIA/commit/ba768c1d075aff7fbb90646e6fe22a73b25b5670)
- Custom build: start, preload and setup scripts in custom/ · `custom` · Patch passt · `README.md`, `preload-D.cmd` · [d5c61fcf2985](https://github.com/stitchisme/VIctory-NVIDIA/commit/d5c61fcf2985d6a7668b2fc1b895a154c5c5318a)
- custom: update also builds and preloads · `custom` · Port nötig · `update.cmd` · [02e38a926293](https://github.com/stitchisme/VIctory-NVIDIA/commit/02e38a926293c23bfc0f10c1d8a5bd377d030d95)

#### [victorportelada/VIctory-NVIDIA](https://github.com/victorportelada/VIctory-NVIDIA)

- perf(gpu): reuse current clean flight dependency checks · `local-optimized-main` · Port nötig · `host.rs`, `card_steps.rs` · [fbc515162969](https://github.com/victorportelada/VIctory-NVIDIA/commit/fbc515162969e8139a00a022b0bc1e87a5403a4c)
- perf(gpu): cache the oldest unchecked write for queue census · `local-optimized-main` · Port nötig · `host.rs` · [85bb922cc372](https://github.com/victorportelada/VIctory-NVIDIA/commit/85bb922cc372be5ed4e3396a124f5fc3c37f387d)

#### [viktorsparda/VIctory-NVIDIA](https://github.com/viktorsparda/VIctory-NVIDIA)

- GPU: VICTORY_ARGS_WATCH=1 logs what last wrote each indirect execution's records · `amd/diag-latest` · Port nötig · `argswatch.rs`, `draw.rs` · [bc7d849b1485](https://github.com/viktorsparda/VIctory-NVIDIA/commit/bc7d849b1485f52e50cf9c8b25c973e683dd9383)

#### [XANDERSGONE/VIctory-NVIDIA](https://github.com/XANDERSGONE/VIctory-NVIDIA)

- Merge upstream main (41adb551) into the fork · `chore/sync-upstream-41adb55` · Patch-Check offen · `host.rs`, `opt.rs` · [c3e20728d950](https://github.com/XANDERSGONE/VIctory-NVIDIA/commit/c3e20728d950ab513f826fedf0798cfa2b1c40d8) · [Fork-PR #31](https://github.com/XANDERSGONE/VIctory-NVIDIA/pull/31)

#### [yuesldkm/VIctory-NVIDIA-ModMenu](https://github.com/yuesldkm/VIctory-NVIDIA-ModMenu)

- Restrict launcher system DLL loads to System32 · `trainer-launch-validation` · Port nötig · `launcher_policy.rs`, `play.rs` · [9276e37977b4](https://github.com/yuesldkm/VIctory-NVIDIA-ModMenu/commit/9276e37977b4e24e3dfa8ab7bc7579956fe19781)
- Keep the Watch Your Death camera responsive to host input · `trainer-windows-test` · Port nötig · `watch_camera.rs`, `watch_death.rs` · [0d9933034f3b](https://github.com/yuesldkm/VIctory-NVIDIA-ModMenu/commit/0d9933034f3bd036b950394f0e2feb99d12f35a4)

#### [Zirex-alt/VIctory-LockInZRX](https://github.com/Zirex-alt/VIctory-LockInZRX)

- Wave v2-B (v1.1.0): GPU RT BVH L1 SRV acceleration, align-16/low-VGPR traversal & single 1920 MiB RT arena · `main` · Port nötig · `intersect.rs`, `intersect_tests.rs` · [d526cd14e58e](https://github.com/Zirex-alt/VIctory-LockInZRX/commit/d526cd14e58e656d240b73fc3f6920c2b07c82a0)

#### [ZRen277353/VIctory-NVIDIA-CN](https://github.com/ZRen277353/VIctory-NVIDIA-CN)

- Publish pure builds with default token and bundle exact localized source · `main` · Port nötig · `test_publish.py`, `pure_publish.py` · [2f35c09f3833](https://github.com/ZRen277353/VIctory-NVIDIA-CN/commit/2f35c09f38331a989969e748c66c69da26b1b2fa)

### Bereits separat betreute Forks

#### [Leslie-d-a/VIctory-NVIDIA-HWRT](https://github.com/Leslie-d-a/VIctory-NVIDIA-HWRT)

- Descriptors: keep_ref answers lock-free when the slot already holds it · `hwrt` · Port nötig · `host.rs` · [810679f6dca9](https://github.com/Leslie-d-a/VIctory-NVIDIA-HWRT/commit/810679f6dca9a892de05fa02d74c815893304c3e)
- Launcher: frames capped at 30; notes for commits 18-21 · `hwrt` · Port nötig · `PROVENANCE.md`, `README.md` · [aa41c03ac3b5](https://github.com/Leslie-d-a/VIctory-NVIDIA-HWRT/commit/aa41c03ac3b5534db2fd0b80adc0a1f1a6ccdbda)

#### [Marker689/VIctory-NVIDIA](https://github.com/Marker689/VIctory-NVIDIA)

- xmem: every title allocation says its size and the title's own return address, when VICTORY_XMEM_LOG is on · `main` · Patch passt · `xmem.rs` · [0e01a796c691](https://github.com/Marker689/VIctory-NVIDIA/commit/0e01a796c691ff099ca39e61a0976ea5476ca7f8)
- xmem: the slice is cloned for the ahead mapping (it is not Copy) · `main` · Port nötig · `xmem.rs` · [0b4dcafaedb6](https://github.com/Marker689/VIctory-NVIDIA/commit/0b4dcafaedb66e0699370e03e4e204e224009395)
- D3D12: a frame's dirty ranges are joined into fewer card copies · `main` · Port nötig · `host.rs` · [d7e68561961f](https://github.com/Marker689/VIctory-NVIDIA/commit/d7e68561961f7fe1252797eec77aa371baf88120)
- D3D12: probe whether a section's file mapping can be opened as a heap the card reads · `main` · Port nötig · `inplace.rs` · [c8b3e5e3518c](https://github.com/Marker689/VIctory-NVIDIA/commit/c8b3e5e3518cbed0988c6e823969f9ca8a536664)
- D3D12: the shader that lets the card gather the title's pages, and its self-test · `main` · Port nötig · `gather.rs`, `inplace.rs` · [aca8a364125b](https://github.com/Marker689/VIctory-NVIDIA/commit/aca8a364125b1b118e12cf64772793fcdfb7b7c8)
- D3D12: the benchmark times the copy engine's DMA of the same bytes next to the shader's gather · `main` · Port nötig · `gather.rs` · [dc9eef165d3a](https://github.com/Marker689/VIctory-NVIDIA/commit/dc9eef165d3a89c35d022b26c97dbf7c362b9bf4)
- D3D12: the shader must not gather from the PC's memory — it reads it at 100 MB/s and takes the device down · `main` · Port nötig · `gather.rs` · [9eed78449c04](https://github.com/Marker689/VIctory-NVIDIA/commit/9eed78449c047e6ad89c620fdcc3f750f66a898c)
- D3D12: the copy engine takes a dirty range from the section's heap into the buffer's card side · `main` · Port nötig · `host.rs`, `gather.rs` · [2266274d3006](https://github.com/Marker689/VIctory-NVIDIA/commit/2266274d3006294586d1431cad7cd0bf84e322fd)
- D3D12: the DMA path says which section has no whole heap · `main` · Port nötig · `gather.rs`, `inplace.rs` · [37488a50acd9](https://github.com/Marker689/VIctory-NVIDIA/commit/37488a50acd9c827ea4fb9d87ae121154c50e54d)
- descriptor: the mirroring says where its time goes — bookkeeping, making the view, writing the descriptor · `main` · Port nötig · `host.rs`, `descriptor.rs` · [374eccb1a74e](https://github.com/Marker689/VIctory-NVIDIA/commit/374eccb1a74e80f803eef1e73930f825394923bd)
- descriptor: the mirroring's time split five ways — lock, lookup, bookkeeping, the rest, the put · `main` · Port nötig · `host.rs`, `descriptor.rs` · [bb69bed32996](https://github.com/Marker689/VIctory-NVIDIA/commit/bb69bed32996b1f38cf01275085943a61bf4e893)
- descriptor: the view lookup leaves the slot's lock · `main` · Port nötig · `host.rs` · [7a4d8446ba11](https://github.com/Marker689/VIctory-NVIDIA/commit/7a4d8446ba11d16cb25fc85101df7fc0fc3c110d)
- descriptor: a slot already showing the record is served without its lock · `main` · Port nötig · `host.rs` · [ed5374aa4827](https://github.com/Marker689/VIctory-NVIDIA/commit/ed5374aa4827488e81414a6806f50f5240b0dd20)
- the heap sync's in-place read: a note on what it is and what it measured (2,22 ms of a frame reading and comparing 21,5 MB) · `main` · Patch passt · `play.rs` · [7a3d211b989d](https://github.com/Marker689/VIctory-NVIDIA/commit/7a3d211b989d054b52438251e1c917a82d27ec93)

#### [pilotpandagaming/Vinny](https://github.com/pilotpandagaming/Vinny)

- Preload: estimate time left by build cost, not by count · `main` · Port nötig · `warm.rs`, `progress.rs` · [3510d91759a7](https://github.com/pilotpandagaming/Vinny/commit/3510d91759a7c43f6ae7f50fa8b500c607a5d3cf)

#### [QuasiForEver/VIctory-NVIDIA-OptimizedFor5080](https://github.com/QuasiForEver/VIctory-NVIDIA-OptimizedFor5080)

- Frame generation with movies in the world (VICTORY_MOVIE_GATE_DRAWS, on in the launcher) · `main` · Port nötig · `bink.rs`, `streamline.rs` · [f46d42cd811e](https://github.com/QuasiForEver/VIctory-NVIDIA-OptimizedFor5080/commit/f46d42cd811e0a9a6da84afe4148e43242a0650a)

#### [seninhas/VIctory-NVIDIA](https://github.com/seninhas/VIctory-NVIDIA)

- Sizing tests for the memory redesign options (allocators, tiled image, pipelines) · `claude/project-thread-po68pw` · Port nötig · `sizing.rs`, `CHANGELOG.md` · [4835bd847421](https://github.com/seninhas/VIctory-NVIDIA/commit/4835bd847421f6cea8f43594e5977451b3e42e27)
- Sizing tests: fix the aliasing copy's state, say where allocators run out, compare scattered with contiguous tiles · `claude/project-thread-po68pw` · Port nötig · `sizing.rs` · [cb3cfa3378e2](https://github.com/seninhas/VIctory-NVIDIA/commit/cb3cfa3378e2725900aa1d72d48dad5c03a761a8)
- Diagnostics: split host-address file mappings by what they map · `claude/mapped-files-88xwlx` · Port nötig · `copystat.rs`, `CHANGELOG.md` · [67b8a7a5a8b7](https://github.com/seninhas/VIctory-NVIDIA/commit/67b8a7a5a8b7e372af51507d643cd2f7b7cc2001) · [Fork-PR #32](https://github.com/seninhas/VIctory-NVIDIA/pull/32)
- DirectStorage reads into soft views put their bytes in through the section's view · `claude/dstorage-soft-views-88xwlx` · Port nötig · `xmem.rs`, `dstorage.rs` · [f595406a7346](https://github.com/seninhas/VIctory-NVIDIA/commit/f595406a7346c0abfa0a9567aa9c0ce700b188df) · [Fork-PR #31](https://github.com/seninhas/VIctory-NVIDIA/pull/31)
- Merge main into claude/alive-bytes-88xwlx (alive and backwatch modules side by side, all CHANGELOG entries kept) · `claude/alive-bytes-88xwlx` · Port nötig · `watch.rs`, `backwatch.rs` · [3de53524a588](https://github.com/seninhas/VIctory-NVIDIA/commit/3de53524a5880b8a0c429d1a97fa63330045cd99) · [Fork-PR #30](https://github.com/seninhas/VIctory-NVIDIA/pull/30)

#### [ThibaultAmbert/VIctory-NVIDIA3070](https://github.com/ThibaultAmbert/VIctory-NVIDIA3070)

- opt: Lot A+B — RTX 3070 Ampere DXIL, 8 GB VRAM/R10 swap, lock-free CPU & 10900K P-core tuning · `main` · Port nötig · `host.rs`, `lower.rs` · [56387121e93e](https://github.com/ThibaultAmbert/VIctory-NVIDIA3070/commit/56387121e93e0a0cf8ae11760d2fef27a25076c2)
- opt: Lot C — AVX2 safecopy/merge/scatter, lock-free watch epochs, Comet Lake clzero/rdpid, Reflex+FSR async & DXIL LICM · `main` · Port nötig · `safecopy.rs`, `console_insn.rs` · [258d028aebb7](https://github.com/ThibaultAmbert/VIctory-NVIDIA3070/commit/258d028aebb77fdafda5aff9b3f3a0c78d241ee8)

## Abdeckung

GitHub lieferte bei 14 Forks keine PR-Liste und bei 0 kürzlich gepushten Forks keine Branchliste. 6 der neu angefragten Branch-Vergleiche waren nicht abrufbar. Die Auswahl umfasst die direkt gelisteten und abrufbaren Forks, keine privaten oder nicht aufgelisteten Forks. Bei 41 längeren Branch-Vergleichen wurden Folgeseiten abgefragt, bei 0 davon meldete GitHub einen Fehler.
