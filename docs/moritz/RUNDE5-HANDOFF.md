# Runde 5: Handoff (Stand 2026-11-30)

Runde 5 ist **nicht gebaut, nicht gespielt, nicht gepusht**. Es geht erst weiter, wenn Moritz Bescheid sagt.

## Wo was liegt

- Gepushter Stand ist 4.1, Commit `9a221cb0`, auf Fork `main` und `moritz-low-vram`.
  - Upstream main ist `41adb551`, der Fork ist 0 Commits dahinter.
- Runde 5 liegt nur im Worktree `E:\gta6\try-wt` (detached HEAD), aufgebaut auf `54d3f957` (4.1 vor dem Handoff-Commit).
  - Zum Übernehmen in `moritz-low-vram` den Worktree-HEAD mergen (`git merge <try-wt HEAD>`). Fast-forward geht nicht, weil 4.1 noch einen Docs-Commit hat.
- Checks laufen mit `CARGO_TARGET_DIR=E:\gta6\moritz-local\target`, damit der Hauptbuild in Ruhe bleibt.
- Alle Commits sind mit der noreply-Identität gemacht, die Autoren bleiben erhalten (`-x` bei Cherry-Picks).

## Drin: Teil 1, Forks und Upstream bis `0b027239`

### Fork-Cherry-Picks
- **JustOptimize 07ff09fb**: Textur-Slots, die nie hochgeladen wurden, kommen vor den Routine-Rechecks dran (Pop-in, weiße Bäume).
  - Dabei teilt sich `Due` in `again` und `recheck`.
  - Der Loader-Hook bfedb540 (NO_WATCHDOG) wurde nicht übernommen, wegen Regel-1-Risiko.
- **KingDariusStim 659cb2f6**: `VICTORY_RECHECK_ALIASED` (schwarze Gesichter).
- **edge2labs 71bfdec5**: Die Auswahl im Ripe-Pool kommt ohne Allokation und ohne Sortieren aus.
- **gabrielsouza250g ee39faf6**: Gemappte Fenster bekommen höchstens ¼ des Kartenbudgets.
- **gabrielsouza250g dd91ffef**: 8-GB-Aufteilung für große write-combined Buffer.
- **gabrielsouza250g a7112dce**: Textur-Sweep mit Backoff 2/4/8 s.
- **yassirboudir 658c88fd**: Preload übersetzt mit den Switches des Starts (nötig für das r5-Profil).
- **Eigene Defaults in play.rs**: `VICTORY_RECHECK_ALIASED=1` und `VICTORY_PROCESS_MEMORY=0` (letzteres ist redundant).

### Upstream-Merges
- **#3487**: State-Sanitizer (gegen den 0x80070057-Crash).
- **#3480**: gebündelte Landing-Notes, lock-freie View-Bounds.
- **#3486**: Bindless-Buffer-Kopien werden schon beim Laden vorbereitet.
- **#3478**: Der Textur-Backlog bekommt bei voller Karte die 3-fache Pass-Zeit.
- **#2605**: Recheck-Claims gebündelt.
- **#2764**: Reflexionen finden das Ray-Image.

## Drin: Teil 2, neu am 2026-11-30 (auf Moritz' Wunsch)

### #3514: Queue-Min-Heap (opt-in) und Batch-Max 256
- Ist als Merge `b27eca4b` drin.
- **Konflikt:** Unser `QueueBatch` ist ein festes Array, im PR ist es ein `Vec`.
  - `LIMIT` ist jetzt 256, der Flush kommt bei `queue_batch_max().min(LIMIT)`.
- Der Heap-Pfad (`VICTORY_QUEUE_HEAP=1`) füllt jetzt `recheck` so wie unser flacher Pfad.
- Die descriptor::host-Tests sind grün, mit und ohne Heap.

