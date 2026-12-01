# Handoff: VIctory-NVIDIA auf 8 GB, Stand nach Runde 23c (2026-12-01)

> **Seit R24b gilt `HANDOFF.md` im Repo-Wurzelordner als Einstieg** (Stand, Regeln, To-dos). Dieses Dokument ist das
> Nachschlagewerk für die Runden davor.
>
> **Neuer Chat? Hier anfangen.** Zuerst **Abschnitt 0** (Stand, R24, R25, To-dos), dann den Rest und
> `E:\gta6\moritz-build\BUILD-INFO.md` (oberster Eintrag). Worktrees: `E:\gta6\r22` (Branch `r22` = R23c, gepusht),
> `E:\gta6\r24` (Branch `r24`, R24 in Arbeit). Abschnitt 9 ist der ältere Plan; was gilt, steht in Abschnitt 0.

Dieses Dokument ersetzt als Einstieg alle älteren Notizen. Die Runden im Detail stehen in
`docs/moritz-low-vram-handoff.md`, Build-Hashes in `E:\gta6\moritz-build\BUILD-INFO.md`.

**Die zwei Ziele, gleichzeitig, aber fps wiegen mehr:**

1. **20 fps stabil** in der offenen Welt, ohne Frame Generation. Danach FG 2x mit etwa 40 gezeigten fps.
2. **Grafikfehler weg**, parallel dazu: weiße oder graue Texturen und Gesichter, Low-Poly, spätes Laden.

**Zusammenhang:** Die Karte ist voll, also werden Texturen ständig verdrängt und neu geladen (R17: ~9.000
pro Minute). Das kostet CPU (Hashing, Kopieren, Prüfen) und Bus-Bandbreite, und genau die fehlt dem
Submit-Thread. Weniger Verdrängen bringt deshalb beides. Der größere Teil der Bildzeit liegt aber in der
Puffer-Verwaltung: R18 lief ganz ohne Eviction und kam in schweren Minuten trotzdem nur auf 10,5–12,7 fps.
20 fps brauchen also vor allem CPU-Arbeit (Abschnitt 9, Ziel B). Bevorzugt werden Fixes, die beides treffen.

**Gemessen wird nur noch mit dem Open-World-Test** (`bench-nach-prolog`, siehe Abschnitt 5). Kein
Zellen-Test, kein Prolog-Autotest, keine anderen Szenen.

---

## 0. Stand nach R23c und was als Nächstes kommt (R24, R25, To-dos)

> Das ist der wichtigste Abschnitt für den nächsten Chat. Erst lesen, dann Abschnitt 1–11 als Nachschlagewerk.

### 0.1 Wo wir stehen (2026-12-01 abends)

| Was | Stand |
|---|---|
| Spiel-Exe | `E:\gta6\gta6\victory.exe` = **R23c** (Kopie `victory-r23c.exe`), Vorgänger `victory-r23.exe`, `victory-r22.exe` |
| Code R23c | Worktree `E:\gta6\r22`, Branch `r22`: R22 + `d3d24ce34` (ASK_WIDE) + `e02fc820a` (MIP_SKIP) + diese Doku. Gepusht nach `origin/main` und `origin/moritz-low-vram`. |
| Code R24 | Worktree `E:\gta6\r24`, Branch `r24` (von R23 **ohne** MIP_SKIP), 8 Merges, **ungebaut, clippy nicht fertig** (Abschnitt 0.3) |
| Startprofil für Moritz | `moritz-start-r23c.cmd`: Series S **720p** (DLSS Quality = Maximum der Series S), kein FG, kein Limit, `THIN_THREADS=8`, `KEEP_SHOWN=2`, **`VICTORY_MIP_SKIP=2`** |
| Andere Profile | `moritz-start-performance` (540p, R22-Schalter, ohne MIP_SKIP), `moritz-start-framegen`, `moritz-start-fg10.ps1` (FG 2x + 10 echte fps über `VICTORY_FRAME_PACE=100`) |
| fps | Autotest 540p: 12 fps, Median-Bildzeit 82–88 ms. Spiel-Logs: R23 12 fps (79,6 ms), R23c 720p+MIP_SKIP=1 13 fps (80,6 ms, Menüminuten schönen den Median). Moritz: 720p+MIP_SKIP **fühlt sich klar flüssiger an**, kein sichtbarer Unterschied. |

**Moritz' Wünsche (Stand R23c):**
- 720p Series S bleibt die Basis: Im Spiel brachte 540p → 720p **+1,2 fps** statt weniger. Die Karte ist also nicht pixelgebunden.
- Texturen: **Menschen (Peds, Gesichter) volle Auflösung**, alles andere (Pflanzen, Straßen, Gebäude …) so niedrig, wie es fps bringt.
- Stabilität zählt so viel wie der Schnitt. 12–13 fps sind okay, wenn sie stabil sind; Einbrüche auf 2–6 fps nicht.
- Keine Perf-Tests ohne sein Okay (2026-12-01 19:37: „hör auf mit den Tests“). Vor jedem Autotest fragen.
- Nach R25 ein komplettes Handoff, mit dem ein neuer Chat ohne Vorwissen weitermachen kann.

### 0.2 R23 und R23c: Ergebnisse

**R23-Schaltertests** (Autotest 540p, je 3 Läufe, Basis 12/12/12 fps, 87,7/85,8/85,0 ms, p95 ~143 ms):

| Schalter | fps | Bildzeit ms | p95 ms | Urteil |
|---|---|---|---|---|
| `ASK_WIDE=1` (eigener Code, Write-Watch auf Helfer verteilt) | 12/12/12 | 85,0/85,5/84,7 | 140–147 | gleich, bleibt aus |
| `SEND_FREE_FIRST=1` | 12/12/12 | 84,4/84,0/83,5 | 135–147 | ~2 ms, im Rauschen; einzeln sauber; aus |
| `WIDE_THREADS=6` | 12/12/12 | 87,5/83,0/84,3 | 136–144 | Streuung, aus |
| `ASK_FIRST=1` | 12/12/12 | 84,9/87,1/84,6 | 140–144 | aus |
| `CARD_STEPS_LEARN=1` + `LATE_FILLS=1` | 12/12/12 | 89,4/87,6/86,4 | **102–109** | scheinbar stabiler, **aber in Kombination Grafikfehler**, aus |
| `SWEEP_AHEAD=1` | 12/–/12 | 83,6/86,3 | 139–141 | Lauf 2 kam nie zur Messung (Absturz/Hänger), aus |
| `PRESENT_ASIDE=1` + `PACE=auto` | 10/10/10 | 100,1 | 106–108 | auf 10 fps gedeckelt, aus |
| `FRAME_PACE=auto` + `PACE_AT_PRESENT=1` | 12/12/11 | 83,7/83,0/86,8 | 113–133 | etwas ruhiger, nicht weiter getestet |

**Grafikfehler-Fund:** `SEND_FREE_FIRST` + `CARD_STEPS_LEARN` + `LATE_FILLS` zusammen → fast schwarze Bilder, schwarzer
Himmel, Magenta-/Blaustich (Kontaktbogen lokal `moritz-local\shots\r23-kombi-bogen.jpg`). Jeder Schalter einzeln war sauber
(`r23-einzeln-bogen.jpg`); `CARD_STEPS_LEARN` allein 10 fps. **Lehre:** Besseres p95 kann heißen, dass Arbeit ausfällt. Jeder
Gewinner bekommt einen Screenshot-Bogen (`moritz-local\r16\shots-during.ps1`), bevor er ins Profil kommt.

**R23c: `VICTORY_MIP_SKIP=<n>`** (Commit `e02fc820a`, `crates/victory-gpu/src/resource.rs`):
- Texturen, die der Titel befüllt (keine Render-Targets), 2D, mit mehreren Mip-Stufen und ab `VICTORY_MIP_SKIP_MIN`
  (512) Pixeln Kante kommen ohne ihre obersten n Stufen auf die Karte. n=1: −75 % Speicher je Textur, n=2: ~−94 %.
- Umsetzung: `skip_floor()` hebt in `base_level()` die erste Stufe an. Den Rest macht der vorhandene Weg für Kopien ab einer
  Stufe (`host.base`, `descriptor::host::from_base` verschiebt die Ansichten, `want_level` holt keine größeren Stufen zurück).
  Test `mip_skip_leaves_out_top_levels_of_large_textures_only`.
