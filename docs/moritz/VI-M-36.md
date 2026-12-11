# VI-M 36 (11.12.2026 nachts, Nachtschleife)

Basis VI-M 35. Gesichtet: larp main 3575cd33c..b09438524 (15 Merges alter PRs). Neue larp-PRs:
keine (hoechster weiter #5730). vodka: main unveraendert (9ce1d88), neue PRs #204, #209, #217.

## Genommen (je Merge per cherry-pick -x -m 1)

CPU:
- **#1025**: `finals::refresh` ohne O(|H|x|F|)-`Held::retain` und ohne Vec/Arc-Anlagen im
  heissen Pfad. Konflikt: VI-M hatte die fehlenden Teilbereiche schon ohne Vec (`for_missing`);
  VI-Ms Helfer behalten, der Rest des PRs genau wie dort, die Tests auf `for_missing` umbenannt.

Stabilitaet:
- **#4011**: Barrieren auf Tiefen-Zwillinge und eigene Texturen halten diese bis zum Ende der
  Host-Liste fest (sonst konnte ein Zwilling vorher frei werden). Konflikt nur im Testblock:
  beide Testmodule behalten.
- **#3372**: Warten auf die Karte in 1-s-Scheiben mit Pruefung auf entfernte Grafikkarte; ein
  gesunder, nur langer Lauf wartet weiter (meldet sich nur im Log).
- **#3328**: Write-Combine-Bedarf zaehlt auch Seiten fehlgeschlagener Anlagen.
- **#4380**: XMem-Bytezaehler saettigen statt ueberzulaufen. Konflikt: VI-Ms Abschnittsarten
  (Clustered/Alias) behalten, nur der Zaehler kommt vom PR.
- **#4887**, **#2144**, **#2228**, **#1829**, **#5193**: Log-Zeile beim Abbruch, gepruefter
  Speicherleser fuer die Eingabe-Hooks, Hinweis zu PlayStation-Pads, Test der Schalterliste,
  DLSS-G-Bildausschnitt bei Balken (fuer ihn ohne Wirkung, er nutzt FSR).

Schon drin (leerer cherry-pick): **#1485** (globale Barrieren zusammenfassen), **#2264**
(AVX2/FMA im Audio-Faltungshall).

## Nicht genommen

- **#2776** (Deskriptor-Listenwoerter in den Listen-Scratch packen): VI-M macht das seit einer
  frueheren Version schon selbst (`scratch_words`); 9 Konflikte gegen VI-Ms Fassung.
- **#3035** (Mip-Speicher nur einmal pro Bild stutzen): VI-M hat dafuer schon `TRIM_FRAME`.
- **#2314** (nv-profile meldet die Shader-Heap-Groesse genau): Werkzeug-Ausgabe, braucht
  larp-Teile, die VI-M nicht hat.
- vodka **#209** (PSO-Worker-Deadlock bei wenig Commit-Reserve): VI-M hat diese Commit-Bremse
  (`wait_for_commit_headroom`) gar nicht, also auch den Deadlock nicht.
- vodka **#204** (Linux-Bau) und **#217** (DLSS 5x/6x/dynamische MFG): nicht fuer ihn (Windows,
  FSR).

## Tests

larp-gpu 708, larp-hle 391, larp-core gruen. Clippy beide Wege: keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 36 (exe A89B9D5F..., LARP_QE_STICKS=1): 16,8 / 16,8 fps (p99 65,7 / 65,5, schlechtestes
Fenster 13,2 / 13,2), kein Absturz, keine Haenger; wie VI-M 35 (16,9 / 16,8). FSR laedt weiter
(Loader, Upscaler 3.1.6, Frame-Generation 3.1.6). Bilder (sheets33/v36-1, v36-2): keine Bildfehler.