### #3501: Shader-Codegen, 6 von 7 Commits
Übernommen:
- **04d91440**: Wave32-Codegen.
- **010c12dc**: FxHash und Module-Caches.
  - Bei `&Op::VolatileLoad` haben wir angepasst.
- **7b2ee617**: bfe-Intrinsics.
- **d1c205c0**: rcp mit arcp.
  - Der Test ist mit unserem modifiers-Test vereint.
- **9830be7c**: GVN, LICM und PORT_CBV.
  - Unser `picked_load` ist geblieben. Der Diamant aus dem PR würde Stride 0 als CBV lesen, und genau das ist der GPU-Fehler 939, den unser Stand behoben hat.
  - Der PORT_CBV-Zweig (opt-in) ist übernommen.
- **c2ab0192**: Telemetrie-UAVs zählen nicht als Writes.

Nicht übernommen:
- **2d113517** (Dedup der SLOT_SAMPLED-Marks): Unser Stand hat schon eine eigene Dedup (`MarkKey`, `marked_slots`).

Achtung: Dieser PR ändert den Übersetzer. Beim ersten Start wird alles neu übersetzt, ein Pipeline-Recompile wie in Runde 4. Visuell besonders auf Shader-Fehler achten (rcp mit arcp: 1 ulp).

### #3500: 8-GB-Karten und 6-Kern-CPUs, alle 3 Commits
- **bb87b6f4**: First Uploads bleiben unter 92 % des Budgets.
  - `VICTORY_FIRST_UPLOAD_CARD_PERCENT`, schmalere Fence-Waits.
  - Unser `asked_for!` bei `VICTORY_FRAMEGEN_ROOM_RESERVE` ist geblieben.
- **8ccb86d2**:
  - `VICTORY_REFRESH_INLINE` (opt-in).
  - Der Sweep läuft aside.
  - Die Planungszeiten von card_steps stehen im Log; den REFUSALS-Teil gibt es bei uns nicht, er ist weggelassen.
  - Die 8-Thread-Slot-Aufteilung ist nicht übernommen, weil unser Slot-Code anders ist.
- **04dd7bc4**:
  - Untätige Host-Kopien von Title-Buffern werden freigegeben.
  - Pools richten sich nach den physischen Kernen.
  - Angepasst an unsere APIs (`Buffers.map`, `SparePool.bytes`).
- Das ist der Port, der am 2026-11-29 abgebrochen war. Commit für Commit ging er jetzt durch.

### #3502: 8 von 11 Commits
Übernommen:
- **aba8a6e1**: nur Read-Locks und der Shortcut `held.is_empty()`. Der Rest ist über cdfd133e schon da.
- **8fc5013f**, **59298702**, **78917dee**, **e070503f**.
- **16c73884**: `prepare` gibt jetzt `HostPipeline` zurück.
  - Unser Reset bei neuer Liste bzw. neuer Epoche (der Fix für 0x80070057) ist geblieben.
- **0c89b3da**: Dort hat unser Stand eigene Versionen von sift_in_place und card_steps, die sind geblieben.
- **018ec9ba**: TransitionBatch pro Dispatch.
- **78f0a33e**: Relay-`land()` läuft auf late_helper.

Weggelassen:
- **6ec7160e** (lock-freie Watch-Fast-Paths): Der Commit baut den Refresh-/Watch-Pfad um, unser Stand hat dort eine eigene Version. Ein falscher Merge würde veraltete GPU-Daten liefern.
- **92a46db2** (let_go_idle-Stutter): Unser Stand hat schon eine eigene zeitbegrenzte Version (`MAX_SWEEP_US` 4 ms, `PART` 8192). Später vergleichen, ob die PR-Version (by-age, 2 ms) besser ist.

### #3503: 1 von 10 Commits
- Übernommen: **0feb746c**, `VICTORY_RT_SKIP_DEAD=no_vbuffer` (opt-in).
- Der Rest ist eine ReBAR- und VRAM-LRU-Kette (CARD_BAR, RO_BAR, promote/demote).
  - Turing (2080 SUPER) bekommt offiziell kein Resizable BAR, also kaum Nutzen für uns.
  - Die Kette hat einen schweren Konflikt in shadow.rs.
