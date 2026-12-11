# VI-M 41 (11.12.2026 morgens, Nachtschleife)

Basis VI-M 40. Gesichtet: larp main e04f8f0a1..eff554d78 (2 Commits), neue larp-PRs #5835,
#5837, #5840, #5842, #5844. vodka: main unveraendert (8c65543), neuer PR #281.

## Genommen (cherry-pick -x)

- **#1274** (eff554d78): Zahlen in `LARP_*`-Variablen mit Leerzeichen davor/dahinter
  (`set LARP_X=30 ` in cmd) werden jetzt gelesen statt still ignoriert (Capture, Tracy).
  Dazu ein Stil-Commit: das Testmodul in larp-tracy steht am Dateiende (Clippy).
- **#5840**: die Menuetexte fuer `volumetrics_quality` in allen Sprachen.

## Nicht genommen

- **#5844** (Texte fuer die HUD-Platzierung): Konflikte in allen Sprachdateien, nur Menuetext.
- Werkzeuge **#3829** (56f22eea5), **#5837**, **#5842** (frame-report, queue-report, measure):
  VI-Ms Fassungen weichen ab. **#5835**: nur CI.
- vodka-PR **#281**: koreanische Launcher-Uebersetzung, nicht fuer ihn.

## Tests

larp-gpu 733, larp-hle 452, larp-game 90, larp-tracy 1 gruen. Clippy beide Wege
(larp-gpu, larp-tracy, larp-hle, larp-game): keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 41 (exe FA009F28..., LARP_QE_STICKS=1): 17,2 / 16,9 fps (p99 62,1 / 64,5, schlechtestes
Fenster 14,1 / 13,6), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v41-1, v41-2;
geduckt laufen in Lauf 1 ist Spielverhalten). Wie VI-M 40 (16,9 / 16,7), im Rahmen des Rauschens.
