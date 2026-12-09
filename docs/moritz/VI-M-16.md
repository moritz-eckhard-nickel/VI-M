# VI-M 16 (Nacht 2026-12-08/09)

Auftrag von Moritz (2026-12-08 abends): VI-M 15 als Sicherung behalten, dann die ganze Nacht larp
upstream und larp-PRs (CPU zuerst) in VI-M mergen. Ziel: stabile 20 fps mit 1%-Lows von 20, also
kein Bild langsamer als 50 ms im langsamsten 1 %. Vorher nicht auslieferbar.

## Sicherung und Aufräumen

- `E:\gta6\VI-M-Stable-spiel`: Kopie von `VI-M-spiel`, wie er VI-M 15 gespielt hat (Einstellungen,
  Spielstände, Shader-Cache, Trainer; 38 GB). `E:\gta6\VI-M-Stable`: Klon von VI-M, Zweig `stable`
  auf `f0fdbba57`. Beides wird nicht mehr verändert.
- Auf seinen Wunsch gelöscht: die Worktrees VI-M-Exp, VI-M-f16, VI-M-ton, VI-M-up, VI-M-v2 (ihre
  Zweige bleiben im Repo), VI-M-Exp-spiel und VI-M-cache-vim6 (Papierkorb). VI-M-4-Stable bleibt.

## Was drin ist

- **VI-M 15.1**: Hänger-Zeilen sagen, wohin die Prozessorzeit eines langen Bildes ging (welche
  Threads, wie viele Kerne, unsere / Treiber / Spiel / unbenannt, wie voll die Maschine war).
  `LARP_HITCH_CPU=0` schaltet es ab. Sieht nur Bilder ab etwa 100 ms (der Wächter tickt alle 100 ms).
- **larp main `4cca83756`** (8 Commits): #3986 Descriptor-Sweep außerhalb des Submit-Locks, #3951
  DirectStorage liest mit eigenen Handles je Lesevorgang (Archiv ~4x schneller; unsere Wiederholung
  bei abgelehnten Lesevorgängen und unsere `LARP_DSTORAGE_IO`-Modi bleiben), #2586 Schatten-Kacheln
  als Lane-Paare (die Endfassung lässt die Programme in `STRIPPED_GONE`, das war unser Grund, es
  wegzulassen), #2206, #3251 (SSR-Rundung), #3901, #3565, #3864. **Shader-Neubau beim ersten Start**
  (etwa 45 Minuten Pipelines am Menü; im Test-Cache schon gebaut).
- **Paket A** (Hänger beim Fahren): #3635 große Detiles auf bis zu vier Threads, #3859 Heap-Feed in
  8 Teilen und ohne Kopie unter dem Lock, #3746 kein Dauerdrehen bei vollem Stream-Budget, #3045
  geladene Texturen neben dem Platzier-Thread des Spiels entpackt.
- **Paket B** (CPU je Bild): #1733, #3043, #3988, #1260, #3170, #3726, #3100.
- **Paket C**: #3042, #2839 (an VI-Ms Slot-Bits angepasst), #3072.
- **Paket D**: #3480, #3731: Bildraten-Grenze auch 15, 20, 25 (`options.ini` nimmt sie jetzt an).
- **launch.ps1: `LARP_DEFER_RECORD=0`** statt `worker` (siehe unten). Das ist der größte Gewinn.

Nicht drin, mit Grund: #1969 (900 Zeilen Fence-Umbau, kein messbarer Gewinn, machte Tests unruhig),
#3092 (macht dasselbe wie das schon drin befindliche #2694), #3740 (trifft unseren eigenen
Pipeline-Worker-Code), #4057 (macht dasselbe wie #3100), #3753, #3236, #3900 (Code-Konflikte, offen).

## Messungen (Testordner `moritz-local/vim-test`, offene Welt, je 10 Minuten)

Werte je Lauf: Median der 5-s-Fenster für Median-, 95.- und 99.-Perzentil der Bildzeit.