- **Später einzeln portieren:** **62636b8d**, VRAM-, L0- und RAM-Leaks (descriptor, sampled, texture, pool). Das ist wertvoll für 8 GB.

## Noch zu portieren (priorisiert)

### Upstream mit Konflikten
- **#3474**: memguard auf 32-GB-PCs.
- **#3476**: Textur-Queue mit 95 % weniger Lock-Waits. Gegen #3514 prüfen.
- **#3475**.
- **#3488**: fehlgeschlagenes Close mit 0x80070057.
- **#3499**: Page-Marks, opt-in.
- **#3426**.
- **#3503 62636b8d**: Leaks.
- **#3502 92a46db2 und 6ec7160e**: siehe oben.

### Forks
- Kam471 8745ede3: wave64 falten.
- SplenectomY fe2078aa: Pool-Gate.
- Broodguy perf-logs: sampled eviction.
- eleboucher ff74e1c0.
- atk3001 74daaa0d: Sample-Mask.
- CuteBooty 6665ad8b: Alias-Pin.
- Slyro 7c402ebe.
- gabriel 86945a3a und c09717d3.
- KingDariusStim 367399d7.
- superboynick 9ce55c01.

### Aus dem DeepSeek-Bericht
- **seninhas 87e79f16** (`STAND_IN_ALPHA=0`: gegen weiße Blatt-Karten und weiße Palmen) hat für die Optik die höchste Priorität.
- seninhas 3226c0b7 und e41b6b1e: sauber.
- AndyZhang 6c5bd7ce: sauber.
- Wenrou 628c8c66 und baca464d.
- Marker689 624ee854 und f8e029a7 (groß).
- LegitCamper: Refresh-Prefilter.
- T1bolus: Recheck-Leiter.
- Lasagna 9f4437af.
- Quasi VIEW_BOOKS (groß).

### Aus zurueck.md
- Hellwire e6b94de2, Castyan 26ccbd44, Proudnoob4 06b47851.

## Nicht nehmen
- hyoinkyouma 5da23d22.
- heska: mehr Threads, schlecht auf 6 Kernen.
- HotWinterDays: mimalloc. Der Cargo.lock-Wechsel invalidiert den Shader-Cache.
- 101Leafy: GUARD_PARTS.
- #3508: Watchdog. Regel-1-Risiko.
- #2623: bleibt revertiert (Barrier-Bug).

## Tests und Pipeline
1. `cargo check --workspace --all-targets --locked`
2. `cargo test -p victory-gpu --lib -- --test-threads=4`
   - Bekannt rot: `shader_cache::tests::every_switch_of_the_translator_is_in_the_key`.
   - Flakes, die einzeln grün sind: `cardmem`, `card_steps::places_written_after_sending_are_learned`, `menu::a_change_is_saved…`.
3. `cargo test -p victory-shader --lib` (etwa 25 min).
4. Release-Build. Nur kopieren, wenn das Spiel zu ist.
5. Docs: einen Abschnitt in `docs/moritz-low-vram-handoff.md` und in MERGED-PRS.md.
6. Push zum Fork erst, wenn Moritz zustimmt.

- Policy: Bekannt ist nur `frame_users.rs`, und das kommt von upstream.
- Testprofil von Moritz: `moritz-start-r5.cmd` (DUE_INDEX, ROOT_SAME, ROOT_TAILS, COMING_AT_SUBMIT, JOIN_LISTS=4096, LDS_WRITE_ONLY_OK, KEEP_SHOWN=checked, AMBIENT_CHROMA_SCRUB).
  - Neue opt-ins zum Ausprobieren: `VICTORY_QUEUE_HEAP=1` und `VICTORY_REFRESH_INLINE=32`.
