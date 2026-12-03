# HANDOFF: Moritz Victory Fork (VIctory-NVIDIA auf 8 GB), Stand R27b, 2026-12-02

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

> **STAND R27b (2026-12-02, nachts):** Branch `r26`, Worktree `E:/gta6/r25`. Aktuell: Profil
> `moritz-start-r27.cmd`, Abschnitt 6f. Nachtprotokoll: `E:/gta6/moritz-local/r16/nachtprotokoll-r27.md`.
>
> **STAND R26 (2026-12-01, nachts):** Branch `r26` im Worktree `E:\gta6\r25` (der Ordner heißt weiter r25),
> zweigt von `r25` ab, nur lokal. Aktuell: Profil `moritz-start-r26.cmd`, Abschnitt 6e. Ungetestet.
>
> **STAND R25 (2026-12-01, spät):** Branch `r25`, zweigt von `r24b` ab, nur lokal.
> Profil `moritz-start-r25.cmd`. Was R25 ist und warum, steht in **Abschnitt 6a**. Kurz:
> - Moritz' Urteil zu R24b: Shading komplett kaputt, Mips zu niedrig (Menü und Spiel matschig), Audio knackst,
>   fps etwas höher, aber nicht angenehm, F1/fps-Anzeige hässlich, Start kam bei ihm mit 540p hoch.
> - R25 nimmt `RT_SKIP_DEAD` raus, kürzt Texturen nur noch ab 2048 px um eine Stufe, lässt Menschen, Menü,
>   Ladebildschirm und HUD voll, macht das Overlay schwarz, erzwingt 720p und hebt die Audio-Thread-Priorität.
> - **R25 hat Moritz am 2026-12-01 um 22:07 fünf Minuten gespielt** (Abschnitt 6b): Shading besser, aber im Haus
>   noch falsch, Spiegelungen im Auto kaputt, Audio-Knackser maximal, mehr weiße Texturen, läuft schlecht.
> - **R25b** (Profil `moritz-start-r25b.cmd`) hat Moritz um 22:35 mit Messung gespielt: Audio „1a“, keine weißen
>   Texturen, sieht sonst gut aus; Shading/Shader weiter kaputt, Texturen und Modelle laden erst sehr nah.
> - **Die Messung hat den Engpass gezeigt: der PCIe-Bus, nicht Rechenlast** (Abschnitt 6c). **R25c** (Profil
>   `moritz-start-r25c.cmd`) ist R25b plus Screenshot-Taste plus das „Bus-Paket“. Gespielt 22:55: **ohne
>   Wirkung**, Abschnitt 6d. Aktuell ist das Profil `moritz-start-r25d.cmd` (gleiche Exe), ungetestet.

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
| `E:\gta6\r25` | Worktree, Branch `r25` = **R25**, nur lokal, zweigt von `r24b` ab |
| `E:\gta6\moritz-local\target` | Cargo-Target für Release-Build und Tests |
| `E:\gta6\moritz-local\target-check` | Cargo-Target für clippy |
| `E:\gta6\moritz-build` | `BUILD-INFO.md` (Exe-Hashes je Runde), `MERGED-PRS.md`, `pr-scan.ps1` |
| `E:\gta6\gta6` | Spielordner: `game_scarlett_master.exe`, `victory*.exe`, Startskripte, `moritz-openworld.ps1`, `inputs\` |
| `E:\gta6\moritz-local\r16` | lokal: `playbench.py`, `build-pause.ps1`, `cu.ps1`, `denkarbeit-r25.md`, `handtest-r23.md`, Testketten |
| `E:\gta6\moritz-local\shots` | lokale Screenshots (**nie committen**) |
| `E:\gta6\moritz-local\saves` | Spielstand-Schnappschüsse (`bench-nach-prolog` = offene Welt) |
| `%LOCALAPPDATA%\victory` | Saves, `cache\` (Shader-Cache), `logs\`, `victory-settings.txt` |

**Exes in `E:\gta6\gta6`:**
- `victory.exe` = R26 (nach dem Build kopiert); Kopie `victory-r26.exe`. R25c liegt als `victory-r25c.exe` daneben. R25b und R25 liegen als `victory-r25b.exe` / `victory-r25.exe` daneben.
- R24b liegt als `victory-r24b.exe` daneben.
- R23c liegt als `victory-r23c.exe` daneben.
- Ältere: `victory-r23.exe`, `victory-r22.exe`, `victory-r21.exe` …

Der Treiber-Shader-Cache ist nach Programmpfad geschlüsselt. Gespielt wird deshalb **immer** über
`victory.exe`, nicht über die `-rNN`-Kopien.

---

## 4. Starten

| Profil | Was |
|---|---|
| `moritz-start-r27.cmd` | **aktuell.** Exe R27b: 12 DirectStorage-Worker auf −1, `MIP_SKIP=1` ab 512 px; die zwei TemporalResolve-Shader laufen (Abschnitt 6f) |
| `moritz-start-r26.cmd` | Reserve-Experiment, langsamer (Abschnitt 6f). Exe R26: VRAM-Reserve für Fenster (`CARD_WINDOWS_RESERVE_MB=1280`), `CARD_WINDOWS_LATE=1`, `CARD_WINDOWS_PERCENT=90`, `MIP_SKIP=2`, `MIP_FULL_PEOPLE=0` (Abschnitt 6e) |
| `moritz-start-r25d.cmd` | ohne Wirkung auf fps (Abschnitt 6e). Exe R25c; `CARD_WINDOWS_MB=1280` ohne LATE, `MIP_SKIP=2`, `AMBIENT_SPECULAR=1` (Abschnitt 6d) |
| `moritz-start-r25c.cmd` | Bus-Paket mit LATE: wirkungslos (Abschnitt 6d). Wie r25b plus Bus-Paket: `CARD_WINDOWS_MB=2048`, `CARD_WINDOWS_LATE=1`, `MIP_SKIP=2` (Abschnitt 6c); Screenshot-Taste Ö |
| `moritz-start-r25b.cmd` | Rückfall ohne Bus-Paket. Wie r25, aber `DSTORAGE_WORKERS=12` + `DSTORAGE_PRIORITY=-1`, `RT_SKIP_DEAD=inputs`, `MIP_SKIP=1` ab 512 px, kein `XMA_PRIORITY` (Abschnitt 6b) |
| `moritz-start-r25.cmd` | R25 (mehr weiße Texturen, Audio schlecht). Series S 720p (`--dlss quality`), kein FG, kein Limit, `MNK=1`, `SCREEN_WAIT_MS=0`, `KEEP_SHOWN=2`, `THIN_THREADS=8`, `MIP_SKIP=1` + `MIP_SKIP_MIN=2048`, `XMA_PRIORITY=2`; **kein** `RT_SKIP_DEAD` |
| `moritz-start-r24b.cmd` | R24b (Shading kaputt, nicht mehr nehmen). Series S 720p (`--dlss quality` = Maximum der Series S), kein FG, kein Limit, `MNK=1`, `SCREEN_WAIT_MS=0`, `KEEP_SHOWN=2`, `THIN_THREADS=8`, `MIP_SKIP=2`, `RT_SKIP_DEAD=safe` |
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

### Moritz' Playtest R24b (2026-12-01, 21:24–21:38 Uhr, Log `victory-nvidia-play-20261201-192840-8960.log`)

`playbench.py --from 2`, 11,8 min: fps Mittel 13,9, **Median 12,0**, 10 % 10,0, Median-Bildzeit **87,5 ms**,
4.634 Texturen/min verdrängt, 945 gleich wieder gebraucht (K). Nur 3 von 696 Sekunden unter 8 fps (um 21:31,
längstes Bild 627 ms, da war das F1-Menü offen), 7 Sekunden mit einem Bild über 200 ms. Keine Abstürze, kein
Device Removed, kein `0x80070057`. Szene laut Log 1280x720, DLSS Quality.

Vergleich R23c (Log `...-180913-12728.log`, 540p, MIP_SKIP=1, 21,6 min): Median 12,0 fps, Median-Bildzeit 83,2 ms,
4.682/min verdrängt. **R24b ist also bei fps gleich (Rauschen), bei der Optik schlechter.**

Was der Log außerdem zeigt:
- **MIP_SKIP macht die Texturblöcke nicht kleiner, aber es schafft Platz in ihnen.** Texturblöcke auf der Karte:
  ohne MIP_SKIP ~2.900 MB, Stufe 1 ~2.650 MB, Stufe 2 ~2.700 MB (belegt bleibt belegt). Die Kopien darin:
  Stufe 1/2 ab 512 px 1,5–1,8 GB und „room“; R25 (Stufe 1 erst ab 2048 px) 2,4 GB und „no room, new textures
  wait“. Folge: weiße Wieder-Uploads pro Minute (K) 80 (Stufe 2), 177 (Stufe 1), 295 (R25). **Die erste Fassung
  dieses Absatzes („spart praktisch kein VRAM“) war falsch gelesen:** MIP_SKIP tauscht Schärfe gegen weiße
  Texturen.
- Die Karte ist voll, aber nicht mit Texturen: Budget ~6.950 MB, davon Render-Targets 1,4–1,6 GB, Kopien von
  Titel-Puffern 0,7 GB, Kartenkopien von Titelspeicher 0,56 GB, Fenster 0,25–0,45 GB, nicht gezählt 0,6–0,7 GB.
  Für Texturen bleiben ~2,6 GB. **3,4 GB Fenster auf Titelspeicher liegen im PC-RAM** (Bus-Hypothese, To-do 5).
- GPU ~86 % belegt, Submit-Thread 48–50 ms, Bild 83–87 ms: in 720p bremst die Karte, die CPU steht kurz dahinter.
- 2 Compute-Shader übersetzen nicht (`71883e40620a567a`, `34992f2b65a789a5`: „no wave32 lowering for this
  wave64 program“). Das war in R23c genauso, ist also nicht neu.
- Streamline meldet einmal „presentCommon() was not observed“ und für „ultra quality“ eine ungültige Größe.
  Beides gab es schon in R23c.

## 6a. Was R25 enthält (Branch `r25`, auf `r24b`)

| Thema | Änderung | Wo |
|---|---|---|
| Shading | `VICTORY_RT_SKIP_DEAD` ist aus dem Profil raus. `safe` ließ `CS_ScreenProbes_TraceRays*_BVH` weg; die Proben behalten dann alte Werte. `make.rs` beschreibt denselben Fehler schon für `CS_ScreenProbes_ActivateRays` (Magenta-/Violettstich, kein fps-Gewinn). **Vermutung aus Code und Log, nicht per Bild bestätigt.** | `moritz-start-r25.ps1` |
| Mips | Profil: `VICTORY_MIP_SKIP=1` + `VICTORY_MIP_SKIP_MIN=2048`. Nur 2K/4K-Texturen verlieren eine Stufe (4K → 2K, 2K → 1K), alles bis 1024 px bleibt voll. | Profil |
| Menschen | `keeps_full()` hält Texturen von Pipelines mit `BLENDINDICES`/`BLENDWEIGHT` im Vertex-Layout voll (`VICTORY_MIP_FULL_PEOPLE`, an; `=0` aus). Damit ist die Hash-Suche für `VICTORY_MIP_FULL_SHADERS` nicht mehr nötig. Offen: Figuren, die über Mesh-Shader ohne Vertex-Layout gezeichnet werden, erkennt das nicht. | `pipeline.rs` |
| Menü, Ladebildschirm, HUD | Texturen von Draws ohne Tiefentest und ohne Stencil bleiben voll (`GraphicsState::flat_pass`, `VICTORY_MIP_FULL_FLAT`, an; `=0` aus). | `pipeline/host.rs`, `pipeline.rs` |
| Overlay | F1-Menü, F2, F3-Panel und fps-Zeile schwarz mit weißer Schrift statt Upstreams lila-pinkem „Vice City“-Theme. Titelzeile „MORITZ VICTORY FORK  R25“, Fußzeile statt des gesperrten GitHub-Links. | `host/font.rs` (`theme`), `host/menu.rs` |
| 720p | Ein Series-S-Start ist nie unter 1280x720: kleinere gespeicherte Größen oder `--dlss performance` werden zu 720 + DLSS Quality. Zurück nur mit `--set VICTORY_S_RES_BELOW_720=1`. | `apps/victory/src/play.rs` (`settings`) |
| Audio | Profil: `VICTORY_XMA_PRIORITY=2`. Der XMA-Decoder lief auf derselben Priorität wie ~15 Helfer-Threads auf 12 logischen Kernen (bekanntes Muster, #1970). **Ungetestet.** Zurück: `--set VICTORY_XMA_PRIORITY=1`. | Profil |

Unverändert: der Shader-Übersetzer (`victory-shader`) und alle Cache-Schlüssel. Der erste Start baut nur
Pipelines, **kein 55-Minuten-Preload**. `SHADER_SINK` und `GUARDED_UNIFORM` bleiben an; ist das Shading in R25
immer noch falsch, sind sie die nächsten Verdächtigen (`--set VICTORY_SHADER_SINK=0`, dann
`--set VICTORY_GUARDED_UNIFORM=0`; jedes Umschalten übersetzt alle Shader neu, ~55 min).

Im Log prüfbar: „under VICTORY_MIP_SKIP the textures of these draws stay whole“ (Start) und „textures kept whole
under VICTORY_MIP_SKIP for the draws that read them“ (Zähler in Zweierpotenzen). Steigt der Zähler in die
Zehntausende, zieht `flat_pass` auch Welt-Texturen mit (dann `VICTORY_MIP_FULL_FLAT=0` testen).

Prüfung R25: siehe `E:\gta6\moritz-build\BUILD-INFO.md`, oberster Eintrag.

## 6b. Moritz' Playtest R25 und was R25b daraus macht

Log `victory-nvidia-play-20261201-210518-31316.log`, 22:07–22:12 Uhr, nur 4,2 min ab Minute 2 (alles Aufwärmphase
nach neuer Exe): Median **11,0 fps**, Median-Bildzeit **98,8 ms**, 7.214 Texturen/min verdrängt, K 295/min.
Karte 74–84 % belegt, **Submit-Thread 62–80 ms** (R24b: 48–52 ms): in dieser Sitzung bremste die CPU.

Moritz: Shading besser, im Haus noch „all over the place“, Straße okay, Spiegelungen im Auto unbrauchbar,
Audio-Knackser maximal, weiße Texturen häufiger, „er war noch am Shader compilen“.

Was der Log dazu sagt:
- **Shader im Spiel:** Der Preload lief 22:06 in ~40 s durch (4.165 Shader aus dem Cache, 4.423 Host-Pipelines), im
  Spiel kamen nur ~15 neue. Was man merkt, sind die ersten Bindungen (2.918 in der ersten Spielminute) nach einer
  neuen Exe. Die F2-Zeile „DRAWS SKIPPED, THEIR SHADERS CANNOT BE CONVERTED YET“ meint die 2 nicht übersetzbaren
  Compute-Shader und die absichtlich weggelassenen RT-Durchgänge, kein laufendes Kompilieren.
- **Audio und Nachladen:** Seit R24 (#4639) laufen auf diesem PC **3 DirectStorage-Worker auf normaler Priorität**
  statt 12 auf −1 (Logzeile „dstorage: workers“). Über sie laufen Texturen und `audio.rpf`. Der PR selbst nennt den
  Preis: weniger Textur-Durchsatz. Verdacht: Audio-Streams warten hinter Textur-Anfragen. Das passt zeitlich
  (Audio-Klagen erst ab R24b) und zu „mehr Verdrängung = mehr Knackser“, ist aber **nicht bewiesen**.
  `VICTORY_XMA_PRIORITY=2` hat nicht geholfen.
- **Weiße Texturen:** siehe korrigierter MIP_SKIP-Absatz in Abschnitt 6.
- **CPU:** R24b ließ mit `RT_SKIP_DEAD=safe` auch `CSComputeSkinning*` und `CSGenerateHairVB` weg (Geometrie nur für
  den BVH-Builder, der aus ist). R25 rechnet sie wieder. Die beiden Logs sind an anderen Orten entstanden, das ist
  also ein Hinweis, keine Messung.
- **Menschen-Ausnahme:** nur 128 Texturen wurden voll gehalten. `flat_pass` zieht also keine Welt-Texturen mit;
  ob `skinned()` die Figuren trifft, ist damit aber auch nicht gezeigt.

**R25b** (Code: `VICTORY_RT_SKIP_DEAD=inputs` in `pipeline/make.rs`; Profil `moritz-start-r25b`):

| Was | Wert | Warum |
|---|---|---|
| `VICTORY_DSTORAGE_WORKERS=12`, `VICTORY_DSTORAGE_PRIORITY=-1` | wie R23c | Audio-Aussetzer, Nachladen |
| `VICTORY_XMA_PRIORITY` | raus | half nicht |
| `VICTORY_RT_SKIP_DEAD=inputs` | neu: nur Skinning/Haar für den Builder fallen weg, Screen-Probes laufen | CPU-Zeit von R24b ohne dessen kaputtes Licht |
| `VICTORY_MIP_SKIP=1` ab 512 px | wie R23c | weniger weiße Texturen; diesen Stand fand Moritz optisch unauffällig |

Einzeln zu testen (nicht im Profil): `--set VICTORY_AMBIENT_SPECULAR=1` (F1: REFLECTION ESTIMATE). Ohne ihn bekommen
Spiegelungs-Strahlen, die nichts treffen, das Licht des Himmels, auch im Auto und im Haus (`ambient.rs`: 10–30 gegen
0,01–0,1 im Raum). Das ist der wahrscheinlichste Grund für die Spiegelungen im Auto.

## 6c. Die Messsitzung R25b (2026-12-01, 22:31–22:36) und R25c

Moritz spielte ~3,5 min mit `VICTORY_CARD_METER_PIPELINES=1`, daneben `nvidia-smi dmon -s pucmt`
(`E:\gta6\moritz-local\r16\dmon-r25b-20261201-223117.txt`). Log `victory-nvidia-play-20261201-213119-31248.log`.
Die fps dieser Sitzung zählen nicht (Median 8, der Zeitmesser kostet; die 5-fps-Dips kamen daher).

**Befund 1: Die Karte wartet auf den Bus.** In der Spielphase (162 s):

| Größe | Wert |
|---|---|
| GPU „Auslastung“ (sm) | 80–99 % |
| Leistungsaufnahme | 100–117 W (Mittel 96 W) von ~250 W |
| Speicher-Controller | 3–7 % |
| PCIe herein (rxpci) | 4–6,5 GB/s, Spitze 13 GB/s |
| VRAM belegt (alle Prozesse) | 7,57 von 8,19 GB |

Bei ~10 fps sind das 400–600 MB, die die Karte **pro Bild** aus dem PC-RAM liest. Hochgeladen werden nur ~50 MB
pro Bild; der Rest sind Draws, die Vertices, Indizes und Konstanten aus „Fenstern“ auf Titelspeicher lesen.
`shadow.rs` beschreibt dasselbe Bild schon für x4 (96 % belegt bei 120 W, 3–7 GB/s). x16 hat den Bus schneller
gemacht, das Muster ist geblieben.

**Befund 2: Kein teurer Einzel-Shader.** 85–114 ms Kartenzeit pro Bild verteilen sich auf 2.500–3.000 Bindungen
von ~1.500 Pipelines. Die teuerste braucht 3,0 ms, die Top 80 zusammen ~59 ms; fast alles Mesh-Shader-Geometrie.
„Die Top-5-Shader im Übersetzer optimieren“ (alter To-do 3) bringt deshalb wenig.

**Befund 3: Warum die Fenster nicht auf der Karte liegen.** Log: „card room for windows window_card_mb=649“ und
„copies whose GPU-visible side is system memory, alive 1153 (3856 MB): budget 2348 MB, cap 1507 MB“. Also scheitern
1,5 GB nur an der Obergrenze von 649 MB (9 % des Budgets), 2,3 GB am Budget, weil Texturen den Rest füllen.

**R25c = R25b + Bus-Paket** (nur Schalter, alle drei neu für diesen PC, gehören zusammen):

| Schalter | Wirkung |
|---|---|
| `VICTORY_CARD_WINDOWS_MB=2048` | bis 2 GB Fenster in den VRAM statt 649 MB |
| `VICTORY_CARD_WINDOWS_LATE=1` | (#3574, bisher aus) den Platz bekommen die Fenster, die in den meisten Bildern gelesen werden, nicht die ersten |
| `VICTORY_MIP_SKIP=2` | macht den Platz frei; Menschen/Menü/Ladebildschirm/HUD bleiben voll |

Erwartung: weniger rxpci, mehr Watt, kürzere GPU-Zeit. **Ungetestet.** Risiko: Texturen haben ~1,4 GB weniger
Platz (weiße Texturen, „no room“), und wenn die Karte über ihr Budget gerät, lagert Windows aus (5 fps). Die
Zulassung prüft Budget und `card_copy_fits`, sollte das also verhindern. Zurück: `moritz-start-r25b.cmd`.
Auswertung danach: dmon (rxpci, W), „windows of title memory“ in der Zeile „card memory by owner“, die
residency-Zeile (budget/cap), playbench.

**Neu im Code (R25c):** Screenshot-Taste. Ö (`VK_OEM_3`, `VICTORY_SHOT_VK`) speichert das nächste Bild als PNG nach
`%LOCALAPPDATA%\victory\shots` (`VICTORY_SHOT_DIR`); die fps-Zeile zeigt 2 s „SHOT n SAVED“. An, außer mit
`--noscreenshot` oder F1 „SCREENSHOT KEY (OE)“ (`VICTORY_SHOT_KEY=0`). Die Bilder nie committen.

**Offen aus Moritz' Rückmeldung:**
- Shading/Shader „immer noch broken“: jetzt mit Screenshots eingrenzen. Kandidaten: `SHADER_SINK`,
  `GUARDED_UNIFORM` (je ~55 min Preload), `VICTORY_AMBIENT_SPECULAR=1` für Spiegelungen.
- Maus/Tastatur: „manches geht nicht, auch Q“. `bindings.ini`: `RB = Q`. Welche Aktionen fehlen, hat er noch
  nicht gesagt: nachfragen.
- Texturen/Modelle laden erst sehr nah.

## 6d. Moritz' Sitzung R25c (2026-12-01, 22:55–23:05) und R25d

Log `victory-nvidia-play-20261201-215443-4796.log`, dmon `dmon-r25c-20261201-225442.txt`, 22 Screenshots in
`%LOCALAPPDATA%\victory\shots` (die Taste funktioniert).

**Das Bus-Paket hat nicht gewirkt.** 7,2 min ab Minute 2: Median 11,0 fps, 97,7 ms, 9.279 verdrängt/min.
dmon: 112 W im Mittel, rxpci 6,1 GB/s (R25b: 4–6,5), Karte 80 % belegt, Submit-Thread 65 ms.
- Grund: mit `VICTORY_CARD_WINDOWS_LATE=1` lag **kein Fenster** im VRAM (Zeile „card memory by owner“ nennt
  auf der Karte keine Fenster mehr, 4.353 MB im PC-RAM). Spät platzierte Fenster brauchen in dem Moment Platz
  unter `window_line`; die Karte war da schon zu 96 % voll mit Texturen. LATE taugt auf 8 GB nur, wenn den
  Fenstern Platz reserviert wird (Code: `window_line` ist durch die Texturlinie `room_line` gedeckelt).
- Texturkopien 2.358 MB trotz MIP_SKIP=2: 8.192+ Texturen wurden voll gehalten (`MIP_FULL_PEOPLE`/`MIP_FULL_FLAT`).
  Eine der beiden Ausnahmen greift viel breiter als gedacht (Verdacht: Meshes mit Knochen sind auch Pflanzen und
  Fahrzeuge). Einzeln prüfen: `--set VICTORY_MIP_FULL_PEOPLE=0` bzw. `--set VICTORY_MIP_FULL_FLAT=0`.

**Rechnung, warum 8 GB nicht reichen:** Budget 6,7 GB. Fest: Render-Targets 1,33 + Titel-Puffer 0,69 +
Kartenkopien 0,55 + Sonstiges 0,77 = 3,34 GB. Dazu Texturen 2,4–3,1 GB und Fenster 4,35 GB: zusammen ~10 GB.
Was nicht passt, liest die Karte über den Bus. `nvidia-smi` zeigt 7,53 GB belegt, davon ~1 GB andere Programme
(Browser, Vesktop, Medal): die schließen bringt Budget.

**Screenshots (Auswahl):**
- 002 gegen 003–005: Licht im Haus schwankt zwischen fast schwarz und hell mit Gelbstich; 004/005 weiße Punkte
  (Staub ohne Textur); 007/008 Vorhänge und Fenster überstrahlt.
- 012–016 beim Fahren: Straße ohne Textur (glatt beige, keine Markierungen), Autos als grobe graue Modelle. Im
  Stand (011, 017–022) scharf. Das ist die Upload-Schlange, die bei ~10 fps nicht nachkommt.
- 017/018: Autolack matt grau, keine Spiegelung der Umgebung.
- Keine falschen Farben, keine Zickzack-Muster, keine schwarzen Flächen in diesen Bildern.

**R25d** (gleiche Exe, Profil `moritz-start-r25d`): `CARD_WINDOWS_LATE` raus, `CARD_WINDOWS_MB=1280`,
`MIP_SKIP=2`, neu `VICTORY_AMBIENT_SPECULAR=1` (Spiegelungen). Ungetestet.

**Was wirklich fehlt (Code, noch nicht gebaut):** Fenstern im VRAM Platz vor den Texturen reservieren und nur die
gelesenen Bereiche der Fenster platzieren (53 % der Fenster-Bytes liegen überhaupt zwischen den Anfragen), und
die Upload-Schlange beim Fahren (`VICTORY_TEXSPK_PASS_MS`, Standard 8).

## 6e. R25d gespielt, und R26 (Branch `r26`, Worktree `E:\gta6\r25`)

**R25d** (Moritz, 2026-12-01 23:16, nur 2,8 min ab Minute 2, vor allem Screenshots): Median 10 fps, 104,5 ms,
rxpci 5,6 GB/s, 117 W. Auf der Karte lagen nur 274 MB Fenster trotz Obergrenze 1.280 MB: die Texturen füllen den
Platz zuerst. `VICTORY_AMBIENT_SPECULAR=1` lief („stand-in for reflections“ im Log). Screenshots 23–47: Licht im
Haus gleichmäßiger als in R25c, Vorhänge weiter überstrahlt, beim Fahren Straßen mit Textur und Markierungen;
keine falschen Farben gesehen. Ob der Autolack besser ist, hat Moritz noch nicht gesagt.

**R26, Code** (`shadow.rs`, `resource.rs`): `VICTORY_CARD_WINDOWS_RESERVE_MB=<n>` (Standard 0 = wie bisher).
`window_room_kept()` = Reserve (höchstens `window_card_most`) minus was Fenster schon auf der Karte halten.
Die Textur-Schlange zählt das wie den Platz für Kartenkopien und Render-Targets mit (`queue_room_kept()` an den
vier Stellen: `queue_use`, erste Uploads, Raum-Zeile, Sweep), lässt den Platz also frei und räumt ihn frei. Die
Fenster-Linie (`window_line`) zieht die eigene Reserve nicht ab.

**R26, Profil `moritz-start-r26`:** wie r25d, dazu `CARD_WINDOWS_RESERVE_MB=1280`, `CARD_WINDOWS_MB=1280`,
`CARD_WINDOWS_PERCENT=90` (sonst endet die Fenster-Linie bei 80 % des Budgets), `CARD_WINDOWS_LATE=1` (jetzt mit
Platz sinnvoll: die meistgelesenen Fenster zuerst), `MIP_SKIP=2`, `MIP_FULL_PEOPLE=0` (Texturen haben nur noch
~1,4 GB; Gesichter unschärfer). **Ungetestet.**

Auswertung nach Moritz' Sitzung: „card room kept for windows ahead of textures“ (Start), in „card memory by owner“
die Zeile „windows of title memory“ auf der Karte (Ziel ~1.280 MB statt 250–450), dmon rxpci und Watt,
„no room, new textures wait“ gegen „room“, playbench.

**Geleakter Spiel-Quellcode:** wird nicht benutzt (Moritz hat am 2026-12-01 zugestimmt: „Rockstars Zeug wollen wa
nicht nutzen“). Lokale PRs und Forks sind Projektcode und bleiben Quelle.

## 6f. Nacht 2026-12-02: R26b gespielt, R27/R27b, Autobench (Moritz schlief, Autobench erlaubt)

Alle Zahlen und der Verlauf: `E:/gta6/moritz-local/r16/nachtprotokoll-r27.md`. Kurzfassung:

- **R26b (VRAM-Reserve) war schlechter:** 119 ms im Spiel, Texturen verhungern („no room“ 106 von 122 Proben, weiße
  Pflanzen), nur 410 MB Fenster im VRAM. Mit `CARD_WINDOWS_LATE=1` (R26) lag wieder kein Fenster auf der Karte.
  `AMBIENT_SPECULAR=1` kostete ~8 ms. **Alle Experimente R25c–R26b sind aus dem Profil.** Der Reserve-Code bleibt
  drin, ohne Schalter aus.
- **Abbruch um 23:47 war kein Absturz:** Windows spielte ein Update der Claude-App ein; das aus der App gestartete
  Spiel hing als Kindprozess daran. Seitdem: Spiel für Moritz über `explorer.exe` starten (Memory).
- **Die zwei nicht übersetzbaren Shader** (seit spätestens R21 in jedem Log): `CS_TemporalResolve2_Opaque_
  FrameStatistics_357e0818` und `CS_TemporalResolve1_Alpha_68979fba`. Sie standen in `VICTORY_WAVE_FOLDED_SKIP`
  (`play.rs`, „ungefaltet übersetzen“); diese Form wird auf der RTX 2080 SUPER abgelehnt, die Durchgänge fielen weg.
  **R27b** nimmt sie aus der Liste: sie übersetzen gefaltet und laufen. F2-Zeile „DRAWS SKIPPED“ von ~100 auf 1.
  Kosten ~2–4 ms. Draußen kein Bildunterschied; **Licht im Haus nicht geprüft** (die Bench-Route geht nicht hinein).
- **Autobench (Open World, 720p, ~138 s je Lauf), Median-Bildzeit:** R27 Basis 86,3–90,8 (Mittel 88,4, 12 fps);
  `RT_SKIP_DEAD=0` 88,6/91,6; `=safe` 83,4/89,5; `ADVISOR=0` 90,0/88,1; R27b 91,5–93,8 (Mittel 92,5, 11 fps);
  `TEXSPK_PASS_MS=16` 88,0/91,0; `MAX_ANISO=4` 86,5/92,1. Referenz R23 in 540p: 84,9. **Kein Schalter bewegt
  die Bildzeit über das Rauschen (±3 ms) hinaus.** Der Grundstand ist seit R23 nicht langsamer geworden; die
  97–119 ms aus Moritz' Abend-Sitzungen kamen aus anderen Szenen und aus den Experimenten.
- K (weiße Wieder-Uploads) streut im Autobench von Lauf zu Lauf um den Faktor 5: für kleine Effekte unbrauchbar.

- **Fenster im VRAM sind in der Bench-Szene nicht der Hebel** (Ketten N8, N12, N13): 0 MB, 650 MB beliebige und
  ~900 MB der meistgelesenen Fenster ergeben dieselbe Bildzeit (91,2 / 91,7 / 89,6 ms bei ±3 ms Rauschen). Die
  Deutung „die Karte wartet auf den Bus wegen der Fenster“ ist damit nicht bestätigt.
- **`VICTORY_CARD_WINDOWS_LATE=1` wirkt nur mit `VICTORY_WINDOW_GROW=0`** (`shadow.rs`, `card_late_windows`: kehrt
  bei `grow()` sofort um; `grow()` ist ohne Schalter an). Ohne `GROW=0` nimmt LATE alle Fenster von der Karte.
  Spät verschobene Fenster zählt die Zeile „card memory by owner“ unter „card copies of title memory“.
- **Frame Generation 2x** (MFG Unlocker, `moritz-start-r27fg.cmd`): 6 Läufe, 22–24 angezeigte fps bei 11–12 echten,
  echte Bildzeit 80–86 ms (Mittel 84,1), kein Absturz. Mit `MIP_SKIP=2` dazu: 1 von 2 Läufen abgestürzt (das
  Spiel selbst, Ursache unbekannt).
- **Achtung bei Ketten:** `powershell -File … -Set 'A=1','B=2'` kommt als EIN Text an, kein Schalter gilt. Mehrere
  Schalter nur über `powershell -Command "& ./moritz-openworld.ps1 … -Set 'A=1','B=2'"` (siehe `kette-r27-n10.sh`).

**Aktuell:** `victory.exe` = R27b (`victory-r27b.exe`), Profil `moritz-start-r27.cmd` (12 DirectStorage-Worker
auf −1, `MIP_SKIP=1` ab 512 px, sonst Standard). Erster Schritt für Moritz: im Haus mit Ö Screenshots an denselben
Stellen wie am Abend (Küche, Schlafzimmer, Wohnzimmer) und sagen, ob das Licht ruhiger ist.

## 6g. Tag 2026-12-02: wo die Zeit wirklich hingeht, R28 (kleine Umbauten), R29 (Konstanten-Tabellen, libopus, AVX2)

Verlauf mit allen Zahlen: `E:/gta6/moritz-local/r16/nachtprotokoll-r27.md` (Einträge ab „Tag 2026-12-02“).
Moritz' Auftrag: „geh powermäßig an die CPU-Zeiten“, später „mach den echten Hebel, recode den Shader-Translator“,
„alles zusammen bauen, was sich nicht überschneidet“, „bulletproof“.

**Diagnose (gemessen, Open-World-Autobench, R27b, 720p Series S, Bild 89–96 ms):**
- **CPU ist wirklich voll:** zyklengenau 0,55 von 12 logischen Kernen frei. Prozess 9,8 Kerne ≈ 880 ms pro Bild:
  Threads des Spiels 3,9 (Audio-Thread allein ~0,9), `victory-list` (8 Übersetzer) 2,8, Helfer 0,5, Submit 0,5,
  DirectStorage 0,5, Relay 0,3, Rest ~1,1. Es fehlt nicht an Verteilung auf Threads, die Arbeit pro Bild ist zu viel.
- **Karte ~71 ms pro Bild** (Kartenmesser der Diag-Exe) bei ~120 W: ~30 ms Geometrie-Stufe der Mesh-Draws
  (`MESH_TEST=scissor`: Pixel kosten nur ~2 ms), ~33 ms fester Sockel aus ~125 Listen (fast nur Compute),
  ~6 ms unsere Abgleich-Listen. Formel über 194 s: 29,7 ms + 5,4 µs × indirekte Ausführungen (r = 0,93).
  Die ~1100 Wartepunkte kosten ~2 ms (`BARRIER_TEST=both`, Bild dabei weiß).
- **Beide Mauern stehen dicht hintereinander.** Deshalb bewegt kein einzelner Schalter die Bildzeit. Ab jetzt:
  CPU-Arbeit an CPU/Bild und Übersetzungs-ms messen, Karten-Arbeit an Kartenzeit/Bild (`lauf-werte.py`).
- Fenster von Titelspeicher auf der Karte: ~1 ms Kartenzeit je 100 MB (0 MB: 77,9; Standard ~940 MB: 71,2;
  1621 MB mit `CARD_WINDOWS_RESERVE_MB=2000` + `_MB=2800` + `_PERCENT=97`: 64,0, kostet 700 MB Texturen).
  `_PERCENT=97` ohne Reserve macht die Karte drastisch langsamer (93–96 ms). Lohnt erst, wenn die CPU nicht deckelt.
- RTX 2080 SUPER hat kein Resizable BAR (BAR1 256 MiB). RAM läuft mit 2133 MHz (Riegel können 2666/3600;
  BIOS ist Moritz' Sache). Chrome-Fernsteuerung kostet ~0,6 Kerne, solange verbunden.
- Vollständige Kostenliste pro Bild: Protokoll, Eintrag „14:00 Kostenliste“.

**Ohne Wirkung gemessen (Diag-Exe, je 1 Lauf, Kontroll-Streuung 88,8–96,2 ms):** `THREADS_BY_CORES`,
`SHAPE_CACHE`, `ROOT_SAME`, `SHARED_TABLES`, `D3D12_BACKGROUND=0`; `THIN_THREADS=4` ist schlechter (105,6 ms).

**R28 = Umbau 1–4 (Code auf Zweig `r26`, geprüft, NICHT schneller):**
1. `shadow::lookup_buffer` merkt sich auch Fehltreffer (`MISSED`, `VICTORY_QUICK_MISS`), Merk-Tabelle 4096.
2. Fenster-Suche mit Thread-Gedächtnis (`WINDOWS_FOUND`, `VICTORY_QUICK_WINDOW`, Zähler `LOOSE_CHANGED`).
3. Zähler je Megabyte Titelspeicher (`BUFFER_REGIONS`, `buffers_stamp`) statt eines Zählers für alles.
4. Puffer-Views per Adresse bleiben über Aufnahmen hinweg (`ListViews::carry_over`, `VICTORY_LIST_VIEWS_KEEP`).
Dazu Logzeilen „title buffers by address …“ und „views made once for a recording …“. Wirkung laut Zählern: Suchen
unter dem Lock 44.000–53.000 → 24.000–36.000 pro Bild, gebaute Views ~30.000 → 20.000–27.000. Bildzeit und
Übersetzungs-ms bleiben in der Streuung (R28c 91,8 ms / 501 ms gegen Kontrollen 88,8–93,4 / 479–518).
Prüfkette grün: clippy beide Varianten, victory-gpu 1306 Tests, victory 123, Release-Build
(`moritz-local/r16/exe/victory-r28-umbau1-4.exe`, SHA-256 `a73c0d7f…a23ad9a9`). Nicht im Spielordner.

**R29 (in Arbeit, noch nicht gemessen):**
- **Konstanten-Tabellen an zwei Stellen lesen**, `VICTORY_TABLE_CBV_SPLIT=1` (Standard aus, im Shader-Cache-
  Schlüssel). Übersetzer: Host-Wort `USER_TABLE_CBV`, Constant-Buffer-Handles aus Tabellen bekommen diesen Abstand
  auf den Heap-Index (`emit/lower.rs`: `handle`, `table_constant_index`). Laufzeit (`draw.rs`): `State::splits`
  entscheidet pro Draw; dann Konstanten in einen kleinen frischen Lauf (`split_constants`), alles andere über
  den Weg der Tabellen ohne Konstanten. Jeder andere Fall: Tabelle ganz frisch wie bisher, Wort 0. Plan und
  Begründung: Protokoll, Einträge „12:32“ und „13:52“. Der geänderte Übersetzer übersetzt alle Shader einmal neu,
  auch ohne Schalter.
- **libopus** für die Opus-Streams des Spiels, `VICTORY_OPUS_NATIVE=1` (Standard aus). Crate `opus 0.4.0` →
  `opusic-sys` baut libopus mit CMake: **der Build braucht CMake im PATH und `CMAKE_POLICY_VERSION_MINIMUM=3.5`**
  (`pip install --user cmake`; siehe `moritz-local/r16/build-r29x.cmd`).
- **AVX2:** Build mit `RUSTFLAGS=-C target-cpu=x86-64-v3` (nur lokal sinnvoll), Zielordner `target-v3`.

**Regeln, neu von Moritz (2026-12-02):** Downloads von außen sind erlaubt, auch von GitHub; unsere eigenen Repos
nie über das Netz anfassen. Jeder Testlauf macht alle 10 s ein Bild (`laeufer2.sh`); Läufe, die das Bild
absichtlich zerstören, vorher ansagen. Werkzeuge und Fallstricke: Memory `bench-tools-and-pitfalls`.

**Aktuell (Stand 14:40):** `victory.exe` im Spielordner ist unverändert **R27b**. Nichts von heute ist committet.

### Stand der Prüfung R24b

- clippy `--workspace --all-targets -D warnings`: grün, mit und ohne `--all-features`.
- Lib-Tests `victory-gpu`: **1.304 grün, 0 rot**, 76 ignoriert. Bekannt wackelig (hier grün):
  `host::refresh_tests::only_what_differs_goes_up`.
- Release-Build ist fertig: `victory.exe` = `victory-r24b.exe`, SHA-256
  `ce8e8f800e1560a427096d969b836366399cef8e7d8bec5dee6506fb4d20395e`.
- **Nicht gespielt, nicht gemessen, kein Screenshot-Bogen.** Shader-PRs #4683/#4680 und `RT_SKIP_DEAD` sind die
  größten Risiken für Bildfehler.

---

## 6h. Abend 2026-12-02: warum R29 nichts brachte, schnelle Tests, die Kette des Submit-Threads

Alle Zahlen und Läufe stehen in `E:\gta6\moritz-local\r16\nachtprotokoll-r27.md` (Einträge 16:00 bis 18:45).
Nichts davon ist committet; `victory.exe` im Spielordner ist weiter R27b.

**Tests dauern jetzt 7 min statt über 1 h.**
- Ursache der langen Läufe: `play::clear_stale_shaders` löscht beim Start den Shader-Cache, sobald die Exe eine
  andere Übersetzer-Kennung hat als `cache\translator.txt`. Die Kennung (victory-gpu/build.rs) hasht
  `victory-shader/src`, `shader_cache.rs`, `Cargo.lock` und `rust-toolchain.toml`. Alte und neue Exen im Wechsel
  haben den Cache jedes Mal gelöscht.
- Abhilfe: eigener Cache-Ordner je Kennung über `VICTORY_CACHE_DIR` (Umgebungsvariable **und** `--set`), ohne
  Pipeline-Buch (`known-*.bin`), dann lädt das Programm nicht vor. `laeufer2.sh` setzt das je Exe-Ordner aus
  `cache-zuordnung.txt`. Ordner: `moritz-local\cache-t3-ohne-buch` (neue Kennung), `cache-alt-ohne-buch` (R27b).
- Schnell-Build ohne LTO: `build-schnell.cmd` (~5 min, Ziel `target-fast`, Exe `gta6\diag-schnell\`). Nur für
  Zähler und Bildtests. Neue Exe am selben Pfad: Marken `warmed\<blake3[:16]>` und
  `moritz-preloaded\r27-<SHA256[:16]>` von Hand setzen, sonst lädt sie vor.
- `build-pause.ps1` friert Builds jetzt auch in den ersten 150 s nach dem Spielstart ein (Menü-Eingaben).

**R29-Split (`VICTORY_TABLE_CBV_SPLIT=1`): Bild richtig, kein Gewinn.**
- Grund gemessen (`split_refused`, Zähler in der Zeile „tables with constant buffers per frame"): ~19.000 von
  ~27.000 Tabellen je Bild liegen hinter den gespiegelten Slots („view heap capped at 1000000 (606783 title +
  393216 dynamic slots)"). Davon ~9.600 nur aus Konstanten, ~12.500 mit Ansichten + Konstanten.
- `VICTORY_TABLE_CBV_SPLIT_PAST=1` (diese Tabellen als zwei Läufe, der Rest nach Inhalt geteilt): Bild richtig,
  aber langsamer (Übersetzung 634 statt 575 ms): nur ein Drittel kehrt im Inhalt wieder. Standard aus.
- `VICTORY_TABLE_CBV_SPLIT_FORCE` (Prüfungen übergehen) ist nur ein Testschalter; die übergehbaren Gründe kommen
  praktisch nicht vor.
- Profil (`VICTORY_CALL_STATS=1`, Diag-Exe): Tabellen-Binden 360 von ~600 ms; davon direkte Einträge 120,
  Kopieren gemachter Ansichten 89 + 38, **Konstanten nur 10**. `table_entry` merkt sich Einträge jetzt an festen
  Plätzen statt in einer linear durchsuchten Liste: gleiche Bedeutung, kein messbarer Gewinn.

**Berichtigt 19:35:** „Zurückkopieren" läuft mit `VICTORY_RELAY=2` in einem eigenen Thread neben dem
Submit-Thread; seriell ist nur das Vorbereiten. Direkt gemessen (Log, je Bild): 10,5 Aufträge Rückstau am
Submit-Thread, der Titel wartet 11,6 ms am Present, die Karte hat 17,1 ms nichts von uns (83 % beschäftigt).
Der Submit-Thread (67,9 ms Arbeit je Bild) ist der Flaschenhals in der Mitte, nicht die Karte.

**Die Bildzeit ist die Kette des Submit-Threads.**
- Bildzeile: Bild 91,8 = Vorbereiten 56,6 + Warten auf Karte 2,8 + Zurückkopieren 32,6 (Kontrolle, R29x).
  Vorbereiten ist serielle Arbeit (~31 ms davon Kopieren von ~90 MB je Bild mit ~3 GB/s, 8 ms Schreibwache);
  Zurückkopieren ist vor allem Warten auf die Karte.
- Mit schnellerer Karte fällt das Zurückkopieren, dann begrenzen Titel + Übersetzung bei ~87 ms. Drei Ketten
  liegen bei 80–92 ms; deshalb hat keine Einzeländerung die Bildzeit bewegt.
- `kette.py <Tag>…` zeigt diese Zerlegung je Lauf (Logs rotieren nach 10 Läufen: gleich auswerten).

**Karte: gekürzte Fenster und etwas mehr Platz.**
- `VICTORY_WINDOW_ROOT_KB=2048` (Fenster ohne Länge enden 2 MiB hinter der höchsten Anfrage): ~450 MB weniger
  Fenster im PC-RAM, Bild in Ordnung, Karte ~−1 ms.
- dazu `VICTORY_CARD_WINDOWS_MB=1400` + `VICTORY_CARD_WINDOWS_PERCENT=93` (ohne Reserve): Karte 65,0 statt 73,5 ms,
  Texturen −256 MB, K nicht schlechter, Bild 89,9 statt 94,7. **Nicht bestätigt:** die Wiederholung (19:00) hatte
  Karte 78,7 ms bei fast gleichem Speicherbild. Die Kartenzeit streut zwischen Läufen um ±7 ms: je Einstellung
  drei Läufe, bevor etwas ins Profil kommt.
- Mit Reserve 1500 (`_MB=1800`, `_PERCENT=97`): Karte 67,4, aber Texturen −512 MB und K 1.128 statt 706: nicht nehmen.

**Offen:** W2/S2-Schalterläufe (Schreibwache, Submit-Pfad) auf R29x; `karte-93` bestätigen; danach volle Prüfkette
(clippy war mit dem Stand von 18:26 in beiden Varianten sauber), Release-Build, Profil `moritz-start-r29`, Commit.
Moritz' RAM läuft mit 2133 MHz (XMP aus): bei ~3 GB/s Kopiertempo vermutlich der billigste Hebel, seine Sache.

## 6i. Nacht 2026-12-02/03: alles auf einmal, Weglassen, die Fork „Notus-Hydra". R29c gebaut, kein fps-Gewinn

Zahlen und Läufe: `nachtprotokoll-r27.md`, Einträge 19:35 bis 03:55. **Ergebnis der Nacht: nichts davon macht das
Spiel auf diesem Rechner schneller.** `victory.exe` im Spielordner bleibt R27b.

- **Die Wand ist die CPU-Arbeit je Bild.** Prozess-CPU je Bild geteilt durch Bildzeit ergibt in jedem Lauf 9,5 bis
  10,5 belegte logische Kerne von 12. Prioritäten (`VICTORY_SUBMIT_PRIORITY=2`, `VICTORY_HELPER_PRIORITY=2`) nehmen
  das Warten des Titels am Present von 11–15 auf 3 ms, die Bildzeit bleibt bei ~89–93 ms.
- **Schalterläufe ohne Wirkung:** `COPY_BESIDE`, `STORE_BESIDE`, `GUARD_HOT=50`, `WATCH_FAST_JOURNAL`, `DUE_INDEX`,
  `SETTLE_UNLOCKED`, `ALIAS_DIRECT`, `PLACED_FILLS`, `WAIT_SPIN=500`, `WIDE_THREADS=6`, `LIST_PRIORITY=-1`,
  `THIN_THREADS=6`; Kartenplatz 93 % zweigipflig (65 oder 78 ms Kartenzeit).
- **Bündel b1** (21 Schalter auf einmal, mit `GPU_DETILE` und `PORT_CBV`): 91,0 ms gegen 91,0 Kontrolle.
  `PORT_CBV` greift bei 0 von 19.172 Tabellen, `GPU_DETILE` spart 0,02 ms.
- **Weglassen von Durchgängen** (`VICTORY_LEAVE_OUT_NAMES`, neu): ohne „Shadow" fallen ~158 von ~6.500 Draws je
  Bild weg, kein Gewinn. Obergrenze der Idee: ganz ohne Geometrie (`VICTORY_MESH_TEST=skip`) 70 ms = 14 fps.
- **Fork „Notus-Hydra-NVIDIA"** (von Moritz geschickt, entpackt in `moritz-local\notus-hydra`, älterer Stand mit
  Tuning-Vorgaben): ihre bei uns vorhandenen Schalter (`SHADER_OPT=511`, `UNIFORM_LOADS=1`, `CARD_STEPS_JOIN=256`,
  `LARGE_TEXTURE_FIRST=1`, `CARD_METER=0`, Gleitkomma-Formen über `HOST_RDNA=1` + `RDNA_FLOAT=7`) gleich der
  Kontrolle; ihre 8-GB-Budgets mit `MIP_SKIP=2` auf R27b dreimal gegen drei Kontrollen: 95,2 gegen 96,6 ms, kein
  Unterschied. Nicht nachgebaut: `HOST_FLOAT`-Rest, `CARD_STEPS_ASIDE`, `QUEUE_SNAPSHOT`, `MAX_TEXTURE_DIM` u. a.
- **R29c** (dieser Commit): Umbau 1–4, Tabellen-Split mit Gründen (`split_refused`), `_PAST`, `_FORCE`, fester
  Platz für gemerkte Tabelleneinträge, `VICTORY_LEAVE_OUT_NAMES`, libopus (`VICTORY_OPUS_NATIVE`), alles aus bis auf
  die Umbauten ohne Schalter. Release-Exe mit AVX2: `moritz-local\r16\exe\victory-r29c-avx2.exe` und
  `gta6\victory-r29c.exe`. Sie hat eine neue Übersetzer-Kennung: ihr erster Start baut den Shader-Cache neu.
- Werkzeuge der Nacht (lokal, `moritz-local\r16`): `kette.py`, `zaehlung.py` + `shader-namen.json`,
  `buendel-*.txt`, `cache-zuordnung.txt`, `build-schnell.cmd`.
- **Einschätzung:** 20–30 fps sind mit dem i5-10400F über Code nicht erreichbar; realistisch bleiben Frame
  Generation (Profil `r27fg`), XMP im BIOS (RAM läuft mit 2133 MHz) oder eine CPU mit mehr Kernen.

## 6j. 2026-12-03, Vormittag: Abschluss der fps-Arbeit, neuer lokaler Fork VIctory-NVIDIA-M

**Moritz hat die fps-Arbeit beendet.** Zusammenfassung von allem: `docs/moritz/ABSCHLUSS-2026-12-03.md`. Alle
Läufe: `docs/moritz/nachtprotokoll-r27.md` (Einträge bis 2026-12-03 mittags).

- Windows-Update mit Neustart um 04:30; alles war um 04:25 committet. Die Basis ist danach unverändert.
- **Moritz' echtes Spiel:** `victory.exe` R27b (Release) mit vollem Cache: 85,6 bis 92,3 ms Median in elf Läufen
  (Mittel ~89,5, 12 fps), p95 93 bis 105 ms, längstes Bild 150 bis 166 ms. Die Diagnose-Exen auf einem Cache ohne
  Pipeline-Buch sind 6 bis 8 % langsamer und unruhiger: nur Release gegen Release mit vollem Cache vergleichen.
- **Sein Standard-Cache** war durch meine Läufe mit anderen Übersetzer-Kennungen ohne fertige Pipelines; am
  2026-12-03 07:08 bis 07:54 mit `tools/moritz/r16/vorladen-r27b.ps1` neu vorgeladen. Ein ganzes Vorladen dauert
  46 bis 50 Minuten (10 Minuten Hilfsprozesse, dann 8.882 Pipelines in die Bibliothek; nicht abbrechen).
- **R29c-Release mit `VICTORY_OPUS_NATIVE=1`** (eigener Cache `E:/gta6/moritz-local/cache-r29c`, Exe in
  `E:/gta6/gta6/rel-r29c`) gegen R27b, dreimal im Wechsel: 90,4 gegen 90,8 ms. Kein Unterschied.
- **Prioritäten + `SETTLE_UNLOCKED` + `ALIAS_DIRECT`** auf R27b-Release: 88,5 gegen 88,0 ms. Kein Unterschied.
- Ruckler: die Häufung an den 5-Sekunden-Statistikzeilen war ein Trugschluss (dort ist das längste Bild nicht
  länger). Auswertung je Lauf: `tools/moritz/r16/ruckler.py`.
- Hintergrundprogramme (FxSound, Windows-Audio, NZXT CAM, iCUE, SteelSeries) brauchen während eines Laufs 0,6 bis
  0,7 logische Kerne. Empfehlung an Moritz, sie beim Spielen zu schließen; nicht mit und ohne gemessen.
- **Neuer lokaler Fork `E:/gta6/VIctory-NVIDIA-M`** (auf Moritz' Wort angelegt, nur lokal): Kopie dieses Repos mit
  allen Zweigen; `main` dort = R29c plus die Unterlagen in `docs/moritz` und die Werkzeuge in `tools/moritz`
  (Protokolle, Messwerte, Lauf- und Auswerteskripte, Start- und Testskripte aus dem Spielordner). Keine Bilder,
  keine Logs, nichts aus dem Spiel. Das ursprüngliche Repo `E:/gta6/VIctory-NVIDIA` bleibt unverändert bestehen.

## 7. Was als Nächstes zu tun ist (Reihenfolge)

**Vorher immer Moritz fragen, ob ein Test laufen darf.**

0. **R25c anspielen lassen** (Profil `moritz-start-r25c.cmd`; Moritz will Spielsitzungen statt Benchmarks; dmon daneben, der Pipeline-Zeitmesser ist erledigt, Abschnitt 6c) und nach Shading, Mips im Menü/Ladebildschirm,
   Gesichtern und Audio fragen. Danach, **mit Moritz' Okay**, die Messläufe für fps:
   - `VICTORY_CARD_METER=1` + `VICTORY_CARD_METER_PIPELINES=1` (Top-48-Pipelines nach GPU-Zeit, lief noch nie);
   - `nvidia-smi dmon -s pucvt` neben einem Lauf (Bus);
   - Screenshot-Bogen R25 gegen R23c.
   Ohne diese Zahlen sind 20–30 fps nicht planbar: die Karte braucht ~73 ms für ein 720p-Bild, und niemand weiß,
   welche Pipelines die Zeit fressen.
1. **(erledigt, Ergebnis in Abschnitt 6)** R24b anspielen lassen.
   - Moritz spielt, danach Log mit `playbench.py` gegen R23c vergleichen (R23c: 13 fps, Median-Bildzeit ~80 ms,
     verdrängt 5.000/min).
   - Auf Spiegelungen achten (`RT_SKIP_DEAD`) und auf neue Muster oder Farben (Shader-PRs).
   - Bei Bildfehlern einzeln zurücknehmen: `--set VICTORY_RT_SKIP_DEAD=0`, `--set VICTORY_SHADER_SINK=0`,
     `--set VICTORY_GUARDED_UNIFORM=0`.
2. **(in R25 anders gelöst: `VICTORY_MIP_FULL_PEOPLE` über das Vertex-Layout, Abschnitt 6a; die Hash-Suche unten nur noch, falls Gesichter trotzdem unscharf sind)** Menschen-Shader finden → `VICTORY_MIP_FULL_SHADERS` füllen:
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