| Stand | fps | p95 | p99 (≈ 1%-Low) |
|---|---|---|---|
| VI-M 16 Basis (Befehlslisten auf 4 Workern) | 21,1–21,5 | 74–76 ms | 80–85 ms (≈ 12 fps) |
| Paket A, Worker | 20,6–22,4 | 73–76 ms | 83–87 ms |
| Paket A, `LARP_DEFER_RECORD=0` | 20,9–22,0 | 53–55 ms | 58,5–61 ms (≈ 16,7 fps) |
| Paket A, `LARP_DEFER_RECORD=on` | 20,7–20,9 | 55 ms | 60–60,5 ms |
| Paket B, `=0` | 20,8–22,0 | 52,6–55 ms | 58,5–61,4 ms |
| Paket C, `=0` | 21,4–22,0 | 52,8–55,3 ms | 58–61,6 ms |
| Paket D, `=0`, Grenze 20 fps | 19,8–20,0 | 55–57 ms | 59,6–62 ms |
| Paket D, Worker, Grenze 20 fps | 20,0 | 56,5 ms | 63,7–66,8 ms |
| Paket D, `=0`, Sichtweite/Passanten/Verkehr 50 % | 22,0–22,3 | 52–53 ms | 58,1–58,3 ms |

**Befund 1, der Gewinn der Nacht:** seit VI-M 14 (`LARP_DEFER_RECORD=worker`) kamen die Bilder
ungleichmäßig: im Mittel 15 bis 30 ms Sprung von Bild zu Bild, das kürzeste 14 ms, das
langsamste 1 % 80 bis 95 ms. Am 7.12. (vor VI-M 14) waren es 3 ms Sprung und 63 bis 70 ms. Ohne die
Worker sinkt das langsamste 1 % von etwa 84 auf etwa 60 ms; im Durchschnitt kostet es etwa 0,5 fps.

**Befund 2:** die Pakete A, B und C sind in diesem Test im Rauschen (bereinigt um die Draw-Zahl
±1,5 ms). Sie bleiben drin, weil sie nichts verschlechtern und Paket A auf die Hänger beim Fahren
zielt, die der Lauftest nicht nachstellt.

**Befund 3, ohne Gewinn gemessen:** `LARP_TITLE_PRIORITIES=1`, `LARP_D3D_BG=idle`,
`LARP_D3D_BG_CPUS=1`, 3 statt 4 Worker.

**Befund 4, wohin die Prozessorzeit geht** (Stichproben-Profiler, 60 s, `=0`): unsere Schicht
37,5 %, das Spiel 28 %, NVIDIAs Hintergrund-Shader-Compiler 15,8 %, NVIDIAs Treiber beim Zeichnen
12,3 %. Kein einzelner Hotspot bei uns: die Übersetzung je Draw verteilt sich auf viele kleine
Schritte (Listen, Deskriptoren, Binden, Kopien). Der Prozess nutzt 7 bis 9 der 12 logischen CPUs,
die Maschine ist voll.

**Stand zum Ziel:** das langsamste 1 % liegt jetzt bei etwa 58 bis 61 ms (≈ 16,5 bis 17 fps). Für
1%-Lows von 20 müssen es 50 ms werden. Mit Schaltern und den PRs der Nacht geht das nicht weiter
herunter: die Prozessorarbeit je Bild muss strukturell sinken (Übersetzung je Draw, oder der
Treiber-Compiler ganz aus: `LARP_D3D12_BACKGROUND=off`, braucht den Windows-Entwicklermodus).

## Werkzeuge

- `moritz-local/vim-test/tools/reihe.ps1`: Warteschlange `Tag|Env|Exe` je Zeile, Werte nach
  `reihe-werte.txt`; `fit.py` vergleicht bereinigt um die Draw-Zahl.
- Git während Messungen nur mit `-c gc.auto=0 -c maintenance.auto=false`: ein automatisches Repack
  hat einen Messlauf verfälscht.
- Zwei larp-Tests nehmen an, dass keine Grafikkarte da ist oder dass Tests nicht parallel denselben
  globalen Zustand nutzen: `cargo test -- --test-threads=1` ist auf diesem PC der verlässliche Lauf.
