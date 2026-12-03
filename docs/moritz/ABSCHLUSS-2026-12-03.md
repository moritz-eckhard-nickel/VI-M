# Abschluss der fps-Arbeit (Stand 2026-12-03, mittags)

Moritz hat die fps-Arbeit am 2026-12-03 beendet („Dann lassen wir's"). Diese Datei fasst zusammen, was in den
Runden R27 bis R29c versucht wurde, was dabei herauskam und wo alles liegt. Die Einzelheiten mit allen Läufen
stehen in `nachtprotokoll-r27.md` (gleicher Ordner) und in `HANDOFF.md` (Abschnitte 6f bis 6j).

Rechner: RTX 2080 SUPER (8 GB, PCIe 3.0 x16), i5-10400F (6 Kerne, 12 Threads), 32 GB RAM mit 2133 MHz,
Windows 11. Titel: Series-S-Fassung, 720p intern, DLSS Quality.

## Ergebnis in einem Satz

Das Spiel läuft mit R27b und vorgeladenem Shader-Cache bei rund 89,5 ms pro Bild (12 fps im Median, längste
5 % der Bilder 93 bis 105 ms, längstes Bild 150 bis 166 ms), und nichts von dem, was in zwei Tagen gebaut oder
geschaltet wurde, macht es auf diesem Rechner messbar schneller.

## Was im Einsatz ist

- `E:\gta6\gta6\victory.exe` = R27b (SHA-256 beginnt mit `075d383f`), Startprofil `moritz-start-r27.cmd`.
- Shader-Cache `%LOCALAPPDATA%\victory\cache`, am 2026-12-03 07:08 bis 07:54 neu vorgeladen (Pipeline-Bibliothek
  1,21 GB). Ein Start lädt nicht mehr vor.
- Frame Generation: `moritz-start-r27fg.cmd` (2x): 22 bis 24 angezeigte fps bei 11 bis 12 echten, sechs Läufe ohne
  Absturz (Nacht 01./02.12.). Nicht mit `VICTORY_MIP_SKIP=2` kombinieren (einer von zwei Läufen stürzte ab).

## Warum es nicht schneller wird

- In jedem Lauf sind 9,5 bis 10,5 der 12 logischen Prozessoren belegt. Die Bildzeit folgt der gesamten
  Prozessorarbeit je Bild (860 bis 990 ms), etwa 10 ms Bildzeit je 100 ms Arbeit.
- Davon braucht das Spiel selbst knapp 4 Kerne, die Übersetzungsschicht rund 6 (Übersetzer-Threads 2,8, Helfer
  0,5, Submit 0,5, DirectStorage 0,5, Relay 0,3, Rest 1,1). Auf der Konsole hat das Spiel 7 Kerne für sich.
- Die Grafikkarte ist nicht die Wand: sie hat je Bild 5 bis 19 ms nichts von uns zu tun (etwa 83 % beschäftigt).
- Der Submit-Thread hat rund 10 Aufträge Rückstau, das Spiel wartet deshalb 10 bis 15 ms am Present. Nimmt man
  dieses Warten weg (höhere Priorität), bleibt die Bildzeit trotzdem gleich: dann taktet das Spiel selbst.
- Obergrenze der Idee „Durchgänge weglassen": ganz ohne Geometrie (leere Welt) sind es 70 ms, also 14 fps.

## Was versucht wurde (alles gemessen, alles ohne Gewinn)

| Versuch | Ergebnis |
|---|---|
| R28, Umbau 1 bis 4 (gemerkte Anfragen nach Puffern und Fenstern, übernommene Listen-Ansichten) | Zähler sinken (Suchen 44–53 Tsd. auf 24–36 Tsd. je Bild), Bildzeit gleich |
| R29, `VICTORY_TABLE_CBV_SPLIT=1` (Konstanten einer Tabelle an eigenem Platz) | Bild richtig, kein Gewinn: 19.000 von 27.000 Tabellen je Bild liegen hinter den gespiegelten Heap-Slots; die Konstanten kosten ohnehin nur 10 ms je Bild |
| `VICTORY_TABLE_CBV_SPLIT_PAST=1` (diese Tabellen als zwei Läufe, Rest nach Inhalt geteilt) | langsamer (Übersetzung 634 statt 575 ms): nur ein Drittel kehrt im Inhalt wieder |
| fester Platz für gemerkte Tabelleneinträge statt linearer Suche | kein messbarer Gewinn |
| libopus (`VICTORY_OPUS_NATIVE=1`) und AVX2-Build | R29c-Release gegen R27b-Release, dreimal im Wechsel: 90,4 gegen 90,8 ms |
| Schreibwache: `COPY_BESIDE`, `STORE_BESIDE`, `GUARD_HOT=50`, `WATCH_FAST_JOURNAL` | im Rauschen |
| Submit-Pfad: `DUE_INDEX`, `SETTLE_UNLOCKED`, `ALIAS_DIRECT`, `PLACED_FILLS` | im Rauschen |
| Helfer und Prioritäten: `WAIT_SPIN=500`, `WIDE_THREADS=6`, `LIST_PRIORITY=-1`, `THIN_THREADS=6`, `SUBMIT_PRIORITY=2` + `HELPER_PRIORITY=2` | Present-Warten 3 statt 11–15 ms, Bildzeit gleich (88,5 gegen 88,0 ms auf R27b-Release) |
| Fenster auf der Karte: `WINDOW_ROOT_KB=2048`, `CARD_WINDOWS_MB=1400`, `CARD_WINDOWS_PERCENT=93` | Kartenzeit zweigipflig (65 oder 78 ms), Bildzeit gleich; `ROOT_KB` spart ~450 MB RAM |
| Bündel b1: 21 Schalter auf einmal, mit `GPU_DETILE` und `PORT_CBV` | 91,0 gegen 91,0 ms |
| Weglassen nach Shader-Namen (`VICTORY_LEAVE_OUT_NAMES=Shadow`) | nur ~158 von ~6.500 Draws je Bild fallen weg, kein Gewinn |
| Fork „Notus-Hydra-NVIDIA": ihre Vorgaben, soweit bei uns vorhanden | gleich der Kontrolle |
| ihre 8-GB-Stufe (`MIP_SKIP=2`, Budgets) auf R27b, dreimal gegen drei Kontrollen | 95,2 gegen 96,6 ms, kein Unterschied |
| Post „5-pillar overhaul" | beschreibt einen frühen Stand: asynchrones Absenden, genaues Zurückkopieren, Kartenkopien und Detiling auf der Karte gibt es bei uns schon |

## Was die zwei Tage trotzdem gebracht haben

- Ein Testlauf dauert 7 Minuten statt über einer Stunde: eigener Cache-Ordner je Übersetzer-Kennung
  (`VICTORY_CACHE_DIR`), Cache ohne Pipeline-Buch für Diagnose-Läufe, Diagnose-Build ohne LTO in 5 Minuten.
- Ein vollständiges Vorladen dauert 46 bis 50 Minuten (10 Minuten Hilfsprozesse, dann 8.882 Pipelines in die
  Bibliothek). Fortschritt der zweiten Phase: Zeilen „host pipeline" im Vorlade-Log zählen. Nicht abbrechen.
- Die Diagnose-Exen auf einem Cache ohne Pipeline-Buch laufen 6 bis 8 % langsamer und unruhiger als das echte
  Spiel. Vergleiche nur Release gegen Release mit vollem Cache und im Wechsel.
- Streuung zwischen gleichen Läufen: 5 bis 7 ms Bildzeit, Kartenzeit ±7 ms. Ein Einzellauf beweist nichts.
- Werkzeuge (in `tools/moritz/r16`): `laeufer2.sh` (Warteschlange mit Screenshots), `kette.py`, `ruckler.py`,
  `zaehlung.py`, `cpu-profil.py`, `lauf-werte.py`, `build-pause.ps1`, `build-schnell.cmd`, `vorladen-*.ps1`.

## Was noch etwas bringen kann (Moritz' Entscheidung)

- Hintergrundprogramme beim Spielen schließen: während eines Laufs gemessen FxSound 0,34 Kerne, Windows-Audio
  dazu 0,17, NZXT CAM 0,11, außerdem iCUE und SteelSeries. Zusammen 0,6 bis 0,7 logische Kerne. Nicht mit und
  ohne gemessen.
- XMP im BIOS: der RAM läuft mit 2133 MHz, die Riegel können mehr. Wirkung unbekannt.
- Frame Generation (siehe oben).
- Eine CPU mit 8 oder mehr Kernen.
- Mit Code: nur über weniger Prozessorarbeit der Übersetzungsschicht (heute rund 530 ms je Bild). Für 20 fps
  müsste sie auf etwa 140 ms sinken.

## Offene Bildfehler (nicht angefasst)

Licht im Haus (dunkel und flach, vermutlich fehlen die Raytracing-Durchgänge ohne Strukturbauer), Autolack,
spät ladende Texturen und Modelle, die Q-Taste mit Maus und Tastatur.

## Wo alles liegt

- Dieser Fork: `E:\gta6\VIctory-NVIDIA-M` (nur lokal). Zweig `main` = R29c plus diese Unterlagen.
- Ursprüngliches lokales Repo mit allen Zweigen, Worktrees und den 1.199 PR-Refs: `E:\gta6\VIctory-NVIDIA`
  (Worktree von R29c: `E:\gta6\r25`, Zweig `r26`). Nichts davon wurde gelöscht.
- R29c: Release-Exe `E:\gta6\gta6\victory-r29c.exe` (SHA-256 beginnt mit `a2c02129`), eigener vorgeladener
  Cache `E:\gta6\moritz-local\cache-r29c`. Nicht im Einsatz.
- Messordner mit Logs, Screenshots und Profilen (nicht im Repo): `E:\gta6\moritz-local\r16`.
- Die entpackte Fork „Notus-Hydra-NVIDIA": `E:\gta6\moritz-local\notus-hydra`.

## Regeln, die weiter gelten

Nichts pushen, fetchen oder sonst übers Netz anfassen (beide GitHub-Repos sind seit 2026-12-01 gesperrt).
Nichts löschen. Nichts aus dem Spiel committen (Bilder, Logs, Titel-Bytes). Kein geleakter Spiel-Quellcode.