- Gespielt (Moritz, 23,6 min, 720p, MIP_SKIP=1): kein Absturz, kein sichtbarer Unterschied, fühlbar flüssiger; verdrängt
  5.000/min statt 6.100/min. Mit MIP_SKIP=2 ist nichts gemessen und kein Bildvergleich gemacht.
- Achtung: `VICTORY_SMALL_WHEN_FULL=1` (benutzt denselben Weg) stürzte früher ab (0x80070057, Abschnitt 11). Mit MIP_SKIP ist
  bisher kein Absturz gesehen; tritt einer auf, dort zuerst suchen.

**Handtest 2026-12-01 (Moritz)**, Notizen lokal `moritz-local\r16\handtest-r23.md`:
- Weiße Lichtpunkte im Haus (Staubpartikel ohne Textur), Licht/Schatten im Haus pulsieren leicht.
- Spiegelungen kaputt (Autos): Das Log meldet ~960 Raytracing-Durchgänge pro Bild, die absichtlich wegfallen („without the
  structure builder“).
- Zickzack-/Rautenmuster auf Wasser und Boden, in vielen Spiegelungen; Whirlpool kaputt → eher falsch gelesene Textur
  (Format, Swizzle, Adressierung) oder Kachelraster eines Lichtdurchgangs. Kein Geometriefehler.
- Hände/Handy 1,5–2 s weiß; Pflanzen 3–4 s weiß (mit FG). In der Minute der weißen Bäume wurde **nichts verdrängt**: Das
  war die Warteschlange der Erst-Uploads (der älteste fällige Slot ~20 Bilder alt), nicht Eviction.
- Beim schnellen Fahren: Ferntexturen und Autos mit wenigen Polygonen, 1–2 s bis scharf; schwarze Flecken im Boden;
  verdrängt bis 14.000/min, p95 285–410 ms. Fahren ist der schlimmste Fall.
- Boden anschauen: 16–17 fps. Minimum beim Spielen ~8 fps.
- FG 2x + Limit 10: sehr gleichmäßig (10 % = 10 fps), aber mehr weiße Pflanzen (FG braucht 1,5–2 GB).

### 0.3 R24: was gemacht ist und was fehlt

Worktree `E:\gta6\r24`, Branch `r24`, Basis R23 (ohne MIP_SKIP). Merges:

| Commit | Inhalt |
|---|---|
| `4bc305ec8` | upstream/main 5fabb46ea: neues F1-Menü und F3-Panel; Fork-Zeilen übernommen (`menu.rs`: ASPECT_RATIO, PROMPTS, SAMPLED_EVICT; `panel.rs`: 12 Zähler, `no_pipeline_all`, `memguard::put_off`, `retire`) |
| `ce3e991ba` | #4635 `VICTORY_PRESENT_PACE` (gleichmäßige Presents; greift nur ohne Streamline-Proxy, **prüfen, ob es mit DLSS überhaupt wirkt**) |
| `9ec8622db` | #4488 längste Spanne zuerst, verschachteltes `wide_each_scoped` |
| `350d31eb3` | #4639 DirectStorage-Worker-Priorität |
| `28bbb1969` | #4444 kleine Deskriptor-Kopien auf dem Stack |
| `c491999de` | #4757 Fills nach Bytes, Journal ohne tote Writes (beide Schalter im Spiel aus) |
| `1dddb16ee` | #4683 Shader-Reads sinken zum Block (`SHADER_SINK`), Cache-Schlüssel 54 |
| `e69415f4d` | #4680 `GUARDED_UNIFORM`, Cache-Schlüssel 55 |

Verworfen: #4817 (8-GB-Speicherabrechnung), #4837 (Sammel-PR mit sieben Standardänderungen), #4807 (braucht Compiler-Umbau).

