# VI-M 24 (10.12.2026 morgens)

Basis VI-M 23 (6 Record-Worker Standard). Neu aus larp main, per cherry-pick -x:

- 0f50bf7b1 (#5356) `fix(dstorage)`: der Store prueft alle 256 MiB den freien Platz und laesst 10 GiB
  frei. Konflikt: VI-M hat einen groesseren SCRATCH_RETAIN_CAP (behalten). VI-M hat #5065 nicht, also
  gibt `disk_free` u64 (u64::MAX = unbekannt) statt Option; eigener Commit bildet u64::MAX auf None ab.
- #5312, #5313 (larp-core: leere Variablen), #5355 (LARP_DS_LIGHTBAR), #5321 (pix %g).

Nicht genommen: #5362 (Blob-Index fuer Warmstarts; Konflikte, haengt an #5346, das alte Blob-Ordner
im Cache loescht), #5365 und #5339 (Konflikte in larp-formats/larp-game), Mess-Tools.

Tests: larp-gpu 633, larp-hle 347, larp-core gruen. Clippy: keine neuen Funde in den geaenderten Dateien.

Testlaeufe (Strasse mit dichtem Gruen): 17,0 / 16,9 fps (Median 58,6 / 59,1, p99 64,6 / 65,5); VI-M 23
16,6 / 16,8, VI-M 22 16,9 / 16,9. Kein Einbruch, Screenshots ohne Bildfehler.
