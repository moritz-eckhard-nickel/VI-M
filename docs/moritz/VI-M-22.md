# VI-M 22 (10.12.2026 frueh)

Basis VI-M 21 (6 Record-Worker Standard). Neu: zehn Fixes aus larp main, einzeln per cherry-pick -x:

- #5210 (#5264) `fix(hle/xgamesave)`: ein zerrissenes Manifest verdraengt nicht mehr den letzten
  vollstaendigen Spielstand; #5133 die Tests dazu (Abbruch an jeder Stelle eines Speicherns).
- #4355 `fix(pipeline)`: Shader-Cache-Eintraege werden vor dem Umbenennen per sync_all auf die Platte
  geschrieben; leere Eintraege werden neu erzeugt. Kostet nur bei Cache-Fehlschlaegen.
- #5145: zurueckgegebene staged Deskriptoren werden geleert, bevor ihr Slot wieder frei ist. Der
  neue Test brauchte das VI-M-Feld `is_texture` in `Framed` (eigener Commit); laeuft mit D3D12 gruen.
- #4659, #5173, #5195 (PE/Loader/Agility-Pruefungen), #5233 (Movie-Endtag), #5128 (Netz), #4447
  (Audio-Warnungen beim Beenden).

Nicht genommen: larp main komplett (39 Dateien mit Konflikten, u. a. draw.rs, heaps.rs, Shader);
#3062, #3772 (manifest.rs), #4726 (draw.rs), #4362 (console_insn.rs), #4967 (descriptor/host.rs),
#4945 (files.rs) wegen Konflikten. Neue PRs #5243-#5284: nur AMD/Linux, Doku, Mess-Tools, Tests.

Tests: larp-gpu, larp-hle, larp-pipeline gruen. Clippy: nur vorbestehende Funde (larp-gpu,
larp-loader, larp-shader); keiner in den uebernommenen Aenderungen nach dem Test-Fix.

Testlaeufe (Startort Strasse mit dichtem Gruen): VI-M 22 16,9 / 16,9 fps (Median 59,2 / 59,0,
p99 64,4 / 63,0); VI-M 21 16,7 / 16,9, VI-M 20exp1 16,9. Kein Einbruch, Screenshots ohne Bildfehler.
