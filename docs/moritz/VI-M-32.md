# VI-M 32 (10.12.2026 abends, Nachtschleife)

Basis VI-M 31. Gesichtet: larp main bis b99238c78 (#5646) und PRs #5633 bis #5666. Per cherry-pick -x:

- #5635 `fix(hle)`: leere Analytics-Ausgabe wird abgewiesen.
- #5648 `fix(hle/kernel)`: Modul-Dateiname in der ANSI-Codepage.
- #5663 `fix(loader)`: ueberlaufende TLS-Callback-Offsets abgewiesen. Konflikt: VI-M hat
  `dir64_target` (anderer larp-PR) nicht; nur der TLS-Teil und sein Test sind dabei.

Nicht genommen:
- #5664 (Heap-Durchgang vor WHOLE_PASS beanspruchen): VI-M hat diesen Durchgang schon ohne Sperre
  (`FRAME.swap` in `heap_buffers`: der erste Aufnahme-Thread eines Bildes macht ihn, die anderen
  kehren sofort zurueck). Nichts zu gewinnen.
- #5646 (card_dirty ohne Sperre, watch ohne Zuteilungen): der shadow.rs-Teil braucht die neue
  watch-Schnittstelle (`writes_into` mit Puffer, `asked_any`); VI-Ms watch.rs ist umgebaut (Journal
  wird waehrend `guard()` freigegeben). Von Hand portieren, eigene Runde.
- #5655 (Views vor Lesern): nur unter Wine aktiv, auf Windows unveraendert.
- #5656 / #5660 (Maus: weicher Trigger, Radial mit Mausrad; beide opt-in): Konflikte in VI-Ms
  mouse.rs. Bei Wunsch von Hand.
- #5638 (Shader, Neubau), #5653 (Alias-Share-Schalter), #5654 (DualSense-LED), Tests/Doku.
- Aus larp main schon bewertet: #5616/#5629/#5617 (siehe VI-M 31).

Tests: larp-gpu 665, larp-hle 365, larp-loader 49 gruen. Clippy beide Wege: keine Funde in den
geaenderten Dateien.

Testlaeufe (exe 71F8A39F..., LARP_QE_STICKS=1): 17,0 / 16,7 fps (p99 62,5 / 65,9, schlechtestes
Fenster 14,9 / 13,3), kein Absturz, keine Haenger; wie VI-M 31 (17,1 / 17,0) im Rahmen der
Streuung. Screenshots: alle angesehen, keine Bildfehler (in v32-1 lief die Figur lange geduckt:
Autotest-Eingabe, kein Bildfehler).