**Noch zu tun für R24:**
1. `git cherry-pick e02fc820a` (MIP_SKIP) und die Doku-Commits aus `r22` nach `r24`.
2. `cargo clippy --workspace --all-targets --locked -- -D warnings` (lief, wurde abgebrochen, kein Ergebnis), dann mit
   `--all-features`. Fehler aus den Konfliktauflösungen erwartet (UI-Merge, #4635-Port, #4488, #4680).
3. Tests, Release-Build (`build-pause.ps1`, damit Messfenster frei bleiben).
4. **Preload-all** (~55 min, die Shader-PRs ändern den Übersetzer).
5. Mit Moritz' Okay: Autotest R24 gegen R23c im **720p-Profil** (`-Profile r23c`), dann `PRESENT_PACE` an/aus.
6. Screenshot-Bogen gegen Grafikfehler (Shader-PRs!).
7. Danach #4757-Schalter einzeln; Kandidaten: #4817 nur der Kern (`lookup_buffer` ohne Write-Lock), #4576 gegen ASK_WIDE,
   #4558, RAZDA FreshTable/TemplateTable (`State::tables` 6,5 %).

### 0.4 R25: der Plan (radikal, ohne neue Grafikfehler)

Grundlage: `E:\gta6\moritz-local\r16\denkarbeit-r25.md` (lokal). CPU (Submit-Thread ~62 ms) und GPU (~63 ms) sind
beide am Anschlag; Schalter-Feintuning brachte in R22/R23 höchstens 2–3 ms. Reihenfolge nach Moritz:

1. **Texturen nach Inhalt (Menschen voll, Rest runter).** Beim Upload weiß der Code nicht, was eine Textur zeigt.
   Plan:
   - Mit `VICTORY_CARD_METER_PIPELINES=1` (lief noch **nie**) und Screenshots die Pipelines finden, die Haut, Haare,
     Augen und Kleidung zeichnen (z. B. eine Pipeline nach der anderen über einen Debug-Schalter einfärben).
   - Neuer Schalter, z. B. `VICTORY_MIP_FULL_PIPELINES=<hash,…>`: Bindet ein Draw dieser Pipelines eine Textur, ruft der
     Draw-Pfad (`draw.rs`, `State::bind`/`prepare_for`) `resource::want_level(this, 0)` mit Ausnahme vom `skip_floor`
     auf. Die Kopie wird dann mit allen Stufen neu gemacht; den Mechanismus gibt es schon.
   - Alles andere: `MIP_SKIP=2`, Pflanzen ggf. 3 (gleiches Prinzip über Alpha-Test-Pipelines, also Pixel-Shader mit
     `discard`).
2. **Shader schneller.** Erst messen: `CARD_METER_PIPELINES=1` gibt die 48 teuersten Pipelines pro Bild. Dann die
   Top 5 im Übersetzer ansehen: Waterfall-Schleifen bei nicht-uniformem Deskriptor-Index, 64-Bit-Emulation, fehlende
   Wave-Ops, zu breite UAV-Barrieren. Dazu die Zickzack-Spiegelungen und den Whirlpool per Capture eingrenzen.
3. **Leere Refreshes.** 5.524 Refreshes pro Bild, davon 4.776 ohne Kopie, 19 ms auf dem Submit-Thread.
   `FLUSH_FAST_NOOP` brachte nichts, also kostet das Drumherum. Zuerst Zeit für leere und volle Refreshes getrennt
   zählen, dann die leeren gar nicht erst anlegen.
4. **Bus-Spur (Hypothese, ungeprüft):** 2,9 GB „Fenster“ auf Titelspeicher liegen im PC-RAM und werden über PCIe
   gelesen (Turing hat kein Resizable BAR). Test ohne Code: `nvidia-smi dmon -s pucvt` neben einem Lauf (rxpci, Leistung).
   Mit dem Platz, den MIP_SKIP frei macht, `VICTORY_CARD_WINDOWS_PERCENT` 85/90 einzeln testen.
5. **Upload-Schlange:** Laub und große Flächen in der Schlange vorziehen (weiße Pflanzen sind Erst-Uploads, keine
   Eviction).
6. **Native 1080p** (Series X + DLAA) erst messen, wenn MIP_SKIP Platz schafft: Series X ändert auch Details und VRAM.

**Testverfahren ab R25** (mit Moritz abgesprochen):
- Große Hebel (MIP_SKIP, Auflösung): 2 Läufe; Schalter-Feintuning (1–3 ms Effekt): 3 Läufe.
- Neues Skript geplant: **ein Spielstart pro Block, 3 Messfenster hintereinander** (je eigene Messmarke, 20 s Pause,
  gleiche Bewegung). Spart ~40 % Zeit. Fenster 1 = kalt, 2–3 = warm; immer gleiche Fensternummer vergleichen.
  Vorher einmal prüfen, dass Fenster 1 einem Einzellauf entspricht.
- Neben dem Median immer p99, das längste Bild und die Zahl der Bilder über 200 ms auswerten.
- Gewinner erst nach Screenshot-Bogen ins Profil.

### 0.5 To-do-Liste (in dieser Reihenfolge)

- [ ] R24 fertigstellen (0.3, Punkte 1–6), **Autotests nur mit Moritz' Okay**.
- [ ] Mehrfenster-Testskript bauen und gegen Einzellauf prüfen.
- [ ] R25.1: Pipelines der Menschen finden, `MIP_FULL_PIPELINES` bauen, Bildvergleich Gesicht nah mit MIP_SKIP 0/2.
- [ ] R25.2: `CARD_METER_PIPELINES=1`-Lauf, Top-5-Shader angehen; Zickzack/Whirlpool per Capture.
- [ ] R25.3: Leer-Refresh-Zähler, dann leere Refreshes vermeiden.
- [ ] R25.4: `nvidia-smi dmon`-Lauf (Bus), dann `CARD_WINDOWS_PERCENT` einzeln.
- [ ] R25.5: Upload-Schlange priorisieren (Laub zuerst).
- [ ] Danach: Handoff komplett neu schreiben (Moritz' Auftrag), neuer Chat übernimmt.
- [ ] Für Moritz, optional: RAM läuft mit 2133 MHz (2× Corsair 3600C18 + 2× G.Skill 2666C19). Im BIOS manuell
  DDR4-2666, CL19-19-19-43, 1,20 V (nicht XMP 3600). Nur ein Vorschlag, nie selbst ändern.
- [ ] Laufend: stündlicher PR-Scan (`pr-scan.ps1`), nur lesen.

---

## 1. Kurzstand

| Was | Stand |
|---|---|
| Code | Fork `moritz-eckhard-nickel/VIctory-NVIDIA`, Branches `moritz-low-vram` und `main` = R23c (Hash siehe BUILD-INFO) |
| Exe | `E:\gta6\gta6\victory.exe` = R23c, Kopie `victory-r23c.exe`; `victory-r23.exe`, `victory-r22.exe`; Vorgänger `victory-r21.exe`, `victory-r20.exe`, `victory-r19.exe`, `victory-r18b.exe`, `victory-r18.exe` (schlecht) |
| R19 | Open-World-Autotest (`moritz-openworld.ps1`, Abschnitt 5); upstream/main 7d93ee075 (35 Commits); #4341 Profiler (nur Diagnose-Build), #4376 Flacker-Zeile, #4644 (nur Schalter, Standard gleich), #1938 (14-fps-Lock mit FG/Reflex); Profil + `VICTORY_KEEP_SHOWN=2` (#4602) |
| Im Spiel getestet | R18 (2026-12-01, 00:45–00:57): schlechter als R17b (weiß, Low-Poly, Licht im Haus). R18b und R19 **nicht gespielt**, nur Autotest. Bei R19 auf kurz falsche Texturen achten (`KEEP_SHOWN=2` zeigt bis zu ~10 Bilder die alte Textur statt grau; aus mit `--set VICTORY_KEEP_SHOWN=1`). |
| R22 | Profil + `VICTORY_THIN_THREADS=8` (6 waren Standard): Median-Bildzeit 82,6–87,9 → 79,8–82,9 ms, 10 % 11/11/11. Code: #4774 Teil 1 sicher portiert (`VICTORY_FLUSH_FAST_NOOP=1`, aus, ohne Gewinn gemessen). `CARD_AWAKE=1` ohne Gewinn. |
| R23 / R23c | R23: ASK_WIDE (eigener Code) + 8 Schaltertests, kein Gewinn, Kombi mit Grafikfehlern (Abschnitt 0.2). R23c: `VICTORY_MIP_SKIP`, Profil `moritz-start-r23c` (720p, MIP_SKIP=2) |
| Letzte Messung offene Welt | Autotest R22 + `THIN_THREADS=8`: 12 / 12 / 12 fps, 10 % 11/11/11, p95 134–139 ms; R21: 11 / 12 / 12 fps, p95 116–139 ms; R20 12 (4 Läufe); R19 13 / 12 / 12; R18b 12,0 (Basis x16). Grauer Platzhalter mit `KEEP_SHOWN=2` −42 %. Karte 85–89 % belegt (R20: 94–97 %), Abschnitt 8.2a. |
| Engpass | **CPU und GPU fast gleichauf** (Abschnitt 8.2a): Submit-Thread ~60 ms + Rückkopieren 25–30 ms pro Bild, Karte 85–89 % belegt. 20 fps brauchen beide Seiten halbiert. |
| VRAM | Voll: 6,1 von 6,9 GB Budget im Spiel; etwa 10.000 gezeigte Texturen pro Minute werden verdrängt. |

---

## 2. Rechner und Rahmen

- RTX 2080 SUPER 8 GB (Turing, **keine DLSS-FG**; FG läuft über den MFG Unlocker), i5-10400F (6 Kerne),
  32 GB RAM, Windows 11, Biostar B560M-SILVER.
- **PCIe:** Seit 2026-11-30 abends Gen3 x16, vorher x4. Alle FPS-Zahlen davor sind nicht vergleichbar.
- Spiel: `E:\gta6\gta6\game_scarlett_master.exe`. Profil: Series S, DLSS Performance (Szene 540p,
  Ausgabe 1080p), Maus und Tastatur.
- Saves, Cache, Logs: `%LOCALAPPDATA%\victory` (Logs in `logs\`, Shader-Cache in `cache\`).
- Spielstand-Schnappschüsse: `E:\gta6\moritz-local\saves` (`bench-nach-prolog` = offene Welt).

---

## 3. Repos, Ordner, Werkzeuge

| Pfad | Was |
|---|---|
| `E:\gta6\VIctory-NVIDIA` | Haupt-Checkout. Remotes: `origin` = Fork, `upstream` = trustno1-coder (**Push gesperrt**: `DISABLED_NO_PUSH`) |
| `E:\gta6\r18` | Worktree, Branch `r18` = aktueller Stand (vorher `E:\gta6\r17-prs`) |
| `E:\gta6\moritz-local\target` | Cargo-Target für Release und Tests |
| `E:\gta6\moritz-local\target-check` | Cargo-Target für clippy, damit es die Release-Builds nicht blockiert |
| `E:\gta6\moritz-build` | `BUILD-INFO.md`, `MERGED-PRS.md`, `pr-scan.ps1` (+ `pr-scan-state.txt`), Skript-Originale |
| `E:\gta6\gta6` | Spielordner: `victory.exe`, Startskripte, Bench (`moritz-bench.ps1`), `inputs\` (Ergebnisse) |
| `E:\gta6\moritz-local\r16\` | Testlogs (`test-r18.log`), Notizen |

Hilfsagent: Der MCP-Server `moritz-opencode` ist global eingerichtet (DeepSeek `deepseek-flash`, Variante
`max`, über OpenCode auf `192.168.1.187`). Er ist für kleine, abgeschlossene Aufgaben gedacht, z. B.
Log-Parser, Regex, Tests und Zweitmeinungen. Regeln stehen in `%USERPROFILE%\.claude\CLAUDE.md`. Fällt er
aus, macht Claude die Aufgabe selbst.

---

## 4. Regeln (gelten immer)

1. **Nichts aus dem Spiel committen**: keine Bilder, Logs oder Bytes des Titels. Game-Maschinencode (z. B. der
   LOD-Patch #3817) bleibt nur lokal und wird nie gepusht.
2. Commit-Identität per `-c user.name=moritz-eckhard-nickel -c user.email=moritz-eckhard-nickel@users.noreply.github.com`.
3. In den Fork pushen ist immer erlaubt, auch `main`. **Nie** ins Upstream-Repo pushen, dort keine PRs, kein Force-Push.
4. Vor jedem Push `cargo clippy --workspace --all-targets --locked -- -D warnings`, mit und ohne `--all-features`.
5. **Während das Spiel läuft:** nichts nach `E:\gta6\gta6` kopieren, keinen Autotest oder Bench starten, kein
   cargo build oder test. Den Prozess des Spielers nicht beenden; nur nach der Ursache schauen.
6. Jede Version durchläuft die ganze Pipeline: Tests, Release-Build, Doku, Kopie nach `E:\gta6\gta6`, Fork-Push, Bericht.
7. Upstream-PR-Auswahl: kein Linux, Proton oder Wine, kein AMD oder FSR.
8. **Nie alle Puffer aus dem VRAM nehmen.** `VICTORY_CARD_ALL=0` + `CARD_BUFFERS=0` + `CARD_WINDOWS_MB=0` +
   `WC_BAR=0` zusammen brachten 4,5 fps und froren den ganzen PC ein (Neustart nötig). VRAM-Hebel immer
   **einzeln** testen.
9. Antworten an Moritz auf Deutsch.
10. **Keine Autotests ohne Moritz' Okay** (seit 2026-12-01 abends). Eine abgebrochene Testkette ganz beenden:
    `TaskStop` allein reicht nicht, die `bash`-Kette, `moritz-openworld`, `moritz-autotest` und `moritz-input` laufen
    sonst weiter und starten das Spiel neu. Prozesse nach Befehlszeile suchen und beenden; nie ein Spiel, das
    Moritz selbst gestartet hat (Elternprozess prüfen).
11. Builds dürfen laufen, während das Spiel lädt oder Shader baut, aber nicht im Messfenster:
    `E:\gta6\moritz-local\r16\build-pause.ps1` friert cargo/rustc/clippy-driver/link dort ein.
12. Die Startskripte nehmen die im F1-Menü gespeicherten Zeilen `VICTORY_MENU_(CONSOLE|DLSS|S_RES|FRAMEGEN)`
    bei jedem Start heraus; die Auflösung gehört also ins Profil (`--dlss quality` = 720p bei Series S).
    Zum Testen geht auch `--set VICTORY_MENU_S_RES=540`.

---

## 5. Der einzige Test: offene Welt (Autotest `moritz-openworld.ps1`)

Schnappschuss `bench-nach-prolog`. **Er beginnt nicht im Haus**, sondern draußen auf der oberen Veranda des
Stelzenhauses: Nach dem Laden kommt ~25 s eine Einführungsaufnahme vom Wasser, dann lehnt die Figur am Geländer
neben der Leiter. Kamera Richtung Land: 8.700–10.100 Draws, Richtung Wasser: 4.500–6.000.

```powershell
cd E:\gta6\gta6
.\moritz-openworld.ps1 -Warm -Runs 3 -Tag 'r19'                 # neuer Build: 1 Vorlauf + 3 Läufe
.\moritz-openworld.ps1 -Runs 3 -Set 'VICTORY_KEEP_SHOWN=2' -Tag 'r19'   # A/B, immer nur ein Schalter
```

Pro Lauf: Spielstand zurück → Spiel (Profil performance, Shader aus dem Cache, Start in Sekunden) → Menü
(Grundaufnahme `rec-*.txt`) → Sync „Szene geladen“ (≥ 600 Draws) → 30 s Ruhe (Einführungsaufnahme) → Weg aus
`inputs\weg-haus.txt` → Sync „draußen“ (Schwelle im Kopf der Datei, `# draussen=7000`; nicht erreicht in 60 s:
**WEG HAENGT**, Lauf nicht gewertet, Serie bricht ab) → 10 s Ruhe → 120 s feste Bewegung (Rundumblick, laufen,
umdrehen, schnelle Drehung; nach ~30 s ohne Eingabe käme die Kinokamera) → Spiel zu →
`playbench.py --window <Start> <Ende>` über genau das Messfenster (UTC aus `MORITZ_MEASURE_MARK`, geschrieben
vom Player an der Zeile `R` und am Ende) → Zeile `OW <tag>, Lauf i/n | WERTE: …` in `inputs
esults.txt`:
fps Median, 10 %, p95 (Median der Sekunden-p95), Median-Bildzeit, **K** (verdrängt und < 2 s wieder gebraucht =
sichtbar grau/weiß), wieder gemacht, verdrängt pro Minute. Daneben schreibt der Player wie bisher seine Zeile
mit `Log 5-s` (p99, längstes Bild, preparing).

- **Der Weg:** Die Figur ist schon draußen; ein Weg die Treppen hinunter bis zur Straße existiert
  (oberes Deck → unteres Deck → Seitensteg → vorderer Steg → Treppe an der Hauswand → Hof am Kanal), aber
  sie bleibt an Geländern hängen, und ab Spawn nachgespielt hing er schon an der ersten Treppe. Ein solcher Weg
  misst je nach Build an verschiedenen Orten. `weg-haus.txt` dreht deshalb nur die Kamera +2100 px (1200 px
  ≈ 90°) Richtung Land. Wer unten auf der Straße messen will: `weg-haus.txt` mit F8/F9 neu aufnehmen.
- **Kalibrier-Helfer:** `E:\gta6\moritz-local
16\cu.ps1` (lokal): Bild des Spielfensters (`-Shot`) und
  Eingaben per SendInput wie der Player (`-Do "K 87 17 3000; M 30 0 20; H 87 17 16 42 4000"`, `-Log` schreibt
  Aufnahmezeilen). Computer-Use erreicht das Spielfenster nicht (`request_access` findet victory.exe nicht).
  Bilder liegen unter `E:\gta6\moritz-local\shots` und werden **nie committet**.
- **Ziel „20 fps stabil“, über 3 Läufe:** Median ≥ 20, 10 % ≥ 17, p95 ≤ 70 ms, keine Bilder über 250 ms.
  Unterschiede unter ~1 fps sind Rauschen (die drei R18b-Läufe lagen alle bei 12,0).
- **Verdrängt = 0 bei voller Karte** heißt: Eviction blockiert (der R18-Fehler).

**Spiel-Log als Bench** (wenn Moritz spielt; dann nichts bauen und nichts testen, Regel 5):

```powershell
python E:\gta6\moritz-local
16\playbench.py --from 2      # neuestes Log, ab Minute 2
python E:\gta6\moritz-local
16\playbench.py <log> --window 2026-12-01T01:44:55Z 2026-12-01T01:47:14Z
```

Das Skript liegt auch im Repo als `scripts/moritz-playbench.py`. Log-Zeiten sind UTC, Moritz' Uhr ist UTC+1.

### 5c. Dauerbetrieb: immer weitermachen

- Nach jeder Runde direkt die nächste anfangen, nicht nur berichten. Ein Limit-Reset oder der stündliche
  Scan heißt: die offene Runde zu Ende bauen, dann weiter.
- **Stündlich Upstream scannen:** `E:\gta6\moritz-build\pr-scan.ps1` (nur lesen, Probe-Merge gegen HEAD).
  Übernommen wird nur, was fps oder Grafikfehler auf 8 GB verbessert. Danach Spieltest bzw. Autotest;
  was nicht besteht, fliegt wieder raus (wie #4493, #4509, #4506 in R18b).
- Eigene Fixes sind ausdrücklich erwünscht, wo Logs, Profiler oder Autotest einen Engpass zeigen. Jeweils
  mit Messung davor und danach.
- Jede Runde mit voller Pipeline: Tests, clippy, Build, Doku (dieses Dokument, BUILD-INFO, Tabelle in 10),
  Kopie nach `E:\gta6\gta6`, Fork-Push, kurzer Bericht an Moritz.
- Nichts davon, während Moritz spielt (Regel 5).

## 6. Start, Preload und Shader-Cache

- **Spielen:** `E:\gta6\gta6\moritz-start-performance.cmd`; Frame Generation: `moritz-start-framegen.cmd`.
  Weitere Schalter anhängen: `moritz-start-performance.cmd --set NAME=WERT`.
- Das Performance-Profil ist seit R18b wieder das von R17b: Series S, DLSS Performance, `VICTORY_MNK=1`,
  `VICTORY_SCREEN_WAIT_MS=0`. Den Satz aus Issue #3199 (`VICTORY_WAVE_FOLDED=1`, `VICTORY_WATER_LIGHT=0`,
  `VICTORY_TEXBACK_SAME=1`, `VICTORY_TEXTURE_TURN_SPREAD=1`, `VICTORY_CLOSE_LEAN=2`) und
  `VICTORY_STORE_BESIDE=1` (#4491) hatte R18 als `performance-r18` drin. Dabei war das Licht im Haus kaputt.
  Diese Schalter nur noch einzeln per `--set` testen.
- Die `.cmd`-Starter halten das Konsolenfenster (`pause`) nur noch bei einem Fehler-Exitcode offen.
- **Preload:** Der erste Start einer neuen Exe baut vor dem Spiel alle Shader und Pipelines. Mit
  `--preload-all` sind es alle bekannten Pipelines (~75.000; zuletzt 75.034 gebaut, 0 fehlerhaft,
  1,2 GB Bibliothek), sonst nur die zuletzt benutzten. `-Preload` erzwingt den Preload, `-NoPreload`
  verhindert ihn. Was fertig ist, bleibt erhalten; ein Abbruch macht beim nächsten Mal weiter.
- Seit Upstream #4231 und #4176 (in R18): Bei einem neuen Übersetzer bleibt das Pipeline-Buch erhalten
  (`known-pipelines.bin`, `known-shaders.bin`, `early-pipelines.txt`). Gelöscht werden nur die übersetzten
  Shader und die gebaute Bibliothek. Fehlt die Bibliothek, preloadet `play` von selbst, mit oder ohne FG.
- Der Treiber-Shader-Cache ist nach Programmpfad geschlüsselt. Deshalb immer
  `E:\gta6\gta6\victory.exe` starten und in der NVIDIA-Systemsteuerung als Cache-Größe 10 GB oder
  unbegrenzt einstellen.
- Bekannte Schwäche des Skripts: Die Marke in `%LOCALAPPDATA%\victory\moritz-preloaded` wird auch nach
  einem abgebrochenen Lauf geschrieben. Seit R18 fängt `play` das selbst ab (keine Bibliothek → Preload).
- Gespeicherte F1-Werte gewinnen gegen CLI-Flags. Die Skripte nehmen deshalb `VICTORY_MENU_CONSOLE`,
  `_DLSS`, `_S_RES` und `_FRAMEGEN` vor jedem Start aus `victory-settings.txt` (mit Sicherung).

---

## 7. Was bisher geschah (Kurzfassung R1–R21)

| Runde | Inhalt | Ergebnis |
|---|---|---|
| 1–3 | 8-GB-Upstream-PRs, volle Karte, Texturen, die nicht laden | Cutscene 2 → 10 fps; 0 fehlerhafte Pipelines |
| 4–10 | Upstream-Releases + Hunderte PRs (merge-clean), Fork-Picks, stündlicher Scan | stabil, aber nicht schneller |
| 11–14 | 180 saubere PRs, Licht-Stand-in nach Zeit (`VICTORY_AMBIENT_SETTLE`), Frame-Pacing | ~11–12 fps im Autotest, unverändert |
| 15 | **Befund PCIe x4**: GPU wartet auf den Bus (~120 von 250 W) | erklärt, warum seit R3 nichts schneller wurde |
| 16 / 16b | Bildfehler: schwarze Flächen, Schatten-Punktgitter; Hänger-Fix im #3475-Port; neuer Bench | schwarze Flecken weg; offene Welt 8,6–9,2 fps (x4) |
| — | PCIe auf x16 umgebaut (Moritz, vor Ort) | Gen3 x16 bestätigt |
| 17 | upstream/main (386 Commits) + 87 PRs; 8 Testfixes; Preload-all | im Spiel ~10–12 fps, weiße Texturen |
| 18 | R17-Fixes, upstream e1251c319, 9 PRs für Texturen und CPU; Profil aus #3199 | gespielt: deutlich mehr Weiß und Low-Poly, Licht kaputt |
| 18b | #4493, #4509, #4506 wieder raus; Profil wie R17b; Exit-Fix | Autotest 12,0 fps (neue Basis x16), nicht gespielt |
| 20 | #4653, #4655, `VICTORY_MANY_CHUNK` (#1556 als Schalter) | 12 fps, gleich |
| 21 | #4532, #4712 (Early-Z für Sampled-Marks), #4682 | 11–12 fps; Karte 8 % weniger belegt |
| 19 | Open-World-Autotest; upstream/main 7d93ee075; #4341 (Profiler), #4376, #4644 (Schalter), #1938; `KEEP_SHOWN=2` im Profil | Autotest 12–13 fps, Platzhalter −42 % |

R18 im Einzelnen:
- **R17-Fixes:** Slot-Eviction-Grenze wieder an der Linie der Textur-Queue (#3918; der Merge hatte fest 85 % genommen);
  der Pipelines-Ordner bleibt bei neuem Übersetzer.
- **#4441:** Render-Target-XOR-Texturen laden.
- **#4509, #4493:** weniger Textur-Hashing, ~3 ms CPU pro Bild.
- **#4506:** `VICTORY_SAMPLED_MARKS=0`, das spart 5–7 ms GPU. Damit ist auch die **Sampled-Eviction** aus, die
  der Fork auf 8-GB-Karten automatisch einschaltete. Sie ließ per Index gelesene Texturen los, die dann bis
  zum Neuladen grau zeigten: **Hauptverdacht für weiße Flächen.**
- **#4432:** Backoff der Slot-Eviction auch auf dem Aside-Pfad.
- **#4348:** Prefetch wird nicht mehr wegen wenig freiem RAM gebremst, nur noch bei knappem Commit.
- **#4339:** Der Idle-Sweep hält die VRAM-Reserve.
- **#4242:** Kartenkopien von Titel-Puffern hören an der Linie der Textur-Queue auf; in R17 belegten sie 486 MB.
- **#4319:** Speicher wird abseits der List-Threads vorbereitet.
- **Ausgelassen:** #4454 (Konflikt mit der 8-GB-Aufnahmelogik des Forks).

**R18b nahm drei davon wieder heraus**, nach dem Spieltest:
- **#4493** (Hash-Runde jedes 64. statt 8. Bild) und **#4509** (neue Texturen kalt). Bei 15 fps sind 64 Bilder
  gut 4 s: Texturen, die über eine andere Sicht geschrieben werden, kamen so spät. Die Folge waren
  wechselnde Gesichter und ein Baum, der seine Farbe erst nach 5 s bekam.
- **#4506** (Marks aus). Ohne Marks ist auch die Sampled-Eviction aus, und dann gab die Slot-Eviction
  **nichts** mehr frei: 0 Texturen in 12 min. 21.492 von 27.304 untätigen Texturen waren gesperrt, weil
  Shader sie per Index lesen. Die Karte lag bei 6.679 von 6.928 MB, alles Neue blieb weiß oder grob.
- **Lehre:** Upstream-PRs werden fast immer auf 12–16-GB-Karten bei 30+ fps gemessen. Alles, was in Bildern
  zählt (alle N Bilder) oder Eviction und Speicherplatz ändert, muss bei uns erst im Spieltest bestehen.
- Das Licht im Haus war sehr wahrscheinlich der Satz aus #3199 (`WAVE_FOLDED=1`, `WATER_LIGHT=0` u. a.). Er
  ist aus dem Profil genommen und darf nur noch einzeln per `--set` getestet werden.

---

## 8. Was wir über die Probleme wissen

### 8.1 Weiße oder graue Texturen und Gesichter

- **Mechanismus:** Der Platzhalter einer Textur ist grau (0x80) und wirkt im Licht weiß. Er erscheint,
  wenn ein Slot auf seine Textur wartet oder wenn die Slot-Eviction (`VICTORY_SLOT_EVICT=1`) eine
  **gezeigte** Textur losgelassen hat.
- **VRAM im Spiel (R17), 6,1 von 6,9 GB Budget:**
  - Texturen 2.688 MB
  - Render-Targets 1.113 MB
  - Puffer-Kopien 679 MB
  - Kartenkopien von Titelspeicher 486 MB
  - Fenster 394 MB
- **Verdrängen:** Im R17-Log von 22:44 wurden 137.054 Texturen (12,8 GB) verdrängt und 77.339 wieder
  gemacht, davon 2.962 innerhalb von 2 s (im Mittel 67 s weg); etwa 10.000 gezeigte Texturen pro Minute.
- **Frame Generation** setzt die Texturlinie auf 80 statt 86 % und verdoppelt das Verdrängen, also mehr
  weiße Flächen.
- **Was schon versucht wurde:**

| Hebel | Ergebnis |
|---|---|
| Eviction-Linie wieder Queue-Linie (R17b) | kleiner Effekt; VRAM ist wirklich voll |
| `VICTORY_SMALL_WHEN_FULL=1` | Absturz 0x80070057 „host command list did not close“ nach 2 min → im Fork aus |
| Alle Puffer im RAM | 4,5 fps, **PC eingefroren** → verboten |
| `LEVELS_ON_DEMAND=0`, `POOL_SMALL=0` (#3199: 6,6 statt 7,8–8,4 GB) | im Fork schon Standard |
| Sampled-Marks und Sampled-Eviction aus (#4506, R18) | **katastrophal**: Eviction gibt nichts frei, alles weiß/Low-Poly → in R18b zurückgenommen |
| Hash-Runde 64 / neue Texturen kalt (#4493, #4509, R18) | Texturen bis 4 s zu spät, Gesichter flackern → in R18b zurückgenommen |
| Kartenkopien unter der Queue-Linie (#4242, R18) | noch drin, Wirkung allein nicht gemessen; sollte bis ~0,5 GB für Texturen freigeben |

### 8.2a Neu seit x16: CPU und GPU fast gleichauf (2026-12-01)

Die Frame-Zeile im Play-Log hat eine Karten-Uhr (`the card's clock per frame`). R20: Karte zu **94–97 %** mit
unserer Arbeit belegt, der Submit-Thread wartet nur 2 ms pro Bild auf sie; deshalb brachten alle CPU-Schalter
(`WAIT_RESIDENT`, `OFF_LINE`, `STORE_BESIDE`, `MANY_CHUNK`) nichts. R21 (#4712, Early-Z für Shader mit
Sampled-Marks) senkte die Belegung auf **85–89 %**; jetzt wartet die Karte 8–11 ms pro Bild auf den Submit-Thread.
Beide Seiten brauchen etwa 75–85 ms pro Bild: **20 fps brauchen beide halbiert.** Die Tabelle unten ist der
CPU-Pfad aus R17 (x4) und gilt in der Größenordnung weiter (R20: preparing 58–60 ms, copying back 25–30 ms,
Kopien 57 MB pro Bild, 5.100 von ~6.000 Refreshes kopieren nichts). Nächster Schritt: Profiler (#4341,
Diagnose-Build, `VICTORY_PROFILE=1`).

**Profiler (R22, Diagnose-Build R21, `VICTORY_PROFILE=1`, 2026-12-01):** Die Diagnose-Exe hat einen eigenen
Shader-Cache und übersetzt beim ersten Start alles neu (~50 min, kein Fenster); danach startet sie schnell. Ergebnis
(ganzer Lauf inkl. Laden): kein einzelner Hotspot. Submit-Thread: 8,9 % warten auf die eigenen Helfer
(`wide_each_scoped`, vor allem Textur-Refreshes), 6 % `GetWriteWatch`, 6 % memcpy in `soft_read`, 2,5 % Guards-Lock.
List-Threads: `draw::State::tables` (draw.rs ~6573, `record_at` über die ganze Tabelle) 6,5 % allein,
`find_buffer`/`lookup_buffer` 5,9 %. Frame-Zeile R21: Submit-Thread 68 ms von 74 ms, Refreshes 23,4 ms (5.140 von
5.861 kopieren nichts), Descriptor-Spiegel 17 ms; die Karte steht 16 ms pro Bild leer.

**Thread-Zahl der Listen-Übersetzer zählt:** `THIN_THREADS` 4 → 91–92 ms, 6 (Standard) → 83–88 ms, **8 → 80–83 ms**,
10 → 84–87 ms. 8 steht im Profil. Gemessen ohne Gewinn: `FLUSH_FAST_NOOP=1` (#4774 Teil 1), `CARD_AWAKE=1`.

**Fremd-Repos (2026-12-01):** foxhound: FAULT_UNLOCKED, SUBMIT_SPLIT, CARD_BATCH haben wir schon; ihr Guard-Batch
(8ecf5ab51) spart bei uns wenig (Guards kosten 0,3–2 ms/Bild dank `published()`). victory-amd: ecd57c1d3 betrifft nur
PCs mit wenig freiem Commit. RAZDA: echter Quellcode liegt in `razda/archive/*` (eigene Linie, keine gemeinsame
Geschichte); ihr Unterschied ist die FreshTable/TemplateTable-Arbeit an `State::tables` (9712f035c, 032732a84,
je ~900 Zeilen), laut eigener Messung +6 % auf 6 Kernen. Kandidat für einen eigenen Port, wenn sonst nichts mehr geht.

**Shader-Übersetzer geändert = langer Preload:** R21 (#4712) übersetzte alle ~26.000 Shader neu, Preload 55,6 min
(R19 ohne Übersetzer-Änderung: 12 min). PRs, die den Übersetzer ändern, gebündelt in eine Runde nehmen.

### 8.2 FPS: CPU-gebunden

R17-Log, schwere Stelle der offenen Welt (6–8 fps). Pro Bild:

| Posten | ms |
|---|---|
| **Submit-Thread gesamt** | **~108** |
| ├ List-Schritte | 60,6 |
| │ ├ Puffer-Refreshes (6.327 in 64 Flushes; **5.105 kopieren nichts**) | 35,0 |
| │ └ Kopien und Fills | 10,3 |
| ├ Write-Watch fragen | 14,5 |
| ├ Titel-Bytes unter Flights legen | 11,1 |
| └ Kopien im Kartenspeicher | 6,1 |
| Vorbereitungs-Thread (ASYNC_SUBMIT) | 113,7 |
| Sende-Thread | 12,3 |
| Rückkopier-Thread: Landen | 62–64 |
| Karte ohne unsere Arbeit | 29 (~82 % belegt) |

20 fps heißt 50 ms pro Bild: Der Submit- und Vorbereitungs-Pfad muss etwa **halbiert** werden. Die GPU
hat Luft.

---

## 9. Plan: was jetzt zu tun ist

Jeder Schritt wird mit dem Open-World-Bench gemessen: 3 Läufe, vorher Warm. Ein Schalter pro Lauf. Was
nicht mindestens ~1 fps oder klar weniger weiße Texturen bringt (K und M), fliegt wieder raus.

### Schritt 0: Basis — erledigt (R18b 12,0 fps, R19 12–13 fps, Abschnitt 10)

Nächste Schalter-Tests auf R19 (je 3 Läufe, einzeln): `VICTORY_WAIT_RESIDENT=textures` (#4644),
`VICTORY_OFF_LINE=1` (#4654; `RELAY_COPY` ist schon an), `VICTORY_AHEAD_NORMAL=1` (#4644). Kandidaten für R20
aus dem Scan 2026-12-01 03:30: #4653 (Write-Watch nur neue Zeilen, `VICTORY_HEAP_ASK_LINES`), #4682
(Rücklesen parallel, ohne Doppelte), #1556 (`MANY_CHUNK = 8` für 6 Kerne), #2881, #4655, #4639, #4635
(Konflikt in host.rs). #4643 (Recheck öfter, „alle N Bilder“) erst nach Spieltest.

### Schritt 0 (alt): Basis
1. R18b starten (`moritz-start-performance.cmd --preload-all`), den Preload zu Ende laufen lassen, dann
   10–20 min offene Welt spielen. Mit `playbench.py` auswerten und Moritz' Notizen danebenlegen. Das Bild
   muss mindestens so gut sein wie R17b, sonst zuerst #4242 als Verdacht herausnehmen.
2. Die Werte als **neue Basis bei x16** in `BUILD-INFO.md` und die Tabelle unten eintragen.
3. Erst danach die #3199-Schalter einzeln prüfen. `VICTORY_STORE_BESIDE=1` zuerst, denn es betrifft nur
   CPU-Schreibwege. `WAVE_FOLDED` und `WATER_LIGHT` nur mit Blick auf das Licht im Haus.

### Ziel A: Grafikfehler weg (parallel zu B)
1. **R18 messen:** K und M aus der Eviction-Zeile, VRAM aus `memory now`. Erwartung durch #4506 und #4242:
   K sinkt deutlich.
2. Sind noch weiße Flächen da, die Hebel **einzeln** testen:
   - `VICTORY_CARD_ROOM_FOR_TARGETS_MB` (jetzt 1536; mit 1280 wie in #3199): mehr Platz für Texturen.
   - `VICTORY_CARD_WINDOWS_MB` **allein** verkleinern (Fenster 394 MB).
   - `VICTORY_TEXTURE_ROOM_PERCENT` 88–90 (ohne FG).
   - Der Schutz zurückgekehrter Texturen ist über Budget 30 s (`protect_ms` in `resource.rs`); länger halten
     gegen Hin-und-her-Verdrängen.
   - Upstream #3754 (`VICTORY_ROOM_BY_BLOCKS`), #3681 (Kopien behalten, die bald wieder gebraucht werden),
     #4288 (Commit-Floor).
3. Eigener Fix, falls nötig: Eine gezeigte Textur (Slot in einer Tabelle der letzten N Bilder) nie
   verdrängen, sondern lieber die niedrigste Mip-Stufe behalten statt grau. Dazu gehören
   `crate::descriptor::evictable_slots` und `resource::slot_evict`. Ziel: K ≈ 0.
4. Gesichter extra prüfen: Sie hängen an `VICTORY_RECHECK_ALIASED=1` (doppelt gemappte Seiten).

### Ziel B: 20 fps stabil (Vorrang)
1. **Profilieren statt raten:** Upstream #4341 mergen (`VICTORY_PROFILE=1`: gefaltete Stacks der benannten
   Threads neben dem Log, sauber mergebar) und #4376 (Ruckel- und Flacker-Zeile `smoothness:`, sauber).
   Einen Bench-Lauf mit Profiler machen; die FPS dieses Laufs nicht werten.
2. **Puffer-Refreshes (35 ms):** 5.100 von 6.300 Refreshes pro Bild kopieren nichts. Das Aussieben muss
   billiger werden oder ganz entfallen: Memo pro Bereich (`VICTORY_RANGE_MEMO`, `shadow.rs` um
   `range_memo`), Write-Watch-Ergebnis pro Submission wiederverwenden, Flushes zusammenlegen. Erwartung:
   −20 ms.
3. **Write-Watch (14,5 ms):** `VICTORY_STORE_BESIDE=1` einzeln messen; `VICTORY_ASK_FIRST` prüfen.
4. **Vorbereitungs-Thread (114 ms):** auf mehr Kerne verteilen; `VICTORY_JOIN_PARTS` und die Slot-Teile
   prüfen. Der i5-10400F hat 6 Kerne und 12 Threads.
5. **Rückkopieren (62 ms auf eigenem Thread):** blockiert es den Submit? Die Zahlen „settles“ ansehen.
6. Upstream-Kandidaten mit CPU-Bezug: #3858 (gebundener Sweep: Bilder über 100 ms von ~25 auf 0–2 pro
   Lauf), #4305 (8 GB / 16 GB: Sweep außerhalb des Bildes), #4206 (`VICTORY_FILL_AHEAD`), #4454 (von Hand
   einbauen), #4138 (Retirement und Sweeps im Hintergrund).
7. Erst bei ≥ 20 fps stabil: FG 2x testen (`moritz-start-framegen.cmd`) und K mit FG prüfen, weil FG die
   Texturlinie auf 80 % senkt.

### Danach
- Stündlicher PR-Scan (`E:\gta6\moritz-build\pr-scan.ps1`), nur PRs zu Texturen, VRAM oder CPU; jede neue
  Runde mit der vollen Pipeline (Regel 6).
- Die Doku-Tabelle unten pro Runde fortschreiben.

---

## 10. Messtabelle offene Welt (fortschreiben)

| Datum | Build / Schalter | PCIe | Median fps | 10 % | p95 ms | K (weiß, /90 s) | Notiz |
|---|---|---|---|---|---|---|---|
| 2026-11-30 17:51 | r16b lockfix | x4 | 9,0 / 8,6 / 9,2 | 8,2 / 7,3 / 8,3 | 164 / 183 / 165 | – | letzte Bench-Messung |
| 2026-11-30 21:44 | r17 performance (Spiel-Log, 15 min) | x16 | 10,0 | 8,0 | (Median 96 ms) | ~190/min | ~8.900 verdrängt/min |
| 2026-12-01 00:45 | r18 performance-r18 (Spiel-Log, 11 min) | x16 | 13,0 | 10,0 | (Median 74 ms) | 0 | **Eviction tot**, alles weiß/Low-Poly |
| 2026-12-01 02:34 | r18b performance (Autotest) | x16 | 12,0 / 12,0 / 12,0 | 11 / 10 / 11 | 139 / 143 / 141 | 374 / 514 / 688 | **neue Basis**; verdrängt 5.700–6.700/min; Platzhalter 220–231 Tsd. |
| 2026-12-01 02:54 | r18b + `KEEP_SHOWN=2` | x16 | 12 / 13 / 12 | 11 / 11 / 11 | 138 / 133 / 139 | 990 / 976 / 3.615 | Platzhalter **121–138 Tsd. (−42 %)** → ins Profil |
| 2026-12-01 03:56 | r19 performance (mit `KEEP_SHOWN=2`) | x16 | 13 / 12 / 12 | 11 / 11 / 10 | 132 / 141 / 140 | 2.120 / 1.833 / 653 | upstream 7d93ee075 + #4341 #4376 #4644 #1938; verdrängt 7.000–7.900/min |
| 2026-12-01 04:17 | r19 + `WAIT_RESIDENT=textures` | x16 | 12 / 12 / 13 | 11 / 11 / 11 | 135 / 144 / 134 | 610 / 1.553 / 884 | kein Gewinn (Listen warten hier nur ~0,2 s) |
| 2026-12-01 04:36 | r19 + `OFF_LINE=1` | x16 | 12 / 13 / 12 | 11 / 11 / 11 | 137 / 132 / 138 | 750 / 819 / 1.699 | kein Gewinn |
| 2026-12-01 05:34 | r20 (#4653, #4655, `MANY_CHUNK` als Schalter) | x16 | 12 / 12 / 12 / 12 | 11 / 11 / 10 / 11 | 142 / 137 / 145 / 140 | 1.051 / 1.376 / 473 / 1.280 | gleich; Karte 94–97 % belegt |
| 2026-12-01 06:00 | r20 + `STORE_BESIDE=1` | x16 | 12 / 12 / 12 | 11 / 11 / 11 | 138 / 135 / 144 | 131 / 466 / 686 | kein fps-Gewinn |
| 2026-12-01 06:21 | r20 + `MANY_CHUNK=8` | x16 | 12 / 12 / 12 | 11 / 10 / 11 | 140 / 148 / 143 | 1.097 / 802 / 1.979 | eher schlechter, bleibt 64 |
| 2026-12-01 08:13 | r21 (#4532, #4712 Early-Z, #4682) | x16 | 11 / 12 / 12 | 10 / 10 / 10 | 138 / 139 / 116 | 1.159 / 357 / 1.504 | Karte **85–89 %** statt 94–97 %, jetzt wartet die Karte 8–11 ms/Bild auf den Submit-Thread; Moritz (zugeschaut): kaum weiße Texturen, Haus in der Einführungsaufnahme ~1,5 s bis vollständig |
| 2026-12-01 10:10 | r22 (#4774 Teil 1 als Schalter, aus) | x16 | 12 / 12 / 12 | 10 / 11 / 11 | 145 / 136 / 141 | 498 / 729 / 540 | Bildzeit 87,9 / 82,6 / 87,4 ms |
| 2026-12-01 10:29 | r22 + `FLUSH_FAST_NOOP=1` | x16 | 12 / 12 / 12 | 11 / 10 / 10 | 130 / 145 / 146 | 807 / 547 / 671 | kein Gewinn |
| 2026-12-01 10:48 | r22 + `THIN_THREADS=4` | x16 | 11 / 11 / 11 | 10 / 10 / 10 | 133 / 136 / 138 | 556 / 668 / 1.746 | schlechter (91–92 ms) |
| 2026-12-01 11:06 | r22 + `CARD_AWAKE=1` | x16 | 12 / 12 / 12 | 10 / 10 / 10 | 140 / 148 / 142 | 1.140 / 2.397 / 522 | kein Gewinn |
| 2026-12-01 11:30 | r22 + `THIN_THREADS=8` | x16 | 12 / 12 / 12 | 11 / 11 / 11 | 139 / 134 / 135 | 780 / 505 / 546 | **Bildzeit 82,8 / 82,9 / 79,8 ms** → ins Profil |
| 2026-12-01 11:50 | r22 + `THIN_THREADS=10` | x16 | 11 / 12 / 12 | 11 / 10 / 10 | 149 / 144 / 139 | 246 / 676 / 829 | 87,2 / 85,8 / 84,2 ms, schlechter als 8 |
| 2026-12-01 13:00 | r23 (ASK_WIDE als Schalter, aus) | x16 | 12 / 12 / 12 | 11 / 11 / 11 | 145 / 145 / 143 | 539 / 860 / 2.339 | Bildzeit 87,7 / 85,8 / 85,0 ms |
| 2026-12-01 13:22 | r23 + `ASK_WIDE=1` | x16 | 12 / 12 / 12 | 11 / 10 / 11 | 141 / 147 / 140 | 295 / 581 / 1.141 | 85,0 / 85,5 / 84,7 ms, gleich |
| 2026-12-01 13:43 | r23 + `SEND_FREE_FIRST=1` | x16 | 12 / 12 / 12 | 11 / 11 / 11 | 135 / 147 / 139 | 1.018 / 1.271 / 831 | 84,4 / 84,0 / 83,5 ms |
| 2026-12-01 14:03 | r23 + `WIDE_THREADS=6` | x16 | 12 / 12 / 12 | 10 / 11 / 11 | 144 / 138 / 136 | – | 87,5 / 83,0 / 84,3 ms |
| 2026-12-01 14:24 | r23 + `ASK_FIRST=1` | x16 | 12 / 12 / 12 | 11 / 11 / 11 | 141 / 144 / 141 | 662 / 612 / 1.817 | 84,9 / 87,1 / 84,6 ms; ein Bild 391 ms |
| 2026-12-01 14:44 | r23 + `CARD_STEPS_LEARN=1` + `LATE_FILLS=1` | x16 | 12 / 12 / 12 | 10 / 11 / 11 | 109 / 105 / 102 | 1.736 / 383 / 341 | 89,4 / 87,6 / 86,4 ms; zusammen mit SEND_FREE_FIRST **Grafikfehler** |
| 2026-12-01 15:00 | r23 + `SWEEP_AHEAD=1` | x16 | 12 / – / 12 | 11 / – / 11 | 139 / – / 141 | 502 / – / 1.040 | Lauf 2 nie gemessen (Absturz/Hänger) |
| 2026-12-01 15:19 | r23 + `PRESENT_ASIDE=1` + `PACE=auto` | x16 | 10 / 10 / 10 | 10 / 10 / 10 | 108 / 106 / 107 | 1.424 / 422 / 1.614 | 100,1 ms, auf 10 fps gedeckelt |
| 2026-12-01 15:39 | r23 + `FRAME_PACE=auto` + `PACE_AT_PRESENT=1` | x16 | 12 / 12 / 11 | 11 / 11 / 10 | 113 / 120 / 133 | 1.284 / 671 / 496 | 83,7 / 83,0 / 86,8 ms |
| 2026-12-01 15:55 | r23 Bildprüfung je 1 Lauf: Basis / SEND_FREE / CARD_STEPS_LEARN / LATE_FILLS | x16 | 12 / 12 / 10 / 12 | 11 / 11 / 9 / 11 | 136 / 141 / 123 / 143 | 222 / 2.321 / 206 / 629 | 82,3 / 84,0 / 106,3 / 84,9 ms; alle einzeln sauber |
| 2026-12-01 17:51 | r23 performance (Spiel-Log Moritz, 22 min) | x16 | 12 | 9 | (Median 79,6 ms) | 2.910 gesamt | 6.100 verdrängt/min, Fahren p95 bis 410 ms |
| 2026-12-01 18:14 | r23 FG 2x + Limit 10 (Spiel-Log, 41 min) | x16 | 10–11 (echt) | 10 | (100 ms) | 5.064 gesamt | 4.900/min; Pflanzen 3–4 s weiß |
| 2026-12-01 18:09 UTC | r23c 720p + `MIP_SKIP=1` (Spiel-Log, 24 min) | x16 | 13 | 9 | (Median 80,6 ms) | 3.901 gesamt | 5.000/min; Moritz: flüssiger, kein Unterschied sichtbar |

---

## 11. Offene Punkte und bekannte Probleme

- Zickzack-/Rautenmuster in Spiegelungen und auf Wasser, Whirlpool kaputt, weiße Staubpartikel im Haus, kaputte
  Spiegelungen an Autos (Raytracing-Durchgänge fallen weg): Abschnitt 0.2, Handtest 2026-12-01.
- Neongrüne Bäume in der Ferne (LOD/Impostor) wieder gesehen (2026-12-01 18:05).

- R19-Preload (2026-12-01): 89.071 Pipelines, 0 fehlerhaft, 12 min; zwei Compute-Shader übersetzen nicht
  (`shader does not translate`, 71883e40620a567a und 34992f2b65a789a5), ihre Dispatches fallen weg.
- Beim Schließen (2026-12-01 01:16) stand `victory reap: … could not end it` im Log, der Prozess war trotzdem weg.
- Im Haus sieht man durch die Scheibe weiß gesprenkelte Flächen; am Himmel hinter Bäumen ein Punktgitter
  (Bilder der Kalibrierung, nur lokal unter `E:\gta6\moritz-local\shots\cal-*`).

- R18b ist nicht gespielt. Die Übersetzung hat sich gegenüber R18 geändert (Marks wieder an), deshalb
  baut der erste Start alle Shader neu (`--preload-all`).
- **Schließen:** Es hing bis zu ~20 s (3–4 s Anhalten plus 15 s Abbau). R18b wartet 4 s. Musste der
  Wächter hart beenden, steht `victory reap: … ended it outright` am Ende des Play-Logs. Taucht das oft auf,
  hängt der Abbau von Streamline oder dem Treiber; dann `VICTORY_EXIT_WAIT_MS` und die DLL-Reihenfolge prüfen.
- Musik-Ruckeln (YouTube Music) bei hoher Last: Das ist die CPU (6 Kerne voll). `VICTORY_HELPER_PRIORITY`
  prüfen, und ob unsere Threads über „normal“ laufen.
- DeepSeek über `moritz-opencode`: Der erste echte Auftrag lief nach 60 s ohne Fortschritt in einen
  Timeout. Den Status mit `opencode_status` prüfen, bevor wieder delegiert wird.
- `VICTORY_SMALL_WHEN_FULL=1` stürzt ab (0x80070057). Die Ursache ist nicht untersucht.
- Der LOD-Patch (#3817) ist zurückgestellt: lokal ohne FPS-Gewinn, nur zur Orientierung, nie pushen.
- Schwarzes Einblenden beim Drehen (~1 s, Video 1:53), Verdacht Ambient-Ersatz: seit R16 nicht mehr gemeldet,
  aber nicht als behoben belegt.
- Wackliger Test: `host::refresh_tests::only_what_differs_goes_up` (victory-gpu) fällt etwa jedes vierte
  Mal; die geänderten Bereiche kommen dann in drei Stücken statt in einem, die Gesamtmenge stimmt. Er wird
  einzeln wiederholt, bevor jemand ihn als echten Fehler wertet.
- Upstream-CI auf `main` ist teils rot (nicht unser Problem). Upstream-Tests, die der Fork anders hat, sind
  in R17 angepasst (Commit `952780208`).
