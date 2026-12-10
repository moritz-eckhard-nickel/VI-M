# VI-M 30 (10.12.2026 nachmittags, Nachtschleife)

Basis VI-M 29. Neu aus larp main (d4592b398..c9aa30a6c) und PRs, per cherry-pick -x:

- #5524 `fix(hle/mouse)`: linke/rechte Maustaste bleiben im Waffenrad beim Fahren aktiv (Maus und
  Tastatur).
- #5573 `perf(gpu/allocators)`: zurueckgesetzte Befehlsspeicher bleiben beim Thread, der sie
  benutzt (eigener Vorrat je Thread statt einer gemeinsamen Liste mit Sperre); passt zu den 6
  Record-Workern. Konflikt: VI-Ms `has_free` (fuer die Host-Listen) ist nachgebaut und fragt jetzt
  den Vorrat des eigenen Threads (4f50db64f).
- #5538 `fix(gpu/streamed)`: WINDOWS-Aenderungen und Schnappschuesse ohne zerrissene Lesewerte
  (Konflikt nur in Testmodulen, beide behalten).
- #5522 typisierte Buffer-Views bis 4 KiB hinter das letzte Element, #5507 RT-Schreiben ueber
  Queues geordnet, #5543 Thread-Ende ohne Loader-Sperre, #5556 tablefill-Grenzen, #5557
  HostTexture-Subresourcen begrenzt, #5561 Schatten-Kopien vor dem Veroeffentlichen registriert.

Nicht genommen:
- #5548 (loader/crash): braucht `readable()` aus larp #3345, das VI-M nicht hat; Compile-Fehler.
- #5534 (Audio-Heap-Bloecke): 3 Konflikte in VI-Ms eigenem Tonpfad (Abspielschleife); Risiko
  Knistern/Stille. Spaeter von Hand.
- #5504 (draw.rs, 5 Konflikte im Aufnahmepfad der Worker), #5550 (Advisor), #5537 (DLSS-FG-HUD;
  er nutzt FSR), larp main 60cf468e0 (#936 fed-heap-Schreibungen buendeln: in VI-M 4 als
  Verdaechtiger fuer schwarze Flaechen rausgenommen), #5499 (nur >= 14 GiB), #5497 (siehe VI-M 29),
  #5539/#5500 (neue Symbole, Konflikt mit Q/E-Symbolen), Shader-PRs #5506-#5519/#5565 (meist AMD,
  Shader-Neubau), #5535 (Launcher), Doku/i18n/Tests.

Tests: larp-gpu 659, larp-hle 359, larp-loader 40, larp-game 72 gruen (held_pix_drains wackelt
unter Last wie bekannt, einzeln gruen). Clippy beide Wege: kein Fund auf neuen Zeilen.

Testlaeufe (exe 7B607ACD..., LARP_QE_STICKS=1): 16,9 / 16,8 fps (p99 64,4 / 64,7, schlechtestes
Fenster 13,8 / 13,4), kein Absturz, keine Haenger; wie VI-M 29 (16,9 / 16,9). Screenshots: alle
angesehen, keine Bildfehler.
