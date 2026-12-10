# VI-M 25 (10.12.2026 vormittags)

Basis VI-M 24 (6 Record-Worker Standard). Neu, per cherry-pick -x:

- #5399 `perf(gpu/mips)`: Upload-Puffer-Freigabe dedupliziert, slots_showing gebatcht. Konflikt nur
  zwischen zwei Testmodulen in texevents.rs (beide behalten).
- larp main 5ef4c229e (#5132) `fix(hle/dsp)`: nicht-endliche Faltungs-Eingabe ist Stille. Konflikt mit
  dem VI-M-Stille-Skip: der Skip bleibt vorne, die Bereinigung folgt.
- larp main 2533ecb41 (#5386) `fix(pe)`: TLS-Verzeichnis in Sektion mit VirtualSize 0.

Nicht genommen:
- #5400 (kleine Shadow-Kopien in ownedslab): andere Umsetzung desselben Ziels wie #5119, das VI-M hat.
- #5382 (Tastaturzustand aus Fensternachrichten statt 240x GetAsyncKeyState): baut seine Haupteingabe
  um, die Testlaeufe pruefen nur den Pad; erst mit Handtest.
- #5405 (LARP_FILLED_LEVELS, Standard an: Views starten an der ersten Mip-Stufe mit Bytes, letzte
  vollstaendige Textur bleibt sichtbar): 6 inhaltliche Konflikte in mips.rs/texevents.rs/host.rs mit
  der VI-M-Streaming-Logik. Kandidat gegen das schwarze Einblenden; eigener Versuch mit Bildvergleich.
- #5401/#5402 (Serie, Basis nicht main), #5404, Mess-Tools, Doku.

Tests: larp-gpu 635, larp-hle 348, larp-pe gruen. Clippy: nur vorbestehende Funde.

Testlaeufe (Strasse mit dichtem Gruen): 16,7 / 16,7 fps (Median 59,9 / 59,7, p99 65,9 / 64,0); VI-M 24
17,0 / 16,9. Kein Einbruch, Screenshots ohne Bildfehler.
