# VI-M

Lokaler Fork. Stand 2026-12-07. Nur lokal: nichts davon wird gepusht oder irgendwo hochgeladen.

## Was es ist

VI-M ist der Code von **larp** (`gamingwithhomie/larp`, main `ddee671`, das ist v1.1.8 plus Doku-Commits)
auf der Git-Historie von **VIctory-NVIDIA-M** (Stand R29c, `36f061b04`). Dazu 54 offene larp-PRs und
eigene Änderungen. Seit VI-M 2 ist larp main `ab2b8f9` (v1.1.11) eingemischt, dazu vier weitere PRs
(#1075, #1122, #1143, #1198).

Warum larp die technische Basis ist und nicht umgekehrt: larp steht auf einem viel neueren Stand von
VIctory (449.000 gegen 228.000 Zeilen Rust, nur 16 Dateien sind noch gleich). Ein Zusammenführen Datei
für Datei gibt es da nicht. larp ist außerdem schneller (im Spiellog vom 2026-12-06: 50 bis 58 ms pro
Bild, R27b lag bei 89,5 ms). Die Stücke aus VIctory-NVIDIA-M sind deshalb neu auf larp gebaut, nicht
kopiert. Der alte Stand liegt unverändert im Zweig `victory-r29` und in `E:\gta6\VIctory-NVIDIA-M`.

| Marke | Was |
|---|---|
| `vim-base-victory-r29c` | VIctory-NVIDIA-M R29c |
| `vim-base-larp-ddee671` | larp main, unverändert |
| `vim-stage-a`, `-b`, `-c` | nach den PR-Stufen A, B, C |
| `vim-1` | erste fertige VI-M-Version |
| `vim-2` | VI-M 2: larp v1.1.11, Fix für die Sekunden-Hänger, Ton, Texturbudget |
| `vim-3` | VI-M 3: larp v1.1.12, 39 weitere PRs, Budgets wieder wie in VI-M 1 |
| `vim-3.1` | VI-M 3.1: schwarzes Fenster behoben (#1230 heraus) |
| `vim-4-vor-revert` | Zwischenstand von VI-M 4 vor dem Herausnehmen der neun Verdächtigen |
| `vim-4` | VI-M 4: Bild wieder ganz, Intel-Umbau, larp main `8a8475301`, 18 neue PRs |
| `vim-5` | VI-M 5: larp main `ed3d31d0a`, 14 weitere PRs; Shader unverändert |
| `vim-6` | VI-M 6: larp main `56e8ad001` mit dem Shader-Stapel v1.2.0, #432, #1418; Shader-Vorrat neu |
| `vim-7` | VI-M 7: larp main `c8cbcec70`, 10 weitere PRs; Shader unverändert, kein Neubau |
| `vim-8` | VI-M 8: VI-M 7 plus #1691 (neun Rechen-Shader genau für 32er-Wellen); Shader-Vorrat neu |
| `vim-9` | VI-M 9: weniger CPU-Last (Treiber-Hintergrund-Threads auf einen Kern, Fat-LTO-Bau); Shader unverändert |
| `vim-10` | VI-M 10: larp main `018661f50` (v1.2.3), Maus-und-Tastatur-PRs, eigene `controls.ini`; Shader-Vorrat neu |
| `vim-10.1` | VI-M 10.1: `controls.ini` nach GTA V PC, Esc gibt die Maus frei; kein Neubau |
| `vim-11` | VI-M 11: larp main `76b227c38`, 12 CPU-/Eingabe-PRs, volle Texturstufe, Stick-Ziehen mit Q+E, SVG-Maussymbole; Shader-Vorrat neu |
| `vim-11.1` | VI-M 11 + Leertaste als gezeichnetes Zeichen (`mouse::SPACE`, `symbole/space.svg`); PR-Sichtung `PR-SICHTUNG-2026-12-07-abend.md` |
| `vim-12` | larp main `54c5a3de1` (mimalloc #2100; #2007 ausgelassen: kollidiert mit unseren Pipeline-Arbeitern) + #2546 (DLSS Preset E auf Turing), #2563 (Dichte-Regler), #2469, #2478, #2479, #2505, #2514, #2544; Wasser #1418, #2410, #637 (nur Übersetzer-Teil, seine GPU-Dateien wären ein Rückschritt). Shader-Neubau |
| `vim-12.1` | Kurzschließen: `both_sticks_drag` auf dem Fahrersitz drückt beide Sticks nach innen, die Maus bewegt sie hoch/runter (`hotwire_sticks`); Spielordner 1080p nativ, `water_simulation_quality = high` |
| `vim-12.2` | Knack-Hinweis: die Symbole „linker Stick rechts“ (15) und „rechter Stick links“ (23) zeigen die `both_sticks_drag`-Tasten Q und E statt D und Maus (`prompts::hotwire_labels`, `mouse::hotwire_keys`; das Symbol-Movie wird einmal gemalt, also überall, wo diese Einzelrichtungen stehen); Spielordner 1280x720 intern, DLSS Qualität auf 1920x1080 |
| `vim-13` | larp main `2502e452a` (#484 opt-in, #1448/#1557 final, #1230 opt-in, #1825, #2761 …; ohne #2007 und #2772) + #2766 (opt-in `LARP_DEFER_RECORD`), #2776, #2694, #2264, #2818, #2640, #2689, #2029, #1423, #2577, #2811, #1962, #2712, #2784 (nur Leeren beim Frame-Reset), FSR-FG-Auto-/Rand-Fix (#2306/#2307). Shader-Neubau. Sichtung: `PR-SICHTUNG-2026-12-07-nacht.md` |
| `vim-13.1` | larp #2791 nur `dsp.rs`: Faltungs-Hall auf Arbeiter-Threads statt im Mischer-Thread (Opus-Teil weggelassen: wir dekodieren mit libopus); `LARP_DSP_REVERB=0` bleibt |
| `vim-14` | `LARP_DEFER_RECORD=worker` (4 Arbeiter) im Starter an: ~4 ms/Bild weniger ohne FG; larp #1444, #2335, #676 (`LARP_RT=off` opt-in), #2814 (opt-in); Fallen-Zähler je Befehlsart (`console_insn.rs`). Gemessen ohne Gewinn, nicht drin: Zweige `vim-14-shader` (#2691, #1967, #2805, #2692, #1968, #1965, #2088) und `vim-14-w32` (#772). Nacht-Messungen: `MESSUNG-2026-12-08-nacht.md` |

## VI-M 11 (2026-12-07 abends)

Moritz: alles von der Wunschliste plus die neuen larp-Sachen, ohne nachzufragen; ein Shader-Neubau
ist erlaubt, das Spiel danach gleich starten.

**larp main `76b227c38`** (41 Commits nach `018661f50`, Merge `2ef6ae13c`). Konflikte:
- `queue.rs`: unsere `VecDeque` und die wiederverwendete Warteschlangenliste behalten, die PIX-
  Operationen von #1675 dazu (`drain_held_with(all, queues, on_pix)`, `push_back`).
- `shadow.rs`: #1717 (eigene Kopien bis 1 MiB in geteilten Heaps, `ownedslab`) hinter unserer
  Pool-Weiche; Treffer im Slab zählen als Pool-Treffer.
- `rt.rs`: unser sortierter Cursor (`next_table`, gleiche Idee wie #2167) bleibt.
- `pipeline/make.rs`: unser Title-Job-Code, larps Kommentare zum Quad-Prewarm.
- `dsp`: larps neue Faltung (#1824, reelle FFT, `dsp/convolution.rs`, `dsp/fft.rs`) mit unserem
  Hall-Schalter `LARP_DSP_REVERB` und dem Überspringen stiller Blöcke (jetzt in
  `ConvolutionState::process`, Test `silence_skip_matches_the_always_convolve_path_through_the_tail`).
- `dstorage.rs`: unser sperrfreies Einreihen bleibt; #2231 (nicht gelaufene Mip-Lesungen landen
  als fehlgeschlagen) eingebaut: `Room::Closed(Command)`, `drop_unrun` bei geschlossener Queue in
  `try_enqueue`/`wait_for_room`, `Lanes::closed` sammelt die Ziele, `close_lane` meldet sie ohne
  Sperre.
- `playstation.rs`, Steuerungs-Doku: larps. Testmodule beider Seiten behalten.
- `larp-shader`: `ir/tests.rs` (unser) in `sources()` aufgenommen (larps neuer Test
  `sources_holds_every_source_but_the_data_entries_once`). Cache-Schlüssel neu durch #2233.

**PRs** (je ein Merge-Commit): #2266, #2267, #2214, #2337, #2338, #2402, #2258, #2284 sauber;
#2416 (unser Teil hatte `list7` und `SentOnce` schon; `keep_two` übernommen, doppelte
Submit-Schleife entfernt), #2263, #2269, #2165, #2252 (generisch über `Picks<T>`, neue Felder in
unserem `Default`; alle `by_watch`-Änderungen laufen über `take`/`put`, die den Index pflegen),
#2172 (Maus-Bilder in den Tastenhinweisen). Nachgezogen: `VIEWS.read()` (#2267 traf unseren
Deskriptor-Code), Testaufrufe mit `Seat::None` (#2258).
Nicht genommen: #2458 (XMA auf zwei Arbeiter: unser Dekoder ist anders gebaut, Pro-Audio-Klasse,
höchste Priorität gegen das Knistern; Umbau zu riskant), #2253 (Submit-Reihenfolge kollidiert mit
unserer), #2456 (Heap-Scatter per Compute-Shader ohne Schalter: Bildrisiko).

**Steuerung** (`mouse.rs`, `controls-vorlage.ini`):
- `both_sticks_drag = Q, E`: alle Tasten gehalten, dann ziehen beide Sticks mit der Maus
  (Kurzschließen), und Q/E lösen solange nichts anderes aus (`pair_held`, `masked_keys`).
- `wheel_panel = E`: bei offenem Waffenrad (`mousehook::refresh_radial_wheel_cache`) drückt E RB
  (nächster Reiter, wie larps Classic mit Mouse3 + Tab) statt Y.
- `view = M` (Karte; larps Doku: View ist die Karte, V war bei uns fälschlich „Kamera“).
- `left_stick_drag = MOUSE4`, `right_stick_drag = MOUSE5`.
- Aufheben der Waffe: nicht geklärt, welcher Knopf; mit den Tastenhinweisen zeigt das Spiel jetzt
  die Taste selbst.

**Schärfe**: `cardmem::default_drop_for` gibt eine Stufe nur noch bis 6 GB ab (vorher 8 GB). Mit
dem automatischen Budget (ein Drittel der Karte, 2406 MB) war das Budget ständig voll, die Karte
hatte 1,4 GB frei, und die Stufe weniger traf nur Nahes. `options.ini`: `stream_budget = 3072`.

**Symbole**: `LARP_PROMPTS=keys`, `LARP_PROMPT_MOUSE_ICONS=1` in `launch.ps1`. Neu
`crates/larp-game/src/prompts/svg.rs`: die Mausbilder aus `bin\symbole\*.svg` (Pfad-`d`, M/L/H/V/C/S/
Q/T/A/Z, Gerade-Ungerade-Regel), sonst die gezeichneten von #2172. VI-Ms Satz und
`make-symbole.py` in `tools/moritz/vim-paket/symbole`.

## VI-M 10.1 (2026-12-07)

Moritz nach dem ersten Spiel mit VI-M 10 (12:01 bis 12:41, rund 20 Bilder, 2 Hänger im Spiel; der
Shader-Neubau dauerte 40 Minuten): Shift sprang statt zu rennen, und er kam mit der Maus nicht mehr
aus dem Fenster. Er wollte die Steuerung von GTA V am PC, 1:1, soweit dieses Spiel sie hergibt.

- `controls-vorlage.ini` neu: die Standardtasten von GTA V am PC (Liste nach BisectHosting 2024,
  Samurai Gamers 2017) auf das Default-Pad-Schema des Spiels (A springt, L3 rennt, B duckt, X
  Nahkampf, Y benutzt/einsteigen). Shift L3, Leertaste A, Strg B, F/E Y, R und Mouse3 X, Q RB, Tab
  LB, C R3, Feststelltaste L3+R3, V Back, Pfeil hoch Handy, X/Z ohne Ersatz-Schuss/Zielen. Am
  Steuer E Hupe, H Licht, Q Radio, Leertaste Handbremse. Pilotensitz W/S Schub, A/D Gieren,
  Ziffernblock 8/5/4/6 Nicken/Rollen, Leertaste Feuer, G Fahrwerk. Nicht abbildbar: G Granate,
  Alt Figurenwahl, M Interaktionsmenü, Radio vor/zurück. Test `vim_template_has_gta_v_pc_keys`.
- `mouse.rs`: Esc lässt die Maus los (das Spiel bekommt Esc weiter als Pause), Esc noch mal holt
  sie zurück, außer auf der Karte; Fokusverlust, Klick und F6 vergessen den Esc-Zustand.
- Kein Eingriff in `crates/larp-shader`: der Shader-Vorrat bleibt.

## VI-M 10 (2026-12-07)

VI-M 9 plus larp main `018661f50` (v1.2.3, 117 Commits seit `c8cbcec70`) und sechs Eingabe-PRs.
Zweig `vim-10`, danach in `main`. **Der Shader-Übersetzer hat sich geändert** (larp #1769, #1679):
der erste Start baut den Vorrat am Menü neu (wie bei VI-M 6 und 8, etwa 50 Minuten).

Konflikte (rund 150 Stellen in 35 Dateien), Regel „larps Lösung gewinnt, außer unsere ist wirklich besser“:
- larps Endfassung statt unserer früheren Fassung desselben PRs: #1537 (`bufobj.rs`), #1477
  (`indirect.rs`, unser Viertel-Teilen der Dispatches wieder drauf), #1566 (`finals.rs`, ersetzt
  #1025), #1585 (`xma.rs`), #1602 (`heapfeed.rs`, ersetzt das ältere #936; #1256 wieder drauf),
  #1526 (`regions.rs`, ersetzt #868 und die O(1)-Teile dort; die Klemm-Korrekturen wieder drauf),
  #1629 (`waits.rs`, Spin-Park und Pro-Audio-Takt wieder drauf), #967 (`LARP_KEEP_WORLD_LOAD` ist bei
  larp jetzt opt-in; `launch.ps1` setzt `1`, wie VI-M es bisher hatte).
- Unsere behalten: Tonpfad (`apu.rs`, `audio.rs`, `dsp.rs`: Pro-Audio-Klasse, Knister-Fix, Stille
  überspringen; larps #1585-Teile dort nicht), `fread` und BCPack-Umbau, DirectStorage-Worker (larps
  #1549 nicht), das neuere #1122 (automatisches Streaming-Budget nach physischem Kartenspeicher), die
  Shader-Tabellen von VI-M 8 (#432 und #1691-Commit), die Bitset-Slotringe in `descriptor/host.rs`
  mit larps #1735-Korrektur hineingebaut, F1 neben F10 beim Loslassen der Maus (#1315), der Takt
  der Treiber-Hintergrund-Threads.
- Beide: `xmem.rs` (#727 geclusterte Seiten und #1491 Zählung; unser Typ heißt `PhysReservation`),
  `memory.rs`, `cardzones.rs`, `pipeline/make.rs` (unsere Warte-Statistik und larps `BLOCKED_US`).

Eingabe-PRs (je ein Merge-Commit): #1889 (Maustasten, deren Loslassen das Fenster nie bekam, werden
losgelassen), #1890 (Mauszeiger-Klemme zurück, wenn Windows sie fallen lässt), #1891 (opt-in
`smooth_movement`), #1954 (Leertaste springt auf Booten auch mit Tastatur-Fahren), #2151, #2152
(weniger Arbeit beim Abfragen von Tastatur und PlayStation-Pad). Nicht genommen: #2090 (unsere Suche
findet `data\7952987A\controls.ini` schon), #1721 (opt-in Blickmodell), #1871 (FOV, groß).

**Maus und Tastatur:** neu `tools/moritz/vim-paket/controls-vorlage.ini`, `paket.ps1` legt sie als
`controls.ini` in den Spielordner, wenn dort keine liegt. Inhalt: `keyboard_driving = 1` (am Steuer
W/S Gas/Bremse statt X/Z, Leertaste Handbremse), `vehicle_auto_center = auto`, Hupe G, Licht H, Radio
Q, langsam gehen G, linke Maus schlägt ohne Waffe, Flugtasten wie im Classic-Profil. Zu Fuß bleibt
larps Standardbelegung. Grund: Moritz, „im auto mit x vorwärts ist echt kacke“.

## VI-M 9 (2026-12-07, Nachtarbeit)

VI-M 8 plus die Nachtarbeit gegen die volle CPU (Zweig `cpu-nacht`). **Die Shader sind unverändert,
kein Neubau am Menü.** Moritz' Spielstand vorher gesichert in
`E:\gta6\VI-M-spielstand-sicherung\2026-12-07_00-35-vor-autotest`.

Was die CPU frisst, gemessen mit einem Stichproben-Profiler im Autotest (45 s, die 24 heißesten Threads):
**40 % der Stichproben liegen im Shader-Compiler des NVIDIA-Treibers (`nvgpucomp64.dll`)**, auf Threads
namens „D3D Background Thread 0 … 5". Der Treiber übersetzt im Spiel Pipelines im Hintergrund noch einmal
besser. Das kostete 1,75 Kerne, auf einem Prozessor, den das Spiel ohnehin ganz füllt (und wegen der
geteilten SMT-Kerne bremst es die Spiel-Threads daneben zusätzlich).

- **Neu, an ohne Schalter: Treiber-Hintergrund-Threads gezügelt** (`crates/larp-gpu/src/bgtame.rs`).
  Sobald das Menü durch ist (Ende des Pipeline-Halts), bekommen diese Threads die niedrigste Priorität
  und nur noch die letzten zwei logischen CPUs (ein Kern samt SMT-Zwilling). Die Arbeit läuft weiter,
  nur langsamer. Gemessen: Treiber-Threads 1,75 → 0,93 Kerne, das frei gewordene Stück geht an das Spiel.
  Bildzeit bei gleicher Szenenlast (8000 Draws): **frei 61,2 ms** (6 Läufe: 58,7 bis 64,2), **gezügelt
  57,9 ms** (3 Läufe: 57,1 bis 58,7), also rund 5 % schneller und gleichmäßiger. Bild unverändert
  (Screenshots alle 5 s). `LARP_D3D_BG=free` stellt es ab, `=idle` nimmt Leerlauf-Priorität (nicht
  besser gemessen), `LARP_D3D_BG_CPUS=N` gibt ihnen N CPUs.
- **Fat-LTO-Bau** (Profil `release-fat`, ein Codegen-Teil, wie larp PR #1657 vorschlägt): 3 bis 5 %
  weniger Bildzeit bei gleicher Last. Der Spielordner bekommt diesen Bau.
- `LARP_D3D12_BACKGROUND=off`: schaltet die Hintergrundarbeit des Treibers ganz ab
  (`SetBackgroundProcessingMode`). **Geht nur, wenn Windows im Entwicklermodus ist** (sonst
  `DXGI_ERROR_SDK_COMPONENT_MISSING` im Log); das ist Moritz' Entscheidung.
- Spin-Park aus #1657 (die `Sleep(0)`-Schleifen des Spiels parken nach 32 Runden): eingebaut, greift
  bei diesem Spiel aber praktisch nie (Zähler im Log). `LARP_SPIN0_PARK=0` stellt es ab.

Geprüft und kein Hebel: die `monitorx`/`mwaitx`-Stellen des Spiels (je ein kurzes Warten, danach
wartet das System; schon zu `pause` umgeschrieben), Kernzuteilung (`LARP_CORES`, alle Kerne gleich),
das heißeste Stück in larp selbst (Kopieren von Spielspeicher, 2 %, schon ein einzelnes `rep movsb`).
Die Ton-Threads des Spiels sind schon in Windows' Klasse für Ton-Threads (drei erkannt). Das Knacksen
hängt an der Gesamtlast.

**Hinweis aus dem Log:** Der Arbeitsspeicher läuft mit 2133 MT/s statt der möglichen 2667 MT/s (XMP im
BIOS aus). Bei einem CPU-begrenzten Spiel ist das ein echter Hebel, aber eine BIOS-Einstellung: seine
Entscheidung.

Gemessen mit `scratchpad\scripts\queue.ps1` (Autotest ab dem Spielstand, 5 min, Screenshot alle 5 s,
Thread-CPU ab Sekunde 230 für 60 s). Ein Fehler im Autotest-Skript ist dabei behoben: Ein Lauf ohne
Schalter hatte die Schalter des vorigen Laufs geerbt.

## VI-M 8 (2026-12-07)

VI-M 7 plus **larp PR #1691** (vom 6.12. spät abends, noch offen), nur sein Shader-Commit `45d120bf6`.
**Er ändert den Übersetzer, also baut der erste Start den Shader-Vorrat wieder neu (bei VI-M 6 waren es
48 Minuten am Menü).**

Was er tut: Neun Rechen-Shader, für die es keinen Ersatz-Shader gibt, wurden auf Karten mit 32er-Wellen
(NVIDIA, also seine RTX 2080 Super) bisher nur näherungsweise übersetzt, jede Hälfte einer 8 x 8-Kachel
für sich. Die obere und die untere Hälfte einer Kachel entschieden dann verschieden; larp nennt das
Ergebnis „coarse reflection and lighting squares". Das passt zu Moritz' eckigen Blöcken, die hin und
her springen. Jetzt genau übersetzt:

- `CS_GenerateShadowMasks` und `_Raytraced` (die Schattenmasken selbst),
- `CS_DeferredFallback_Fallback`, `_BVH`, `_Voxels` (Licht aus den Sonden),
- `CS_Gather`, `CS_Gather_Reference`, `CS_ResolveVBuffer_Voxels`,
- `CS_ClusterLightsWorldSpaceIntensityBased` (gebündelte Lichter),
- `CS_IrradianceCache_Shade`: ein weiterer Sprung wird von der ganzen Welle genommen,
- `CS_TV_Tiled` (das Wasser-Programm): Lesezugriffe von Bahnen, die gar nicht dran sind, laufen nicht
  mehr mit Zufallsadressen. Ob das die bunten Kanten vor Wasser bessert, zeigt erst der Test.

Beim Einfügen: Die gekachelten Schattenprogramme bleiben so, wie #432 sie in VI-M 6 gelöst hat (larp main
führt sie noch als `LanePairs`, der PR setzt darauf auf). `TV_Tiled_LocalLights` stand schon in der
Tabelle (aus dem Wasser-Fix `c99955ef6`), der doppelte Eintrag ist weg. Der zweite Commit des PRs (TAA
und Kamerazittern unter DLSS/FSR) ist nicht dabei: Er ändert Moritz' Bildeinstellungen.

**Geprüft.** Tests (00:40, Spiel zu): 792 bestanden, 0 durchgefallen, 37 ausgelassen; Clippy 90 Hinweise
(108 mit allen Features), kein Fehler, keiner auf neuen Zeilen. `larp.exe` SHA-256 `4e99e518…`.

## VI-M 7 (2026-12-07)

Alles, was nach VI-M 6 noch offen war und sich ohne Risiko einfügen ließ, dazu larps Stand von kurz vor
Mitternacht. **Kein Shader ist geändert, der Vorrat von VI-M 6 gilt weiter, der Start bleibt kurz.**

- larp main `c8cbcec70`: #1683 (Speicherverwaltung der Texturseiten ohne neue Liste pro Durchgang),
  #1615 und #1613 (nur Messzeilen mit `LARP_CARD_TIMES`).
- #1432: Die Hilfs-Threads, die Speicher vergleichen und kopieren, holen sich ihre Arbeit in Stücken
  ohne Sperre pro Auftrag. Unsere Regel, wie viele Threads geweckt werden (`LARP_WIDE_SMALL`), bleibt.
- #1585, nur der Dekoder (`xma.rs`): Der Ton-Dekoder liest Bits und rechnet die Rücktransformation
  schneller, ohne Speicher vom System zu holen. Der Rest des PRs (apu, audio, dsp, BCPack, Dateien)
  überschneidet sich mit #1143, #654, #722, #1354 und #998, die wir schon haben, und bleibt draußen.
- #1662 (Textur-Entkacheln ohne neue Puffer pro Scheibe), #1700 (Shader-Bytecode nur einmal lesen).
- #1629: Auf Wunsch warten die Arbeits-Threads des Spiels erst kurz aktiv, bevor sie schlafen
  (`LARP_WAIT_SPIN_US`, aus). Zeile zum Probieren steht in `launch.ps1`.
- #1611: Karten ohne großes BAR (seine RTX 2080 Super) bekämen eine zweite Kopie der Konstanten im
  Kartenspeicher. Ihm fehlt CPU, nicht Busgeschwindigkeit, und die Kopie kostet Arbeit pro Liste:
  `launch.ps1` stellt es ab (`LARP_SCRATCH_ON_CARD=0`), der Weg ist damit der von VI-M 6.
- Klein: #1574 (Messzonen), #1639 und #1671 (genauere Zähler im Log), #1656 (`LARP_UPSCALER=0`).

Angesehen und draußen gelassen, mit Grund:

- #1448: dieselbe Absicherung steht schon im Code (`fae038a68`, „defer host retirement").
- #1501: älter als die Speicherverwaltung in 64-KiB-Blöcken aus larp main; müsste neu geschrieben werden.
  Die Wartezeit, die er spart, zeigt sein Log nicht.
- #1602: ändert die Heap-Fütterung, das Gebiet der fehlenden Flächen von VI-M 3.
- #1400, #1526, #1555, #1566: sperrenfreie Umbauten der heißesten Nachschlagewege. Sie kollidieren mit
  ihren eigenen Vorgängern, die wir schon haben (200 bis 1100 Zeilen Konflikt je Datei). Von Hand
  zusammengesetzt wäre das ungeprüfter Nebenläufigkeits-Code.
- #1657 (neu, 20 Dateien): der große PR für die CPU-Wege. Der aussichtsreichste gegen das Ruckeln im
  Gefecht, aber er kollidiert in fünf Kerndateien. Abwarten, bis larp ihn übernimmt.
- #1690: Fix für NVIDIA unter Linux (Vulkan). Unter Windows müssen die Schalter einer Aktualisierung
  zu denen des ersten Baus passen; der Fix nimmt einen weg.
- #1652: zwei Grafikbefehle, die das Spiel laut seinen Logs nicht ruft. #1641: nur nach einem Absturz
  eines Threads von Belang. #1410: nur Tests. #1344, #1640, #1642, #1643: nur mit
  `LARP_PIPELINE_WAIT_MS`. #481, #1684, #1686, #1544, #1549: kollidieren mit #667, #998, #1522, #1552.
  #1663: nur 4K. #1679: Feinschliff ohne Wirkung. Rest: Controller, Sprachausgabe, Doku, Übersetzungen.

#1691 ist in VI-M 8.

**Geprüft.** Tests (00:12, während Moritz VI-M 6 spielt): 788 bestanden, 37 ausgelassen, 1 durchgefallen:
wieder einer der Zeitmess-Tests in `host::meter_tests`, die nur unter voller CPU kippen (bei VI-M 6 am
Menü liefen alle durch). Die neuen Tests von #1432 rufen den Pool jetzt mit unserer Signatur
(`wide_with(false, ..)`). Clippy: 90 Hinweise (108 mit allen Features), kein Fehler, keiner auf Zeilen,
die seit `vim-6` neu sind. `larp.exe` SHA-256 `500ad5d0…`, liegt in `target\vim7\`; in den Spielordner
kommt sie mit `paket.ps1`, sobald das Spiel zu ist.

## VI-M 6 (2026-12-06)

Moritz' Lauf mit VI-M 5 (22:04 bis 22:40): gut spielbar, die Zeile `holds no view` fehlt, 15 bis 21
Bilder je nach Last. Geblieben sind Shader-Fehler: eckige Schattenblöcke, die hin und her springen
(Bilder: Hauswand, Teppich, Boden unter der Figur), und die bunten Kanten vor Wasser. Im Gefecht fällt
es auf 10 bis 13 Bilder, ohne langen Einzelruckler im Log (kein `hitch:` über 400 ms, keine Pipeline
wird gebaut): Die Zeit „preparing" steigt von 8 auf 15 bis 29 ms, das ist CPU-Arbeit.

VI-M 6 nimmt deshalb die Shader-Korrekturen. **Jede Änderung an `crates/larp-shader` ändert den
Schlüssel des Shader-Vorrats: Der erste Start baut am Menü rund eine Stunde.** Darum alles, was an
Shadern sinnvoll ist, in einem Schritt:

- larp main `56e8ad001`. Darin larps eigener Stapel für v1.2.0 (PR #1505, „Cache: FULL"): #1042, #1043
  (Raytracing), #1198, #1033 (ganzzahlige Ansichten für Schatten- und Raster-Kacheln), #1347, #1006,
  #1293 (ganzzahlige Texturzugriffe), #1249 und #1090 (hatten wir schon), #1092, #1140, #780 (schnellerer
  Übersetzer, gleiche Ausgabe). Dazu aus main: #1576, #1587 (weniger Arbeit pro Bild), #1525
  (DualSense), #1563 (Einstellungen exportieren), #1507 (`LARP_COPY_MEMO`, nur auf Wunsch).
- #432: die gekachelten Schatten-Programme (`CS_ShadowRenderTiledCascades*`, Haar) werden auf Karten
  mit 32 Lanes genau übersetzt. Zielt auf larp Issue #391, die eckigen Blöcke auf NVIDIA.
- #1418: drei Ersatz-Shader rechnen nicht mehr mit ungültigen Zahlen weiter (larp Issue #577, die
  farbigen Kanten; dort von einem Nutzer mit RTX 5070 als behoben gemeldet).
- #1582: Ersatz-Shader ohne Debug-Daten.

Entscheidungen beim Zusammenführen:

- `shaders/replace/191ecaed66eea3b1.compute.hlsl`: unsere Fassung bleibt (die Kachelliste als
  `RWBuffer<uint>`, aus #730), main liest sie als `float4` mit Umdeutung.
- `watch.rs`: larps #1587 statt des Deckungs-Index, den wir aus einem älteren PR trugen
  (`watch/ahead.rs` ist entfernt). Beide lösen dasselbe.
- #1493 wieder heraus: main stoppt das Rütteln der Pads beim Beenden mit #1525 auf eigene Art.

Wenn die eckigen Schatten bleiben: larps Ausweg für NVIDIA in `data\7952987A\settings.ini`:
`directional_screen_space_shadow_quality = 0`, `rt_directional_shadows = low`,
`shadow_soft_shadows = low` (bei ihm stehen alle drei auf `default`).

Noch offen, ohne Folgen für den Shader-Vorrat (können später ohne neuen Neubau dazu): #1585 (Ton:
weniger Arbeit beim XMA-Dekodieren und im Hall, 5 Dateien mit Konflikten), #1611 (Listen-Zwischenspeicher
im Kartenspeicher für Karten ohne großes BAR, wie seine), #1602, #1574, #1629 und die großen Umbauten
aus dem Abschnitt VI-M 5. Shader-PRs, die bewusst draußen sind: die Leistungs-PRs am Übersetzer
(#1634 bis #1636, #1509, #1511, #1512, #1396; er hängt an der CPU, nicht an der Karte) und die Entwürfe
#1570, #1482, #457, #521.

**Geprüft.** Tests (2026-12-06, 23:43, Spiel im Menü): 773 bestanden, 0 fehlgeschlagen, 37 ausgelassen;
auch die Zeitmess-Tests. Clippy: 91 Hinweise (109 mit allen Features), kein Fehler; die drei Hinweise auf
seit `vim-5` neuen Zeilen stehen in larps eigenem Code (larp main), der vierte in `host_name.rs`, das
nach dem Herausnehmen von #1493 wieder larps Fassung ist. Erster Start 22:52: Shader-Neubau im Menü,
89 400 Pipelines, fertig um 23:40 (48 Minuten).

## VI-M 5 (2026-12-06)

VI-M 4 plus das, was am selben Abend bei larp dazukam und ohne Umbau unserer eigenen Teile passt.
VI-M 4 bleibt als Rückfall liegen: Marke `vim-4`, Zweig `vim-4-stable`, eigener Spielordner
`E:\gta6\VI-M-4-Stable` (exe `6A80ADE6...`, seine Einstellungen und Spielstände, Quelltext als
`quelltext-vim-4.zip`).

An `crates/larp-shader` und `shaders/` ist nichts geändert: Der Shader-Vorrat gilt weiter, der Start
bleibt kurz.

**Neu.**

- larp main `ed3d31d0a`: #1492 (dasselbe wie #959), #1011 (kleine Leistungsanzeige), #1279
  (`LARP_TEXTURE_AT_CACHE`, nur auf Wunsch), #1438, #1458.
- Arbeit pro Bild: #1557 (gleiche Zustands-Aufrufe an die Karte fallen weg), #1537 (Puffer nachschlagen
  ohne Sperre), #1419 (Lesen eines Descriptor-Eintrags wartet länger im Kreis, bevor es 1 ms schläft),
  #1541 (keine Eingabe-Statistik ohne Debug-Log).
- Speicher: #1534 (Grenzen für mehrere Zwischenspeicher), #1513 (Descriptor-Vorräte beendeter Threads
  werden freigegeben).
- Dateien: #998. Das Spiel öffnet seine Dateien ohne den Windows-Dateicache; jetzt gehen Lesezugriffe
  hindurch, Windows liest voraus und bedient Wiederholungen aus dem RAM. `LARP_FILES_BUFFERED=0` stellt
  es ab.
- Bild: #997. 3D-Texturen, die Shader als `R32_UINT` schreiben, werden über ihre Kopie gelesen statt
  über einen Format-Wechsel derselben Textur (1,80 gegen 0,42 ms in einem Compute-Schritt beim Autor).
  `LARP_CAST_VOLUMES=1` stellt den alten Weg her.
- Klein: #1552 (Statuszeile nennt gebaute Pipelines und Wartezeiten), #1538 (Mauszeiger weg im reinen
  Gamepad-Betrieb), #1522, #1493, #1531 (Tests), #1234 (`LARP_NVIDIA_LUT_FRESH_PSO`, nur auf Wunsch).

**Nicht in VI-M 5**, obwohl gewünscht („alle, die fehlen"):

- #1400, #1432: bauen den Vorrat der „wide"-Arbeiter in `shadow.rs` um. Dort steht unser eigener Umbau
  (`wide_small`, Zahl der Threads, gezieltes Wecken). Drei Umbauten derselben Warteschlange von Hand
  ineinanderzuschieben braucht Ruhe und einen Spieltest.
- #1501 (xmem): greift in die Sperr-Reihenfolge beim Einblenden von Spielspeicher, wo unsere Änderungen
  aus #1162 und der Cluster-Korrektur stehen.
- #1448: bringt den Schutz aus #1421 in anderer Form mit und baut den Present-Weg um (dort hat #1230
  das schwarze Fenster gemacht).
- #1410, #1526, #1555, #1566: Umbauten der Nachschlage-Wege (Descriptor-Heap, Regionen, Pieces,
  Finals) auf Sequenz-Sperren, 7 bis 14 Konfliktstellen je Datei gegen ältere PRs derselben Art, die
  wir schon haben. Ein Fehler dort zeigt sich als seltener Absturz oder falsches Bild.
- #481 (Pipeline-Blobs schneller laden): 11 Konfliktstellen, 8 davon in `make.rs` in unserer
  Auslass-Regel. #1344: von unserer Auslass-Regel abgedeckt. #1508: dasselbe wie #1485.
- #1544, #1549 (DirectStorage): gegen unsere eigenen DirectStorage-Änderungen.
- Der Shader-Stapel #1505 (larps eigener für v1.2.0, „Cache: FULL") und #1509, #1511, #1512, #1570:
  jeder kostet den einstündigen Neubau am Menü. Geplant als eigener Schritt, den man über Nacht am
  Menü stehen lässt.
- Nicht gewollt: #1572 (5K), #1558 (DLSS-Übergabe an Streamline, Frame Generation ist aus), #1563,
  #1561 (Menü), #1553 (mimalloc, nur beim Bauen wählbar), #1507, #1491 (nur auf Wunsch), #1564, #1560,
  #1307 (Entwürfe).

**Geprüft.** Bau ohne Warnung. Tests: alle bestanden bis auf jeweils einen der sieben Zeitmess-Tests in
`host::meter_tests` (jedes Mal ein anderer; sie stellen zehn Bilder als eine Sekunde dar und zählten
neun, weil nebenher das Spiel die CPU füllte). Ohne laufendes Spiel wiederholen:
`cargo test --release -p larp-gpu --lib meter_tests`. Clippy mit und ohne `--all-features`: 87 und 105
Hinweise, keiner auf einer seit `vim-4` neuen Zeile. Kein Start durch mich.

**Bekannt, nicht von uns.**

- Bunte Klötzchen an Kanten vor Wasser bei Dämmerung und Nacht (Bild von Moritz, 2026-12-06): larp
  Issue #577, offen. Dort gefunden: Wasserpixel direkt neben einem Vordergrund-Pixel, geschrieben vom
  ersten Tiled-Lighting-Draw; bei einem Nutzer weg mit „Volumetric full resolution" = on (F1-Menü,
  `volumetrics_raymarch_resolution_unclamped`), bei einem anderen nicht. Kostet Grafikkarte.
- Knistern im Ton: im selben Issue („when the game asks for more CPU power"). Die Korrekturen #654,
  #722, #1143 sind seit VI-M 3 drin. Am 2026-12-06 lief während seines Spiels mein Testbau im
  Hintergrund (21:31 bis 21:38, niedrigste Priorität); ob das Knistern davon kam, ist offen.
  Zum Probieren: `LARP_DSP_REVERB=0` (Hall aus, spart Arbeit auf dem Ton-Thread, ändert den Klang).

## VI-M 4 (2026-12-06)

VI-M 3.1 zeigte nach etwa einer Minute im Spiel schwarze und fehlende Flächen (Böden, Wände, Figuren,
Wasser) und lief langsamer als VI-M 2. VI-M 4 hat das Bild wieder und bringt den Umbau für
Intel-Prozessoren.

**Was es nicht war** (drei Läufe von Moritz mit VI-M 3.1, je mit Bildern):

| Lauf | Einstellung | Ergebnis |
|---|---|---|
| 20:28 | Texturbudget 2000 MB, Kartenbudget 6144 MB (aus VI-M 3) | kaputt, 45 Mio. abgelehnte Anforderungen in 60 s |
| 20:45 | nur Kartenbudget 6144 MB (Automatik gibt dann 2048 MB) | kaputt, 55 Mio. in 60 s |
| 21:00 | wie VI-M 2: keine Budgets (Automatik 2406 MB) | kaputt, 34 Mio. in 60 s |
| 21:13 | der eigene Topf des Spiels, 3977 MB | kaputt, **keine** abgelehnte Anforderung |

Die Budgets und der Platz im Texturtopf des Spiels sind es also nicht. Die Budgets, die VI-M 3
zurückgebracht hatte, bleiben trotzdem draußen: Es gilt wieder die Automatik wie in VI-M 2
(`data\7952987A\menu_style.ini` ohne die zwei Zeilen; die alten Stände liegen als `.vim1`, `.vim2`,
`.budget2000`, `.vim31-card6144` daneben).

**Die Spur.** In allen vier Läufen steht etwa eine Minute nach Spielbeginn einmal
`larp_gpu::draw: table entry: one its layout names holds no view, it is given the null slot`: Ein
Eintrag einer Descriptor-Tabelle findet seine Ansicht nicht mehr und liest den Null-Slot, also Schwarz.
Im Lauf von VI-M 1 steht die Zeile nicht. Den Weg dorthin (Ansichten nachschlagen, gestufte Ansichten
freigeben, Tabellen-Layouts, Draw-Zustände, die Einspeisung des Grafik-Heaps) haben in VI-M 3 neun PRs
umgebaut, alle als „weniger Arbeit pro Bild" ohne Messung des Autors.

**Behebung.** Diese neun sind wieder heraus, je ein eigener Commit:
#1260 (`titleviews.rs`, `safecopy.rs`), #1236 und #1197 (`descriptor/stage.rs`), #1227 (`draw.rs`,
`list.rs`), #1225, #1211, #1209 (`descriptor.rs`), #1169 (`tablefill.rs`) und die neuere Fassung von
#936 (`heapfeed.rs`; die ältere aus VI-M 2 bleibt). **Welcher der neun der Fehler ist, ist nicht
bestimmt.** Wer einen davon wiederhaben will: einzeln zurückholen (den jeweiligen Commit „taken out
again" zurücknehmen), bauen, eine Runde spielen, auf die Logzeile oben achten.

**Ergebnis** (Lauf 21:23 mit dem Stand von VI-M 4, Moritz: „Bild stimmt"): die Logzeile fehlt in über
drei Minuten Spiel; 13 bis 16 Bilder bei 6000 bis 8000 Draws (VI-M 3.1 an denselben Stellen 9 bis 10),
21 bis 24 bei rund 2000 Draws. Der Texturtopf ist mit 2406 MB weiter voll (12 bis 17 Mio. abgelehnte
Anforderungen in 60 s); ob das bei VI-M 2 auch so war, ist unbekannt, weil die Zeile aus #631 dort
fehlte. Die Karte hatte 4,3 bis 4,5 von 7,2 GB belegt: Platz für ein höheres Budget ist da, das wäre
der nächste Versuch (`options.ini`: `stream_budget = 3000`).

**Neu in VI-M 4.**

- larp main `8a8475301` (rund 20 Commits nach v1.1.12): #1277 (Varianten mit Maske warten nicht mehr
  auf ihr Budget; in `make.rs` vor unsere eigene Auslass-Regel gesetzt), #1278, #1070 jetzt aus main,
  #1329 (Swap Chain neu, wenn das Fenster zerstört wurde), #1380, #1250, #1000, #983 und kleine
  Korrekturen beim Lesen von Schaltern.
- **Intel-Umbau:** #1386 und #1439. Das Spiel benutzt Befehle, die es nur auf dem Prozessor der
  Konsole (AMD Zen 2) gibt: `clzero`, `insertq`/`extrq`, `monitorx`/`mwaitx`, `clwb`. Auf dem i5-10400F
  löste bisher jeder davon eine Ausnahme aus, die die Schicht abfing und nachbildete. #1386 schreibt
  sie beim Laden in gewöhnlichen Code um (im Lauf 21:23: 10 Null-Schleifen, 17 `insertq`, je 2
  `monitorx`/`mwaitx`, 6 `clwb`), #1439 macht den verbleibenden Abfangweg billiger.
  `LARP_PATCH_CONSOLE_INSNS=0` stellt das Umschreiben ab.
- Arbeit pro Bild: #1447 (Abschicken), #1459 (Ansichten von Zielen je Thread gemerkt, Sendungen
  zusammengelegt), #1437, #1485 (doppelte Barrieren fallen weg), #1444, #1477.
- Speicher: #1450 (Windows verdrängt Bildpuffer und Ziele zuletzt, `LARP_RESIDENCY_PRIORITY=0` stellt es
  ab), #1486, #1403, #1434, #1436.
- Fehlerbehebungen: #1421 (ein Objekt wird nicht mehr freigegeben, während eine Sendung an die Karte
  gerade zusammengestellt wird), #959 (die Queue beantwortet Anhalten und Fortsetzen; die Warnung
  `method: not implemented ... slot=0xb8` war das), #1416, #1440, #1354.

**Nicht in VI-M 4.**

- #1413: lässt Pipeline-Blobs aus, wenn seine Schreib-Warteschlange voll ist. Beim großen Neubau am
  Menü (Zehntausende in einer Minute) wären das Lücken im Vorrat, die der nächste Start neu baut.
- #1430: dasselbe wie #1485, das schon drin ist.
- #1400, #1410, #1432, #1344: Konflikte mit unserem Stand, und #1410 greift wieder in den Weg der
  Ansichten ein. Erst einzeln und mit Spieltest.
- Die Übersetzer-PRs (#1347, #1353, #1396, #1465, #1293 und die neuere #637): Jeder ändert den
  Schlüssel des Shader-Vorrats, das kostet den einstündigen Neubau am Menü. Eigener Schritt.
- VI-M-Exp wird nicht weitergeführt (Moritz, 2026-12-06). Zweig, Arbeitsordner und Spielordner bleiben
  liegen.

**Gelernt.** 39 ungeprüfte PRs in einer Version lassen sich hinterher nicht mehr auseinanderhalten.
Ab jetzt kleine Stapel, dazwischen ein echter Start. Für Läufe ohne Hand gibt es `LARP_INPUT_SCRIPT`
(ein Gamepad nach Skript, `crates/larp-hle/src/modules/gameinput/script.rs`).

## VI-M 3.1 (2026-12-06)

VI-M 3 zeigte nur ein schwarzes Fenster: kein Bild, kein Menü auf F1, keine Werte auf F9, kein
Fortschrittsbalken. Das Spiel selbst lief (60 Bilder im Fenstertitel, Pipelines wurden gebaut).

- **Ursache:** larp PR #1230 (`56addfbb4`, „skip submitting untouched empty command lists"). `submit()`
  lässt seitdem jede Liste aus, für die `HostList::untouched()` gilt. `untouched()` kennt nur, was über
  die Titel-Aufrufe aufgezeichnet wird (aufgeschobene Schritte, benannte Texturen). Die eigene Liste des
  Present (`Host::present`: Kopie des Bildes in den Back Buffer, Ebenen, Einblendungen) wird direkt auf
  der D3D12-Liste aufgezeichnet und galt deshalb als leer. Sie wurde nie ausgeführt, der Back Buffer
  blieb schwarz. Der PR hat am selben Tag selbst eine Korrektur bekommen (`994349a3c`), die das nicht
  betrifft.
- **Behebung:** `56addfbb4` zurückgenommen. #1230 steht jetzt unter „Nicht übernommen".
- **Wie gefunden:** Stichproben am laufenden Spiel (`threads.ps1`, `rip.ps1` im Scratchpad: Namen,
  Priorität und Befehlszeiger der Threads, mit der PDB zu Quellzeilen aufgelöst), Bildschirmfoto (alle
  Punkte des Fensters 0), dann der Weg des Present im Code.
- **Kein Fehler, aber lang:** der erste Start. Die Übersetzer-Änderungen (#637, #773, #1033 und die
  Schatten-Korrektur von v1.1.12) ändern den Schlüssel des Shader-Vorrats, also wird alles neu
  übersetzt, und wo sich der übersetzte Code ändert, baut der Treiber die Pipeline neu. Gemessen: 12
  Arbeiter, 8 bis 10 Kerne, davon 61 % im Compiler des Treibers (`nvgpucomp64.dll`), 10 % im Übersetzer.
  Zuerst kommt die schwere Familie (übersetzt 300 bis 400 KB je Shader, rund 700 Pipelines, etwa 1 pro
  Sekunde und 7 Kern-Sekunden je Stück), danach gehen Zehntausende in einer Minute durch, der Rest
  wieder mit 4 bis 15 pro Sekunde. Das Original-larp hatte mittags dasselbe Muster (13:09 bis 13:28
  langsam, 13:29 bis 13:35 rund 55.000 Stück). Jeder künftige Eingriff in den Übersetzer kostet diesen
  Neubau wieder: nur mit Grund.
- Im Paket fehlt `bin\SDL3.dll` (larp meldet es als Warnung; ohne sie kommen Controller nur über XInput).
  Das war im Paket von v1.1.8 auch so.

## VI-M 3 (2026-12-06)

Nach dem Spieltest von VI-M 2 (ein Lauf, 40 Minuten, Series-S-Modus). Moritz: weniger Hänger als
vorher, dafür im Ganzen etwas weniger Bilder.

**Was das Log von VI-M 2 zeigt** (`play-2026-12-06_18-16-04-series-s.log`):

| | VI-M 1 (17 min) | VI-M 2 (40 min) |
|---|---|---|
| lange Bilder (`hitch:`) | 44 | 12, davon 6 beim Laden |
| davon mit Warten auf eine Pipeline | 23 | 1 (beim Laden, 1,9 s) |
| längstes Bild im Spiel | bis 11,2 s (beide Läufe) | 4,3 s |
| Pipelines mit ausgelassenen Draws | – | 270, im Mittel 17 ms, 4 über 0,5 s, eine 6,6 s |
| Kartenspeicher im Spiel | 4,8 bis 5,5 GB | 6,4 bis 6,7 GB von 6,9 GB |
| im PC-Speicher geteilt | rund 1,1 GB | 1,1 bis 1,7 GB |
| Bilder bei 6000 bis 8000 Draws | 14,5 bis 15,6 | 13,0 bis 15,1 |

Der Fix gegen die Sekunden-Hänger wirkt. Die sechs langen Bilder, die im Spiel blieben, haben kein
Warten der Schicht (»no wait of ours noted« oder `CardWait` 100 ms), und die Karte war in der Zeit
fast voll. Der Unterschied zu VI-M 1 beim Speicher ist das Texturbudget: VI-M 1 lief mit 2000 MB
aus dem Startmenü, VI-M 2 mit der Automatik aus #1122 (2406 MB auf dieser Karte).

**Was VI-M 3 ändert.**

- larp main `0890fd300` (v1.1.12) eingemischt: Schatten-Shader auf NVIDIA wieder ersetzt (#1265),
  #1256, #1162, #1240, #1200, #1202, #1122 jetzt aus main, MFG-Entsperrer gehärtet.
- Im Spielordner stehen wieder Moritz' Werte aus dem Startmenü: Texturbudget 2000 MB, Kartenbudget
  6144 MB (`data\7952987A\menu_style.ini`, aus der Sicherung `.vim1`; der Stand von VI-M 2 liegt
  als `.vim2` daneben). Das sind die zwei Werte, die zwischen VI-M 1 und 2 den Kartenspeicher bewegt
  haben. Ohne die zwei Zeilen gilt die Automatik.
- 39 PRs eingemischt, alle ohne Schalter an, wenn nicht anders gesagt:
  - Ton: #654 (Ton-Threads in der Klasse »Pro Audio«, `LARP_SOUND_THREADS=0` stellt es ab),
    #722, #505 (nur der Schalter `LARP_DSP_REVERB=0`).
  - Speicher: #1256 (schon in main), #631 (Logzeile zu abgelehnten Anforderungen).
  - Bild: #1249, #349, #1090, #637, #392.
  - Arbeit pro Bild: #1161, #1169, #1183, #1194, #1197, #1200, #1202, #1209, #1211, #1225, #1227,
    #1236, #1260, #1278, #1279, #1070, #1073, #995. Nur als Schalter (aus): #1280, #773.
  - Neuere Fassungen schon enthaltener PRs: #936, #996, #999, #1014, #1025, #1033, #1064, #1065.
- Weggelassen: #519 (der neuere #637 desselben Autors deckt es ab), #771 (Schalter, kollidiert mit
  #1280), #403 (anderer Ansatz als der Code, der in `mips.rs` schon steht; erst lesen).

**Offen.** Nichts davon ist gespielt. Ob 2000 MB das Tempo von VI-M 1 zurückbringt, zeigt erst der
nächste Lauf (Zeilen `hitch:` und der Kartenspeicher darin). Die Texturprobleme aus VI-M 1 können mit
2000 MB zurückkommen: dann ist der Mittelweg ein Wert dazwischen. Der Fehler `larp_gpu::regions` stand
auch im Lauf von VI-M 2 einmal im Log; #392 zielt darauf.

## VI-M 2 (2026-12-06)

Nach dem ersten Spieltest von VI-M 1 (zwei Läufe, 48 und 17 Minuten, Series-S-Modus, 15 bis 16 Bilder).

**Was die Logs zeigen.** Die Zeile `hitch:` aus VI-M 1 nennt für jedes lange Bild den Grund:

| | Lauf 1 | Lauf 2 |
|---|---|---|
| lange Bilder (ab 0,4 s) | 146, zusammen 188 s | 44, zusammen 89 s |
| davon mit Pipeline-Bau | 90, zusammen 140 s | 23, zusammen 58 s |
| ohne Pipeline | Menü-Umstellungen (Upscaler, Zwischenbilder) | ebenso, 21 Stück |

Ein typischer Hänger im Spiel ist **eine einzige** Grafik-Pipeline, die 2 bis 5 s braucht, im Feuergefecht
bis 11 s. Der zeichnende Thread des Spiels baut sie selbst oder wartet auf einen Arbeiter, der sie baut.
Der Prozessor steht dabei auf 95 bis 98 %, und larps Arbeiter laufen im Spiel unter normaler Priorität:
Sie kommen kaum dran, während das Spiel auf sie wartet. Nicht die Ursache: die Platten (beides SSD), die
Größe des NVIDIA-Caches (973 von 1024 MB, wächst), der Shader-Heap (2048 MiB gesetzt). Die behaltenen
Pipelines aus VI-M 1 wirken (Lauf 2 hat 3028 Stück im Menü geladen); die Hänger sind die, die in dem Lauf
zum ersten Mal vorkommen.

**Was VI-M 2 dagegen tut.**

| Was | Schalter (Wert stellt es ab) | Wo |
|---|---|---|
| Ab 90 s im Spiel wartet ein Zeichenaufruf höchstens 6 ms pro Bild auf seine Pipeline und wird sonst ausgelassen, bis sie fertig ist (längstens 20 s, dann wartet er doch). Compute-Pipelines und das Einbacken der Haut warten immer. | `LARP_PIPELINE_WAIT_MS=0`, `LARP_PIPELINE_DROP_AFTER_S`, `LARP_PIPELINE_DROP_GRACE_MS` | `larp-gpu` `pipeline/make.rs` |
| Der Arbeiter, der eine Pipeline baut, auf die ein Zeichenaufruf wartet, läuft über den Threads des Spiels; baut er sie schon, wird er hochgestuft. | `LARP_PIPELINE_ASKED_PRIORITY=below` | ebenda (`asked_level`, `hurry`) |
| Zwei Arbeiter nur für solche Pipelines, damit keine hinter dem Hintergrund-Bau ansteht. | `LARP_PIPELINE_ASKED_WORKERS=0` | ebenda |
| Einblend-Varianten (Quad-Maske) werden nicht abgewartet, das Objekt wird solange ohne Maske gezeichnet (larp PR #1075, in VI-M ohne Schalter an). | `LARP_QUAD_NO_WAIT=0` | ebenda |
| Log: `pipeline: its draws are skipped ...` und `pipeline: made after ...` für jede ausgelassene Pipeline; die `hitch:`-Zeile zählt mit. | | `make.rs`, `stall.rs` |

Der Preis: Ein Objekt, dessen Pipeline fehlt, erscheint später statt dass das Bild steht. larp wartet mit
Absicht auf alles, weil ausgelassene **erste** Bilder der Welt Dinge kaputt lassen können, die das Spiel
einmal aufbaut (Haare, Himmel, Lichter). Deshalb gilt das Auslassen erst 90 s nach dem Aufbau der
Render-Phasen. Sieht etwas dauerhaft falsch aus: `LARP_PIPELINE_WAIT_MS=0` in `bin\launch.ps1`.

**Ton.** Drei Dinge zusammen:

- larp PR #1143: Die Threads des Spiels rechnen wie auf der Konsole ohne Denormalzahlen (FTZ/DAZ).
  Ausklingende Stimmen und Hall werden sonst zu Denormalzahlen, die 10- bis 100-mal langsamer rechnen;
  der Mixer verpasst dann seine 5-ms-Blöcke und es knistert, je länger die Sitzung, desto mehr. Dazu
  keine Speicheranforderungen mehr im Ton-Pfad.
- libopus aus dem Victory-Fork (`VICTORY_OPUS_NATIVE`, hier `LARP_OPUS_NATIVE`, ohne Schalter an): Die
  Opus-Dekodierung läuft auf dem Ton-Thread des Spiels und war dort ein Viertel der Arbeit. libopus hat
  SSE- und AVX-Pfade, der Rust-Dekoder nicht. Der Bau braucht CMake (`build.ps1` kümmert sich darum).
- `LARP_DSTORAGE_PRIORITY=-1` im Startskript: Die zwölf Lade-Threads laufen eine Stufe unter dem Spiel.
  Im Victory-Fork (R25b) war das der Schritt, nach dem der Ton sauber war.

**Texturen.** larp PR #1122: Ohne eigenes Budget nimmt das Spiel auf Karten unter 10 GB ein Drittel des
Kartenspeichers als Stream-Budget (hier etwa 2300 MB statt 3977). In Lauf 1 (kein Budget) war die Karte
voll (6,4 bis 6,6 von 6,9 GB, dazu 1,1 GB ausgelagert), in Lauf 2 (2000 MB und Kartenbudget 6144 aus dem
Startmenü) blieben 1,4 bis 2 GB frei und Texturen kamen und gingen. Beide Werte sind aus
`data\7952987A\menu_style.ini` entfernt (Sicherung `menu_style.ini.vim1`), es gilt die Automatik. Ob das
das Nachladen bessert, ist **nicht gemessen**.

**Sonst.** larp main v1.1.11 (52 Commits seit v1.1.8: unter anderem DLSS-Verlauf wird nach ausgelassenen
Bildern zurückgesetzt, das TAA des Spiels läuft nicht mehr doppelt neben DLSS/FSR, offiziell behaltene
gezeichnete Pipelines, eingebauter MFG-Unlocker). PR #1198 (Schatten-Shader liest die Kaskaden-Liste als
Ganzzahl). Vorlage `settings-vorlage.ini` für einen neuen Datenordner: Bewegungsunschärfe und
Zwischenbilder aus, 1664x936, Upscaler „performance“, Reflex „boost“.

**Angesehen und nicht übernommen.** #1074 (mehrfaches Auslassen: deckt die Gnadenfrist von 20 s ab),
#1110 und #1173 (PipelineLibrary-Cache und Sammel-PR: groß, ohne Spieltest nicht zu beurteilen), #1234
(LUT-Workaround, nur auf Wunsch), #1240, #1219, #1109, #1165, #1162, #1161, #1171, #1090. Fremde Werkzeuge:
„SCSKiller“ füllt den Treiber-Cache von PC-Spielen vor dem Start; für larp bringt es nichts, das macht
hier schon `LARP_PSO_PRECOMPILE`. Ein Werkzeug gegen das Ton-Knistern gibt es nicht.

**Offen.** Im Lauf 1 kam zweimal im normalen Spiel die Fehlerzeile `regions: a window of title memory
outside buffers is made partly over a buffer the GPU owns` (im larp-v1.1.8-Log nie). Verdacht PR #905,
nicht belegt; v1.1.11 hat die Diagnose dazu verfeinert. Zwischenbilder ziehen bei 15 Bildern Grundtempo
Schlieren, das ist dem Verfahren eigen. Alles in VI-M 2 ist kompiliert und getestet, **nicht gespielt**.

## Die zwei Probleme von larp v1.1.8

**Ruckler (17 bis 18 Bilder, dann kurz 4).** Im Log: alle 20 bis 40 s ein Bild von 2 bis 5 s, ohne dass
eine Pipeline in Arbeit gemeldet wird. Ursache im Code: larp baut Grafik-Pipelines im Menü, wirft sie
wieder weg (nur die Datei bleibt) und baut sie beim ersten Zeichnen neu, auf dem Thread, der zeichnet.
Auf NVIDIA ist das Laden aus der Datei ein voller Neubau, wenn der Treiber-Cache sie nicht mehr hat
(0,3 bis 3 s pro Stück). Dagegen in VI-M:

- Pipelines, mit denen frühere Läufe gezeichnet haben, werden im Menü gebaut und behalten (#435, in VI-M
  ohne Schalter an).
- Pipelines, die beim Laden der Welt entstehen, bleiben (#967).
- Einmal pro Treiber füllt das Menü-Warten den Shader-Cache des NVIDIA-Treibers (#966).
- VRAM: Texturen auf Karten bis 8 GB eine Stufe niedriger, dazu #1017 und #905.
- Im Log steht zu jedem Bild ab 400 ms eine Zeile `hitch:` mit dem Grund. Bleiben Ruckler, sagt das Log,
  welche Art es ist.

**Blockige Schatten.** Die gekachelten Schatten-Programme wurden für Karten mit 32 Lanes (NVIDIA) falsch
übersetzt. Korrigiert durch #432, #710, #714, #730, #716, #1033.

Beides ist **nicht im Spiel gemessen**. Kompiliert und getestet ist es, gespielt hat es noch niemand.

## Eigene Änderungen

| Was | Wo |
|---|---|
| F1 öffnet das Menü (F10 geht weiter) | `larp-hle` `gameinput.rs`, `mouse.rs`, `settings/menu.rs`, `locales/` |
| Menü und Tafeln schwarz mit Weiß statt Pflaume und Blau | `larp-hle` `settings/look.rs`, `larp-gpu` `overlay.rs` |
| PS-Symbole auch ohne Controller beim Start | `apps/larp` `run.rs` (`pick_prompt_style`) |
| `LARP_KEEP_USED` ist an, `0` schaltet ab | `larp-gpu` `pipeline/used.rs` |
| Texturdetail: Standard ist 1 Stufe runter bis 8 GB Karte | `larp-gpu` `cardmem.rs`, `larp-hle` `settings.rs` |
| Zeile `hitch:` im Log (`LARP_HITCH_MS`, 400) | `larp-gpu` `stall.rs` |
| Startskript, Paket-Skript | `tools/moritz/vim-paket/` |

Zum Texturdetail: larp senkt die Stufe über die Band-Wahl des Spiels für alle gestreamten Texturen. Eine
Ausnahme für Personen wie im alten Fork gibt es an dieser Stelle nicht (das Spiel sagt dort nicht, wem
die Textur gehört). UI und Ladebilder sind nicht gestreamt und bleiben voll. Wer volle Texturen will:
Menü F1, Texturdetail, „full“.

## Schalter zum Ausprobieren

Aus, weil sie Nebenwirkungen haben können. In `bin\launch.ps1` des Spielordners vorbereitet.

| Schalter | Wirkung | Risiko |
|---|---|---|
| `LARP_PIPELINE_DROP_AFTER_S=0` | Auslassen (seit VI-M 2 an) schon ab dem ersten Bild im Spiel, nicht erst nach 90 s | larp merkt an, dass ausgelassene erste Bilder Haare und Licht minutenlang falsch lassen können |
| `LARP_PSO_TITLE_JOBS=1` | Neue Pipelines im Spiel baut der Job des Spiels, nicht das Zeichnen | hängt an Adressen dieses Spiel-Builds, warnt im Log wenn sie nicht passen |
| `LARP_QUAD_PREWARM=1` | Einblend-Varianten aller Pipelines im Menü | längerer Start, mehr Speicher |
| `LARP_KEEP_USED_MAX=8192` | mehr behaltene Pipelines | etwa 120 MB RAM pro tausend |
| `LARP_D3D12_BACKGROUND=off` | Treiber übersetzt im Spiel nicht nach (VI-M 9) | braucht Windows-Entwicklermodus |
| `LARP_D3D_BG=free` | Treiber-Hintergrund-Threads nicht zügeln (Zustand bis VI-M 8) | langsamer |

## Übernommene larp-PRs

Stufe A, Schatten und Pipeline-Ruckler:

| PR | Titel |
|---|---|
| #432 | Shaders: the tiled shadow programs translate exactly on 32-lane hosts |
| #710 | Fix conflicting writes to shadow tile flags |
| #714 | Patch wave32 per-lane tile-list allocations in compute shaders |
| #730 | fix(shaders): bind the cascade tile list as R32_UINT |
| #716 | indirect: split oversized dispatches into four parts, not two (stale 16x16 tiles above 1440p render size) |
| #1033 | Fix scalar UINT UAV typing in the shadow classifier |
| #435 | pipelines: keep the graphics pipelines earlier runs drew with (LARP_KEEP_USED) |
| #970 | perf(gpu): opt-in prewarm of quad-mask variants for every pipeline that can take the mask (LARP_QUAD_PREWARM) |
| #575 | Keep quad pipeline keys separate after an interrupted append |
| #1036 | fix(pipeline): LARP_PRELOAD runs a preload only when it is on |
| #942 | perf(gpu): retry window for LARP_PIPELINE_WAIT_MS drops |
| #969 | perf(gpu): make in-play pipelines on the title's pipeline job before it returns, bounded (LARP_PSO_TITLE_JOBS) |
| #967 | perf(gpu): keep the pipelines the title creates during its world's load (LARP_KEEP_WORLD_LOAD) |
| #966 | perf(gpu): fill NVIDIA's driver shader cache once per driver at the pipeline hold (LARP_PSO_PRECOMPILE) |

Stufe B, Prozessor:

| PR | Titel |
|---|---|
| #778 | perf(host): borrow release ranges until merge |
| #768 | perf(rt): build live holds without intermediate clones |
| #805 | perf(gpu): compact title memory copy metadata |
| #809 | perf(gpu): compact table byte-slot indices |
| #868 | perf(gpu): lock-free RangeSet for WC/coherent/committed heap queries and ANY_TAKEN cleanup |
| #888 | perf: O(1) slot/bitset structures on the hottest GPU paths |
| #899 | Shadow: accelerate changed_runs diffing with runtime-detected AVX2 |
| #926 | [enhancement][windows-nvidia] Submission: send each buffer object once per submission |
| #936 | perf(gpu): coalesce small fed-heap writes before upload staging |
| #1014 | perf(gpu): adaptive gate watch, lock-free WAITING fast path, and VecDeque drain in queue |
| #1025 | perf(gpu): eliminate O(/H/x/F/) Held::retain and hot-path Vec/Arc allocs in finals |
| #1041 | perf(gpu): hoist invariant D3D12 state setup out of depth-twin plane pass loop |
| #754 | perf(gpu): size readback and shared buffer heaps at 32 MiB |
| #996 | Threads: the title's idle threads and the process run ahead of idle processors, pipeline workers behind them |
| #999 | Shadow: wide-thread calls priced by their work; small ones run inline (LARP_WIDE_SMALL) |
| #687 | Coalesce concurrent shader cache misses |
| #394 | CPU: auto-free hybrid CPUs, BTreeMap RETIRED drain, 64k descriptor rings, and recording hot-path opts |
| #674 | dstorage: inflate zlib requests beside the destination, then copy |

Stufe C, Grafikspeicher, Nachladen, Fehler:

| PR | Titel |
|---|---|
| #1017 | perf(gpu): adaptive 8 GB D3D12MA pool sizing, alias-pool Residency HIGH, and opt-in LARP_MEM_LOG |
| #905 | VRAM: periodically unpin stale HostHeap::kept slots after descriptor::forget |
| #615 | perf(gpu): eliminate tile-unmap queue stalls, upscaler reset hitches, and streaming lock stalls |
| #667 | DirectStorage: enqueue without the scheduler's lock, kept read buffers, LARP_DSTORAGE_IO modes |
| #666 | BCPack: 256-block strips, SWAR block rebuild, per-thread history rings |
| #866 | perf(dstorage): reuse store read/write scratch buffers and fix error/recovery bugs |
| #867 | perf(hle): lock-free drive mask, zero-alloc fread scratch, and verbatim/UNC path fixes |
| #1043 | perf(rt): add RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES to translated RayQuery emissions |
| #553 | Bug: tint lookup spins forever on a missing key (freeze when the house repairs task completes) |
| #709 | fix(hooks): stop the range allocator's slot-ensure race (long-session freeze, -1 link crash) |
| #727 | fix(xmem): preserve clustered physical page mappings |
| #939 | fix(gpu): rebuild a placed view's slot at the title's create |
| #665 | Descriptors: a sampler's record in a heap of views becomes a null view |
| #911 | fix(gpu): accept unpadded final pipeline subobjects |
| #747 | fix(frame): return S_FALSE when frame statistics are unavailable |
| #994 | feat(advisor): warn when a low-VRAM GPU runs the title at its default 4K |
| #933 | descriptor: opt-in LARP_OPT_SLOT_BLOCKS, per-thread blocks of dynamic descriptor slots |
| #954 | [enhancement][windows-nvidia] LARP_TITLE_WORKERS: opt-in title worker pool sizes (split from #926) |
| #1064 | gpu: make hashed descriptor lock striping opt-in |
| #1065 | gpu: limit root constant updates to the changed word range |
| #1066 | gpu: skip overlap sorting for ordered disjoint copy batches |
| #1067 | gpu: index single-range coverage in large write-watch journals |

## Nicht übernommen

- **#1260, #1236, #1227, #1225, #1211, #1209, #1197, #1169, neuere #936**: waren in VI-M 3, seit VI-M 4
  wieder heraus (schwarze und fehlende Flächen, siehe VI-M 4).
- **#1413, #1430, #1400, #1410, #1432, #1344** und die Übersetzer-PRs: siehe VI-M 4.
- **#1230** (leere Listen nicht abschicken): war in VI-M 3, machte das Fenster schwarz, siehe VI-M 3.1.
  Erst wieder, wenn der PR die eigenen Listen der Schicht ausnimmt.
- **#424** (großer Prozessor-PR): 33 Konfliktstellen gegen den jetzigen Stand. Erster Kandidat für die
  nächste Runde.
- #608, #525, #526, #644, #645, #763, #779, #595, #393, #641, #887, #998, #1049, #1056, #403, #825, #959,
  #1070: Konflikte über mehrere Dateien oder ohne Spieltest nicht zu beurteilen.
- #923: vom Autor selbst zurückgenommen, die Messung ließ sich nicht wiederholen.
- Alles nur für Linux oder AMD, reine Doku-PRs, Eingabe-Extras.
- Aus VIctory-NVIDIA-M nicht übernommen: der eigene Mip-Abwurf (larp hat dafür Texturdetail und das
  Stream-Budget) und fettes LTO (larp baut mit dünnem; den Unterschied hat hier niemand gemessen).
- Die Mess-Skripte in `tools/moritz` und die alten Notizen in `docs/moritz` liegen weiter im Baum. Sie
  sind für die alte `victory.exe` geschrieben und laufen mit VI-M nicht ohne Anpassung.

## Bauen und Spielordner

```powershell
powershell -ExecutionPolicy Bypass -File tools\moritz\vim-paket\build.ps1 -Test
```

```powershell
powershell -ExecutionPolicy Bypass -File tools\moritz\vim-paket\build.ps1
```

`build.ps1` setzt, was libopus zum Bauen braucht (CMake aus dem Pfad oder aus Pythons `cmake`-Paket,
`CMAKE_POLICY_VERSION_MINIMUM=3.5`), und ruft dann `cargo test --release --workspace` oder
`cargo build --release -p larp`. Ohne CMake: `-NoLibopus`.

```powershell
powershell -ExecutionPolicy Bypass -File tools\moritz\vim-paket\paket.ps1
```

Das letzte baut `E:\gta6\VI-M-spiel` aus dem Build und liest dafür das larp-Paket
(`E:\gta6\larp-v1.1.8-windows-nvidia-FULL\Larp`): D3D12-, DLSS- und FSR-Bibliotheken, beim ersten Mal
eine Kopie von Cache und Spielständen. Das larp-Paket wird nur gelesen.

## Starter

`series-s.cmd` oder `series-x.cmd` im Spielordner. Der erste Start fragt in einem Fenster nach dem Ordner
des Spiels (der mit `game_scarlett_master.exe`) und schreibt ihn in `game-dir.txt`; `spielordner.cmd`
fragt neu. Jeder Lauf schreibt ein eigenes Log, `logs\play-DATUM_UHRZEIT-series-s.log`. Gelöscht wird
keins.

## Erster Start

Dauert lange, einmalig (VI-M 3: rund eine bis anderthalb Stunden): Alle Shader werden neu übersetzt
(die Schatten-Korrektur ändert den Übersetzer), danach baut das Menü-Warten einmal alle Pipelines für
den Treiber-Cache. Oben in der Mitte steht der Balken mit dem Stand. Schließen ist erlaubt, das Gebaute
bleibt. Ab dem zweiten Start kurz.
