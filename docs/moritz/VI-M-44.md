# VI-M 44 (11.12.2026, Nachtschleife)

Basis VI-M 43. Gesichtet: larp main ce8bda101..77482fb12 (23 Commits), neue larp-PRs #5890
bis #5899. vodka: main unveraendert (8c65543), neue PRs #345 bis #389.

## Genommen (cherry-pick -x)

- **#2697** (c726e0958): CPU. Die Zellen- und Schattenansichts-Tabellen der zusaetzlichen
  Aufnahme-Threads (`track_cell`, `shadow_view`) bekommen vor den 64 Sperr-Splittern einen
  sperrfreien Cache je Thread. VI-M hatte schon die 64 Splitter; larps Fassung genommen.
- **#3649**: F10 zeigt Spielzeit der Sitzung und gesamt. Die Summe steht in einer neuen
  Datei `playtime.txt` neben `settings.ini` (seine Dateien bleiben unberuehrt).
  `exit` speichert weiter den Pipeline-Cache und dazu die Spielzeit.
- **#2220**: F9 nennt das VRAM-Ziel und den Rest des Systembudgets.
- **#5120**: Frame-Generation zaehlt nur Presents, die die Swapchain angenommen hat
  (Zaehler fuer F9). VI-Ms Present-Aufruf bleibt.
- **#5891**: Haenger-Bericht schreibt alle Thread-Stacks schon beim ersten Mal
  (VI-Ms hitchcpu-Teil bleibt).
- **#2993**: Log sagt, ob ein warmer Start Pipeline-Blobs wiederverwendet (nur der Code;
  der Doku-Teil handelt vom warm manifest, das VI-M nicht hat).
- **#5126**, **#5894**, **#5728**: Absturzbericht, Diagnose, Doku.

## Nicht genommen

- **#4448** (Mip-Sperre vor dem Lesen des Upload-Speichers loesen): VI-Ms `mips.rs`
  (Platzier-Jobs, `level_image`) weicht zu weit ab; Konflikt nicht sauber.
- **#2626** (F10-Steuerung springt nach Neubelegung zurueck): grosser Umbau von
  `settings/extra.rs`, `look.rs`, `mouse.rs`, wo VI-M eigene Teile hat (Q/E, Fuss-Stick).
- **#3401**, **#4558**, **#5729**, **#3111**: Konflikte mit VI-M-Abweichungen.
- **#5890** (warm manifest): gibt es in VI-M nicht.
- Schon drin: #5876, #5856, #2574. Werkzeuge/Doku: #5845, #5870, #4248, #5730.
- larp-PRs #5890 bis #5899: warm manifest, Doku, Diagnose, Bauskript, Merge.
- vodka: **#352** (Upload-Speicher voraus, Port von larp #3662): grosse Aenderung,
  Konflikte in 8 Dateien. **#363**/**#373**: = larp #709, schon in VI-M (7c24b49b3).
  **#345**, **#377**, **#367**: betreffen vodka-eigene Teile (mnk.rs, mouselook.rs,
  Thread-Sampler), die VI-M nicht hat. **#364**, **#384** (Mip-Zeilen), **#385**
  (Fensterende): Konflikte. **#381**/**#383** (GTX 10), **#358** (DualSense-Lautsprecher),
  **#366** (Uebersetzungen), **#368** (Ultrawide), Launcher- und Bau-PRs: fuer ihn ohne Nutzen.

## Tests

larp-gpu 765, larp-hle 474, larp-loader 72, larp 137 gruen. Ein larp-gpu-Test
(`queue::tests::held_pix_drains_in_strict_order_behind_fence_waits_and_signals`) ist wacklig:
er teilt eine globale Warteschlange mit parallelen Tests, faellt manchmal in der vollen Runde,
einzeln 3 von 3 gruen; `queue.rs` ist in dieser Runde unveraendert. Clippy beide Wege:
keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 44 (exe 99D5CABE..., LARP_QE_STICKS=1): 16,7 / 16,9 fps (p99 64,6 / 64,6, schlechtestes
Fenster 13,8 / 13,0), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v44-1, v44-2).
Wie VI-M 43 (16,7 / 16,8), im Rahmen des Rauschens.
