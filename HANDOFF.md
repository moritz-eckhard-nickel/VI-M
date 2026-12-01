# HANDOFF: VIctory-NVIDIA auf 8 GB (Moritz), Stand R24b, 2026-12-01

> **WICHTIG (2026-12-01 20:06):** GitHub hat am 2026-12-01 sowohl den Fork
> `moritz-eckhard-nickel/VIctory-NVIDIA` als auch Upstream `trustno1-coder/VIctory-NVIDIA` gesperrt
> („Repository unavailable due to DMCA takedown“, HTTP 403).
> - Der Push von R24b ist **gescheitert**. R24b existiert **nur lokal**: Branch `r24b` im Worktree `E:\gta6\r24b`,
>   HEAD siehe `git log`.
> - **Ab jetzt keine GitHub-Sachen mehr** (Moritz, 2026-12-01). Das heißt:
>   - kein Push, kein Fetch, kein PR-Scan (`pr-scan.ps1` nicht mehr starten), kein `gh`, keine PRs oder Issues;
>   - nirgends hochladen und die Sperre nicht umgehen.
>   - Gearbeitet wird nur noch lokal: committen ja, pushen nein.
> - **Neue Repos, Forks oder PRs nur, wenn Moritz sie selbst schickt** (Link oder Datei). Dann nur das Geschickte lesen
>   und prüfen, wie bisher die Lite-Forks. Nicht selbst danach suchen.
> - Wo unten „Fork-Push“, „PR-Scan“ oder `origin/…` steht, gilt das nicht mehr.
>
> **NIE `git gc --prune`, `git prune`, `git fetch --prune`, `git remote prune`, `git reflog expire` oder
> `git branch -D` / `git update-ref -d` auf fremde Refs** im Repo `E:\gta6\VIctory-NVIDIA` (und seinen Worktrees).
> - Was in diesem `.git` liegt (285 MB), gibt es online nicht mehr:
>   - 1.199 Upstream-PRs als `refs/pr/<Nummer>` (#128–#4817);
>   - Upstream `main` bis `5fabb46ea` (2026-11-30);
>   - die Forks Lite, Lite2, RAZDA, AMD und foxhound;
>   - ~100 fremde Branches (`refs/fork/*`, `refs/marv/*`);
>   - alle Runden-Branches R17–R24b.
> - Gelöschte Refs kommen nie wieder. Moritz hat eine Kopie gemacht, trotzdem nichts davon löschen.
> - Keine Worktrees, Branches, Exes, Spielstände oder Logs löschen ohne Moritz' ausdrückliches Okay.

> **Neuer Chat: Hier anfangen.** Diese Datei soll allein reichen. Das Nachschlagewerk mit allen alten Runden ist
> `docs/moritz-handoff-final.md` (Abschnitte 1–11). Build-Hashes stehen in `E:\gta6\moritz-build\BUILD-INFO.md`.
> Mit Moritz wird **Deutsch** geredet: locker, direkt, ohne Floskeln.

---

## 1. Worum es geht

Moritz spielt einen Konsolentitel über **VIctory** (Übersetzer/Emulator-Schicht für D3D12, Rust) auf einer
**RTX 2080 SUPER mit 8 GB**. Er arbeitet mit seinem eigenen Fork:

- Fork: `moritz-eckhard-nickel/VIctory-NVIDIA` (Remote `origin`). Branches `main` = `moritz-low-vram` = R23c.
- Upstream: `trustno1-coder/VIctory-NVIDIA` (Remote `upstream`, **Push gesperrt**).

**Ziele, in dieser Reihenfolge:**
1. **Mehr fps.** Heute sind es ~12–13 fps.
2. **Stabile Bilder.** Einbrüche auf 2–6 fps sind schlimmer als ein niedriger Schnitt; 12–13 fps stabil wären „gut genug“.
3. **Keine neuen Grafikfehler.** Alte beheben, wo es geht.

**Rechner:** RTX 2080 SUPER 8 GB (Turing: kein Resizable BAR, keine DLSS-FG, FG läuft über den MFG Unlocker),
i5-10400F (6 Kerne / 12 Threads), 32 GB RAM, Windows 11, Biostar B560M-SILVER.

- **PCIe läuft seit 2026-11-30 mit Gen3 x16** (vorher x4). Ältere fps sind nicht vergleichbar.
- **RAM läuft nur mit 2133 MHz.** Gemischt: 2× Corsair CMK16GX4M2D3600C18 + 2× G.Skill F4-2666C19.
  Vorschlag für Moritz, nie selbst ändern: im BIOS manuell DDR4-2666, CL19-19-19-43, 1,20 V (nicht XMP 3600).

**Engpass:** CPU (Submit-Thread ~60–62 ms pro Bild) und GPU (~63 ms, Karte 85–89 % belegt) sind **beide** am
Anschlag. Schalter-Feintuning brachte in R22/R23 höchstens 2–3 ms. Echte Gewinne brauchen strukturelle Änderungen
(Abschnitt 7).

---

## 2. Regeln (immer, ohne Ausnahme)

1. **Keine Perf-Tests oder Autotests ohne Moritz' ausdrückliches Okay.** Am 2026-12-01 schrieb er wörtlich
   „HÖR AUF MIT DEM TESTS“. Vor jedem Autotest fragen.
2. **Während Moritz spielt:** kein Build, kein Kopieren nach `E:\gta6\gta6`, kein Test oder Autotest. Seinen
   Spielprozess nie beenden; nur sein Log mit `playbench.py` auswerten. Vor jedem Kill einer `victory.exe` den
   Elternprozess prüfen.
3. **Testketten ganz beenden.** `TaskStop` allein reicht nicht: die `bash`-Kette, `moritz-openworld`,
   `moritz-autotest` und `moritz-input` laufen sonst weiter und starten das Spiel neu. Prozesse nach Befehlszeile
   suchen und beenden. (Das ist einmal passiert, Moritz war zu Recht sauer.)
4. **Nichts aus dem Spiel committen:** keine Bilder, Logs oder Bytes des Titels. Game-Maschinencode (z. B. der
   LOD-Patch #3817) bleibt nur lokal.
5. **Commit-Identität:** `git -c user.name=moritz-eckhard-nickel -c user.email=moritz-eckhard-nickel@users.noreply.github.com commit …`.
   Commits enden mit `Co-Authored-By: Claude …`.
6. **GitHub: nichts mehr** (seit der DMCA-Sperre, Kasten oben):
   - kein Push, kein Fetch, kein PR-Scan, kein `gh`.
   - Neue Repos/PRs nur, wenn Moritz sie schickt; dann nur lesen.
   - Fremde Exes nie ausführen.
   - Kein `git gc --prune` und keine anderen Prune-Befehle (Kasten oben).
   - Branches nicht mergen ohne Moritz' Okay: R24b bleibt sein eigener Branch.
7. **clippy bleibt Pflicht vor jedem Commit einer Runde:**
   - `cargo clippy --workspace --all-targets --locked -- -D warnings`
   - dasselbe mit `--all-features`
   - Target `E:/gta6/moritz-local/target-check`, damit es den Release-Build nicht blockiert.
8. **Jede Version durchläuft die volle Pipeline:** Tests, clippy, Release-Build, Doku, Kopie nach `E:\gta6\gta6`,
   lokaler Commit, Bericht (kein Push mehr).
9. **Nie alle Puffer von der Karte nehmen.** `CARD_ALL=0` + `CARD_BUFFERS=0` + `CARD_WINDOWS_MB=0` + `WC_BAR=0`
   zusammen froren den ganzen PC ein. VRAM-Hebel immer **einzeln** testen.
10. **Schalter einzeln testen.** Drei einzeln saubere R23-Schalter ergaben zusammen schwarze und magentafarbene
    Bilder. Jeder Gewinner bekommt einen Screenshot-Bogen, bevor er ins Profil kommt.
11. **Builds:** erlaubt, während das Spiel lädt oder Shader baut, aber nie im Messfenster.
    `E:\gta6\moritz-local\r16\build-pause.ps1` friert cargo, rustc, clippy-driver und link dort ein.
12. **Upstream-PRs:** nichts für Linux, Proton, Wine, AMD oder FSR.
13. **Sicherheit, BIOS, Treiber:** nie selbst ändern, nur vorschlagen.
14. **DeepSeek-Helfer** (MCP `moritz-opencode`): optional für kleine Aufgaben, nie Geheimnisse senden.
    Regeln in `%USERPROFILE%\.claude\CLAUDE.md`.

---

## 3. Wo was liegt

| Pfad | Was |
|---|---|
| `E:\gta6\VIctory-NVIDIA` | Haupt-Checkout (Remotes: `origin` Fork, `upstream`, `lite`, `lite2`, `razda`, `amd`, `foxhound`; nur `origin` darf pushen) |
| `E:\gta6\r22` | Worktree, Branch `r22` = **R23c** (= `origin/main` = `origin/moritz-low-vram`, `6aacd7900`) |
| `E:\gta6\r24` | Worktree, Branch `r24` = R24 (`f99874941`), Basis für r24b |
| `E:\gta6\r24b` | Worktree, Branch `r24b` = **R24b**, nur lokal (Push wegen DMCA-Sperre gescheitert) |
| `E:\gta6\moritz-local\target` | Cargo-Target für Release-Build und Tests |
| `E:\gta6\moritz-local\target-check` | Cargo-Target für clippy |
| `E:\gta6\moritz-build` | `BUILD-INFO.md` (Exe-Hashes je Runde), `MERGED-PRS.md`, `pr-scan.ps1` |
| `E:\gta6\gta6` | Spielordner: `game_scarlett_master.exe`, `victory*.exe`, Startskripte, `moritz-openworld.ps1`, `inputs\` |
| `E:\gta6\moritz-local\r16` | lokal: `playbench.py`, `build-pause.ps1`, `cu.ps1`, `denkarbeit-r25.md`, `handtest-r23.md`, Testketten |
| `E:\gta6\moritz-local\shots` | lokale Screenshots (**nie committen**) |
| `E:\gta6\moritz-local\saves` | Spielstand-Schnappschüsse (`bench-nach-prolog` = offene Welt) |
| `%LOCALAPPDATA%\victory` | Saves, `cache\` (Shader-Cache), `logs\`, `victory-settings.txt` |

**Exes in `E:\gta6\gta6`:**
- `victory.exe` = R24b (nach dem Build kopiert); Kopie `victory-r24b.exe`.
- R23c liegt als `victory-r23c.exe` daneben.
- Ältere: `victory-r23.exe`, `victory-r22.exe`, `victory-r21.exe` …

Der Treiber-Shader-Cache ist nach Programmpfad geschlüsselt. Gespielt wird deshalb **immer** über
`victory.exe`, nicht über die `-rNN`-Kopien.

---

## 4. Starten

| Profil | Was |
|---|---|
| `moritz-start-r24b.cmd` | **aktuell.** Series S 720p (`--dlss quality` = Maximum der Series S), kein FG, kein Limit, `MNK=1`, `SCREEN_WAIT_MS=0`, `KEEP_SHOWN=2`, `THIN_THREADS=8`, `MIP_SKIP=2`, `RT_SKIP_DEAD=safe` |
| `moritz-start-r23c.cmd` | wie oben, ohne `RT_SKIP_DEAD` (für die R23c-Exe) |
| `moritz-start-performance.cmd` | altes 540p-Profil (R22) |
| `moritz-start-framegen.cmd` | Frame Generation 2x |
| `moritz-start-fg10.ps1` | FG 2x + 10 echte fps (`VICTORY_FRAME_PACE=100`) |

Für Moritz in einem sichtbaren Fenster starten:

```powershell
Start-Process powershell -WorkingDirectory 'E:\gta6\gta6' -ArgumentList '-NoExit','-ExecutionPolicy','Bypass','-File','E:\gta6\gta6\moritz-start-r24b.ps1'
```

Weitere Schalter anhängen: `moritz-start-r24b.cmd --set NAME=WERT`.

**Preload:**
- Der erste Start einer neuen Exe baut alle Shader, **~55 min**, wenn sich der Übersetzer geändert hat. Das ist bei
  R24/R24b der Fall: Shader-PRs #4683/#4680, Cache-Schlüssel 54/55.
- Ein Abbruch macht beim nächsten Start weiter.
- `-Preload` erzwingt den Preload, `-NoPreload` verhindert ihn.

**F1-Menü:** Gespeicherte F1-Werte gewinnen gegen CLI-Flags. Die Startskripte löschen daher bei jedem Start
`VICTORY_MENU_(CONSOLE|DLSS|S_RES|FRAMEGEN)` aus `victory-settings.txt`. Die Auflösung gehört also ins Profil.

**Log auswerten, wenn Moritz gespielt hat** (Log-Zeiten sind UTC, Moritz lebt in UTC+1):

```powershell
python E:\gta6\moritz-local\r16\playbench.py --from 2
```

Das Skript gibt fps, 10 %, p95, Bildzeit und verdrängte Texturen pro Minute aus.

---

## 5. Was Moritz will (Stand R24b)

- **720p Series S** ist die Basis. 540p → 720p brachte im Spiel sogar **+1,2 fps**, die Karte ist also nicht
  pixelgebunden. Upscaling auf 540p bringt nichts.
- **Texturen:** so niedrig wie möglich (`MIP_SKIP=2`). **Menschen** (Peds, Gesichter, Hände) in voller Auflösung,
  maximal Stufe 1. Pflanzen, Straßen und Gebäude dürfen niedrig sein, Pflanzen notfalls Stufe 3.
  - Mit MIP_SKIP sieht er keinen Unterschied, fühlt es aber klar flüssiger.
- **Stabil** ist so wichtig wie der Schnitt.
- **Keine Tests ohne sein Okay** (Regel 1).
- Für einen neuen Chat ein komplettes Handoff: diese Datei.

---

## 6. Was R24 und R24b enthalten

### R23c (= `origin/main`, `6aacd7900`)

- R22-Stand (`THIN_THREADS=8` im Profil) + ASK_WIDE (eigener Code, aus).
- **`VICTORY_MIP_SKIP=<n>`** (`crates/victory-gpu/src/resource.rs`):
  - Was es betrifft: Texturen, die der Titel befüllt (keine Render-Targets), 2D, mehrere Stufen, Kante ≥
    `VICTORY_MIP_SKIP_MIN` (512).
  - Die kommen ohne ihre n größten Stufen auf die Karte. n=1 spart −75 % Speicher je Textur, n=2 ~−94 %.
  - Umsetzung: `skip_floor()` hebt in `base_level()` die erste Stufe an. Der Rest läuft über den vorhandenen Weg
    `host.base` / `from_base` / `want_level`.

### R24 (Branch `r24`, `f99874941` + Doku `84b5daac7`), auf R23

| Commit | Inhalt |
|---|---|
| `4bc305ec8` | upstream/main 5fabb46ea: neues F1-Menü und F3-Panel; Fork-Zeilen übernommen |
| `ce3e991ba` | #4635 `VICTORY_PRESENT_PACE` (greift evtl. nicht mit Streamline/DLSS, prüfen) |
| `9ec8622db` | #4488 längste Spanne zuerst (`wide_each_scoped`) |
| `350d31eb3` | #4639 DirectStorage-Worker-Priorität |
| `28bbb1969` | #4444 kleine Deskriptor-Kopien auf dem Stack |
| `c491999de` | #4757 Fills nach Bytes, Journal ohne tote Writes (`COPIES_FILLS_FAST`, `WATCH_FAST_JOURNAL`; im Spiel aus) |
| `1dddb16ee` | #4683 `SHADER_SINK` (Cache-Schlüssel 54) |
| `e69415f4d` | #4680 `GUARDED_UNIFORM` (Cache-Schlüssel 55) |
| `24387d3a4` | MIP_SKIP (Cherry-Pick aus R23c) |
| `f99874941` | Merge-Fixes (`shadow.rs` `fast`, `watch.rs` `gap`, sechs UI-Lints) + **Menschen-Ausnahme** (unten) |

**Menschen-Ausnahme `VICTORY_MIP_FULL_SHADERS=<hash,…>`** (16-stellige Shader-Hashes):
- Bindet ein Draw einer dieser Pipelines eine Textur als SRV, ruft `draw.rs` (`readable()`) `resource::want_full()`
  auf.
- Die Textur bekommt `host.full = true` und wird mit allen Stufen neu gemacht (`base_for()` nimmt dann
  `base_level_whole`).
- Zähler `FULL_TEXTURES`, Log „textures kept whole for the draws of VICTORY_MIP_FULL_SHADERS“.
- **Der Mechanismus ist fertig, aber die Hashes der Menschen-Shader kennt noch niemand** (To-do 1).
- `VICTORY_SKIP_PIPELINES` gibt es seit R24 auch im Release-Build. Damit lassen sich Pipelines zum Identifizieren
  ausblenden.

### R24b (Branch `r24b`, nur lokal): alles Brauchbare aus den beiden Lite-Forks

| Commit | Herkunft | Inhalt | Standard |
|---|---|---|---|
| `a8a32a66d` | lite2 (enthonyaraujo) `ae76423b3` | Residency-/Speicher-Diagnose (`HostMemorySnapshot`, `room_terms` mit 8 Werten), `use_texture_pool(...)`: reservierte (gekachelte) Texturen bleiben gekachelt, auch wenn der Pool an ist | an, ändert kein Bild |
| `13a8221d8` | LITE (vix0e0e) `9f9de3100`, nur dieser Teil | `VICTORY_MAX_ANISO=1..16`: Obergrenze für anisotrope Filterung der Konsolen-Sampler | 16 = unverändert |
| `415096b40` | LITE `be4eeeb88`, nur dieser Teil | `VICTORY_POOL_IDLE_BLOCKS=<n>`: höchstens n leere Pool-Blöcke zur Wiederverwendung behalten | ungesetzt = keine Grenze |
| `edecbc2c8` | eigener | Test `reserved_texture_is_tiled_even_with_texture_pool_on` an die Signatur `host_texture_as(…, alias)` angepasst | – |

**Im Profil:** `VICTORY_RT_SKIP_DEAD=safe` (Upstream-Code `ac24e23ba`, war schon drin):
- Ohne `VICTORY_BVH_BUILDER` fallen tote Raytracing-Durchgänge weg: BVH-Skinning, Haar-BVH, BVH-Proben.
- `safe` behält die Reflexionspuffer (`RaytraceVBuffer`).
- Das entspricht der 48-Hash-Liste von VIctory-LITE („−40 ms GPU busy“ laut LITE, bei uns **ungemessen**).
- Aus: `--set VICTORY_RT_SKIP_DEAD=0`.

**Bewusst nicht übernommen** (Begründung, damit niemand es nochmal prüft):

| Quelle | Commit | Warum nicht |
|---|---|---|
| lite2 | `e2453aac1` adaptive memory | experimentell, opt-in, 61 Konflikte |
| lite2 | `0bc127939`, `c8f71c127` | Tiles/`on_demand`, nutzen wir nicht |
| lite2 | `d64f77703` Textur-Queue-Index | upstream hat `by_due`/`has_held` |
| LITE | `e46781c89` Wasser-Kachel-Slots | upstream hat `water_tile_append`/`water_light_writers` |
| LITE | `f2340228c` `JOIN_BARRIERS` | `rec::Rec` ersetzt den Listentyp; wir bündeln Übergänge schon; `PLACED_NORMAL` existiert |
| LITE | `ac6bdc76e` Shader-Skip | haben wir als `VICTORY_LEAVE_OUT` / `VICTORY_SKIP_PIPELINES` |
| LITE | `7b26ecbae` `WC_BAR` GPU_UPLOAD-Heap | Turing hat kein ReBAR |
| LITE | `bd392f0fa` Shared-OOM-Guard | für 16 GB RAM; wir haben 32 GB |
| LITE | Rest von `be4eeeb88` | RAM-Trims, 23 Konflikte |
| LITE | Rest von `9f9de3100` | Ambient-Ersatz (bei uns aus), CAS-Schärfe (upstream hat sie) |
| LITE | `e66dcc254` | riesiger Basis-Snapshot (Render-Scale, `TEXTURE_MAX_DIM` ≈ unser `MIP_SKIP`, Input-/Loader-Hooks) |

### Stand der Prüfung R24b

- clippy `--workspace --all-targets -D warnings`: grün, mit und ohne `--all-features`.
- Lib-Tests `victory-gpu`: **1.304 grün, 0 rot**, 76 ignoriert. Bekannt wackelig (hier grün):
  `host::refresh_tests::only_what_differs_goes_up`.
- Release-Build ist fertig: `victory.exe` = `victory-r24b.exe`, SHA-256
  `ce8e8f800e1560a427096d969b836366399cef8e7d8bec5dee6506fb4d20395e`.
- **Nicht gespielt, nicht gemessen, kein Screenshot-Bogen.** Shader-PRs #4683/#4680 und `RT_SKIP_DEAD` sind die
  größten Risiken für Bildfehler.

---

## 7. Was als Nächstes zu tun ist (Reihenfolge)

**Vorher immer Moritz fragen, ob ein Test laufen darf.**

1. **R24b anspielen lassen.**
   - Moritz spielt, danach Log mit `playbench.py` gegen R23c vergleichen (R23c: 13 fps, Median-Bildzeit ~80 ms,
     verdrängt 5.000/min).
   - Auf Spiegelungen achten (`RT_SKIP_DEAD`) und auf neue Muster oder Farben (Shader-PRs).
   - Bei Bildfehlern einzeln zurücknehmen: `--set VICTORY_RT_SKIP_DEAD=0`, `--set VICTORY_SHADER_SINK=0`,
     `--set VICTORY_GUARDED_UNIFORM=0`.
2. **Menschen-Shader finden → `VICTORY_MIP_FULL_SHADERS` füllen** (R25.1, Moritz' Hauptwunsch):
   - Mit `VICTORY_CARD_METER_PIPELINES=1` (lief **noch nie**) die Pipelines eines Bildes mit Figur nah listen.
   - Kandidaten per `VICTORY_SKIP_PIPELINES=<hash>` ausblenden und mit Screenshot (`cu.ps1 -Shot`) prüfen, ob Haut,
     Haare, Augen oder Kleidung verschwinden.
   - Die gefundenen Hashes in `moritz-start-r24b.ps1` als `VICTORY_MIP_FULL_SHADERS` eintragen.
   - Bildvergleich Gesicht nah: MIP_SKIP 0 gegen 2 mit Ausnahme.
   - Pflanzen: Stufe 3 nur, wenn ein Weg gefunden ist, Laub-Pipelines zu erkennen (Alpha-Test, `discard`). Sonst
     bleibt alles auf 2.
3. **Teure Shader** (R25.2):
   - `CARD_METER_PIPELINES=1` liefert die 48 teuersten Pipelines pro Bild.
   - Die Top 5 im Übersetzer ansehen: Waterfall-Schleifen, 64-Bit-Emulation, fehlende Wave-Ops, zu breite
     UAV-Barrieren.
   - Zickzack-Muster in Spiegelungen und Whirlpool per Capture eingrenzen (eher falsch gelesene Textur als
     Geometrie).
4. **Leere Refreshes** (R25.3):
   - Pro Bild 5.524 Refreshes, davon 4.776 ohne Kopie, zusammen ~19 ms Submit-Thread.
   - Erst die Zeit für leere und volle getrennt zählen, dann leere gar nicht erst anlegen.
   - `FLUSH_FAST_NOOP` brachte nichts.
5. **Bus** (R25.4, Hypothese):
   - 2,9 GB Fenster auf Titelspeicher liegen im PC-RAM und werden über PCIe gelesen.
   - `nvidia-smi dmon -s pucvt` neben einem Lauf (rxpci) anschauen.
   - Dann `VICTORY_CARD_WINDOWS_PERCENT` 85/90 **einzeln** testen; MIP_SKIP macht dafür Platz frei.
6. **Upload-Schlange** (R25.5): Weiße Pflanzen/Hände 1,5–4 s sind Erst-Uploads in der Schlange (der älteste fällige
   Slot ist ~20 Bilder alt), **nicht** Eviction. Laub und große Flächen vorziehen.
7. **Optionale Lite-Schalter einzeln testen:**
   - `VICTORY_MAX_ANISO=4` oder `8` (GPU-Zeit, Bild minimal weicher).
   - `VICTORY_POOL_IDLE_BLOCKS=8` (VRAM).
8. **Native 1080p** (Series X + DLAA) erst, wenn MIP_SKIP genug Platz schafft.
9. **Wenn R24b gut ist:**
   - BUILD-INFO-Eintrag, README-Absatz, `docs/moritz-handoff-final.md` Abschnitt 0 nachziehen.
   - **Nicht mergen**, solange Moritz es nicht sagt. R24b bleibt der eigene Branch `r24b`; die nächste Runde
     (R25) zweigt lokal von `r24b` ab.
   - Hinweis für später: `r24b` stammt von R23 ab, nicht von R23c `6aacd7900`. Ein Merge wäre kein Fast-Forward.
10. **PRs:** Kein PR-Scan mehr (GitHub ist tabu). Quellen sind nur noch:
    - die lokal gecachten `refs/pr/<N>` (Stand 2026-12-01; `MERGED-PRS.md` sagt, was schon drin ist);
    - was Moritz selbst schickt.
    Übernommen wird weiterhin nur, was fps oder Grafik auf 8 GB verbessert.

**Testverfahren** (abgesprochen):
- Große Hebel: 2 Läufe; Feintuning: 3 Läufe.
- Nur der Open-World-Test: `moritz-openworld.ps1 -Profile r24b -Runs 2 -Set NAME=WERT -Tag …`, Spielstand
  `bench-nach-prolog`.
- Geplant: ein Spielstart pro Block mit 3 Messfenstern hintereinander (spart ~40 % Zeit).
- Neben dem Median immer p99, das längste Bild und die Bilder über 200 ms auswerten.
- Gewinner erst nach Screenshot-Bogen ins Profil.

---

## 8. Bekannte Grafikfehler (Moritz' Handtest R23/R23c)

- Pflanzen weiß 3–4 s, Hände/Handy weiß 1,5–2 s: Upload-Schlange, nicht Eviction.
- Weiße Lichtpunkte im Haus (Staub ohne Textur); Licht im Haus pulsiert leicht.
- Spiegelungen kaputt: ~960 RT-Durchgänge pro Bild fallen weg, weil der Structure Builder fehlt.
- Zickzack-/Rautenmuster auf Wasser, Boden und in Spiegelungen; Whirlpool kaputt.
- Schnelles Fahren:
  - Ferntexturen und Autos mit wenigen Polygonen, 1–2 s;
  - schwarze Flecken im Boden;
  - bis 14.000 Texturen/min verdrängt, p95 285–410 ms.
  Das ist der schlimmste Fall für die Stabilität.
- Boden ansehen bringt 16–17 fps; Minimum beim Spielen ~8 fps.
- FG 2x + Limit 10: sehr gleichmäßig, aber mehr weiße Pflanzen (FG braucht 1,5–2 GB VRAM).

---

## 9. Offene Punkte direkt nach diesem Handoff

- Build, clippy (beide Varianten) und Tests sind grün (Abschnitt 6).
- R24b ist nach `E:\gta6\gta6` kopiert. Moritz hat am 2026-12-01 um ~20:28 den Preload gestartet (~55 min). Ist er
  durch, startet das Spiel ohne Wartezeit.
- R24b liegt **nur lokal** (Branch `r24b`). Der Push ist an der DMCA-Sperre gescheitert, und es wird nicht mehr gepusht.
- Kein PR-Scan mehr, GitHub ist tabu (Kasten oben).
- Moritz hat alles kopiert (Repo, Worktrees, Spielordner, Notizen), zur Sicherheit, falls etwas gelöscht wird.
- BUILD-INFO hat einen R24b-Eintrag.
- README und `docs/moritz-handoff-final.md` sind für R24/R24b noch **nicht** nachgezogen. Bis dahin ist diese Datei
  die Quelle.
