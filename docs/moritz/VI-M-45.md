# VI-M 45 (11.12.2026, Nachtschleife)

Basis VI-M 44. Gesichtet: larp main 77482fb12..de4ae5b48 (12 Commits), neue larp-PRs #5912,
#5914. vodka: main unveraendert (8c65543), neue PRs #390 bis #422.

## Genommen (cherry-pick -x)

- **#3091** (fda236700): CPU. Die Durchlaeufe ueber den Spielspeicher (xmem) benutzen
  ihre Puffer wieder, statt sie jedes Mal neu anzulegen.
- **#4909**: die Kopierzeit in der Bildzeit-Zeile wird in Nanosekunden gezaehlt; ein
  breites Auffrischen zaehlt mit seiner echten Zeit (Messung/F9).
- **#4681**: Radar-Viewport folgt dem Bildschirmrand-Layout (nur mit HUD-Layout aktiv).
- **#4927**, **#3557**, **#2232**: Absicherungen (BVH-Vorbau, zu grosse Spielstand-Blobs
  melden keine umgebrochene Groesse, PE-Pruefung).
- **#5878** (Startgruende uebersetzt), **#3037** (Werkzeug: D3D12-Faehigkeitsprobe).

## Nicht genommen

- **#4925** (Einstellung `preload_threads`): kollidiert mit VI-Ms eigener Worker-Zahl
  (`asked_workers` in `make.rs`), Bau scheiterte; wieder herausgenommen.
- **#4620** (Heap-Wachstum nach kurzem Speichermangel wiederholen): larp hat `heaps.rs`
  umgebaut (`Free`, generischer `Heap`), VI-M nicht; Konflikt nicht sauber.
- **#2891** (Deskriptor-Arbeit beim Neubau der Tabellen): Konflikt in `draw.rs`, haengt an
  larp-Teilen, die VI-M nicht hat.
- **#5875** (zip-logs): Konflikt, nur Werkzeug.
- larp-PR **#5914** (DirectStorage-Bereich pruefen): VI-Ms `dstorage.rs` liest anders
  (eigene Puffer, `Held`); Konflikt. **#5912**: Merge-Zweig.
- vodka: **#406** (Pipelines der letzten Laeufe am Start bauen) = larp 0ef11a7/#1313, schon
  in VI-M. **#393** (DLSS-G-Neustart melden), **#402** (RAM-Drossel beim Kompilieren),
  **#405** (Geraet auf der starken GPU), **#412**, **#403**, **#417**, **#422**: Konflikte
  mit VI-M-Abweichungen. **#404** (Nebel-Kacheln, Port von larp #2998): Shader-Aenderung,
  nur mit Ankuendigung (Shader-Neubau). **#390** bis **#392** (warm manifest), **#394**
  (mouselook): gibt es in VI-M nicht. Launcher-PRs: fuer ihn ohne Nutzen.

## Tests

larp-gpu 772, larp-hle 479, larp-pe 19, larp 137 gruen. Clippy beide Wege: keine Funde auf
neuen Zeilen.

## Testlaeufe

VI-M 45 (exe 03F0F137..., LARP_QE_STICKS=1): 16,7 / 17,2 fps (p99 65,9 / 62,1, schlechtestes
Fenster 13,2 / 14,6), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v45-1, v45-2).
Wie VI-M 44 (16,7 / 16,9), im Rahmen des Rauschens.
