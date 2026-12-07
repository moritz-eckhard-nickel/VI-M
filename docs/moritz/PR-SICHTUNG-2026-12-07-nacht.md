# larp-PR-Sichtung für VI-M 13 (2026-12-07, nachts)

Stand: larp main `2502e452a` (20 Commits nach VI-M 12). 662 offene PRs, davon 544 keine
Entwürfe; 40 davon sind schon in VI-M. Alle Titel durchgesehen, die für Moritz' PC (i5-10400F,
RTX 2080 8 GB, Windows, Maus und Tastatur) passenden genauer: Beschreibung, Probe-Merge.
Liste mit Stand je PR: Scratchpad `triage.tsv` (kann weg sein).

## larp main

Genommen, ohne #2007 (kollidiert mit unseren Pipeline-Arbeitern, wie in VI-M 12) und ohne #2772
(baut die Fensterprozedur der Maus um, über unsere Esc-, Q+E- und Rad-Arbeit; unsere bleibt).
#1448 und #1557 in larps Endfassung statt unserer früheren Kopien (unser #1421-Teil geht damit).
#1230 ist jetzt Opt-in (`LARP_OPT_SKIP_UNTOUCHED_LISTS`), bleibt aus. #484 ist Opt-in
(`LARP_HOST_FLOAT`), ändert aber den Shader-Schlüssel: Neubau beim ersten Start.

## Genommen

| PR | Was |
|---|---|
| #2306, #2307 | FSR-3.1-Frame-Generation: Auto zieht keine Schlieren, Schatten flackert nicht, Rand nicht verschmiert (nur die vier eigenen Commits, nicht der ganze Stapel) |
| #2811 | NVIDIA-Treiberfehler: schwarze/graue/blinkende Objekte (Shader) |
| #1962 | Ohne Reflex: 3 Bildpuffer, 1 Bild Vorlauf |
| #2712 | Über dem Kartenbudget: ungenutzte Reserven freigeben |
| #2784 | nur `1e602f515`: Mip-Reserve beim Frame-Reset leeren (die Aufhebung der Obergrenze nicht: Karte zu knapp) |
| #2694, #2776, #2640, #2689 | CPU / Deskriptoren / Streaming-Kategorien |
| #2264, #2818 | Ton-Rechnungen mit AVX2 |
| #2766 | Opt-in `LARP_DEFER_RECORD=worker` (Listen auf Arbeiter-Threads übersetzen); aus, erst messen |
| #2029, #1423, #2577 | Frame-Generation: Eingangskopien, MVFG-Auflösung, 4x-Takt |

## Nicht genommen (Grund)

- #2586: stellt die Schatten-Kachel-Shader zurück auf `LanePairs`; genau damit gab es bei uns
  dunkle Blöcke (unsere `stripped_gone`-Liste, im Spiel geprüft 2026-12-05).
- #2791, #2819, #2458: greifen in unseren eigenen Ton-Pfad (apu.rs, dsp.rs).
- #2634: sechs Commits gegen unseren Speicher-Code (poolheap, shadow); #2712 deckt den vollen
  Speicher ab.
- #2837: auf dem AMD-Zweig gebaut, 61 Dateien, 18 Konflikte. Teile (Listen auf Arbeitern) gibt
  es als #2766.
- #2890: neue Beleuchtungs-Shader von Hand, 0,06 ms Gewinn, Bildrisiko.
- #2411: mehr Grafikspeicher für Karte/Handy-Ladehänger; seine Karte ist knapp.
- #2733, #2813, #996, #1983: Thread-Prioritäten; kollidiert mit unserem `bgtame`.
- #2808, #2747: andere Tastenbelegung als seine.
- #1232, #2061: Frame-Generation-Umbau mit 45 bzw. vielen Dateien gegen alten Stand.
- Alles für AMD, Linux/Proton, Wine, CI, Doku, Werkzeuge, Diagnose, HDR, Controller-Extras,
  Übersetzungen, Mods.
