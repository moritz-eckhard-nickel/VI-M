# VI-M 33 (10.12.2026 abends)

Basis VI-M 32. Gesichtet: larp main bis 5b7bb08ec (#5681), larp-PRs #5667 bis #5700, vodka main
f57e5a4 (v0.5.1, unveraendert) und die vodka-PRs bis #163. Erstes Stueck aus vodka.

## Genommen

Aus larp (cherry-pick -x):
- **#5646** `perf(gpu)`: card_dirty ohne Sperre, wenn keine Karten-Kopie sich geaendert hat, und der
  Schreib-Waechter fuellt einen wiederverwendeten Puffer statt bei jeder Abfrage eine neue Liste zu
  machen (`watch::writes_into`, `watch::asked_any`). Von Hand angepasst: VI-Ms `watch.rs` gibt das
  Journal waehrend `guard()` frei (`PENDING_GUARD_PAGES`); `writes_into` folgt diesem Aufbau an allen
  drei Rueckgabestellen. Der shadow.rs-Teil ging ohne Konflikt durch. Fuer die alten Tests gibt es
  `writes()` nur noch als Test-Huelle.
- **#5681** `fix(gpu/copyback)`: Teilressource und Fehlerwerte von GetCopyableFootprints geprueft.
- **#5676** `fix(loader)`: Fehler beim Leeren des Stub-Caches wird gemeldet.
- Tests: #5679, #5682, #5683, #5684, #5687.

Aus vodka (skuza-oss/vodka, GPL-3.0, Port der Idee von Hand), ein Commit `c76b4b1d0`:
- **VB/IB-Dedup** (vodka 2d1dc51, skuza-oss): setzt das Spiel dieselben Vertex-/Indexpuffer noch
  einmal, bleibt die Aufnahme stehen (`set_vertex_buffers`, `clear_vertex_buffers`,
  `set_index_buffer`). Der Schluessel `InputKey` sagt weiter, wann neu aufgenommen werden muss.
- **Draw-Zaehler je Thread** (vodka 45c0aaf, skuza-oss): `DRAWN`/`DISPATCHED` sind 16 Teilzaehler
  auf eigenen Cache-Zeilen statt einem, den alle Aufnahme-Threads bei jedem Draw treffen.
- **Zaehler-Abkuerzung inline** (vodka 2d1dc51, skuza-oss): `tablefill::add` und
  `cardzones::times` pruefen inline und zaehlen ausserhalb.

Eine Hilfs-Sichtung hat alle vodka-CPU-Wellen gegen VI-M geprueft. Das meiste hat VI-M schon in
eigener Form (minimaler SetRoot32BitConstants-Bereich, `used_pipeline` ohne Zuteilung,
`resource::hosted` ohne Sperre, `rt::live` ohne Klon, WAITING_LEN, mips einmal je Bild).

## Exp: VI-M 33exp1 (eigener Starter)

- **byte_views-Cache** (vodka 2d1dc51 / 9ac7af7, skuza-oss): eine Pufferansicht, die in derselben
  Liste noch einmal gebunden wird, behaelt ihren Slot (Schluessel: Heap, Record, Art,
  `stage::seq`). Sicherer als bei vodka: `readable()` laeuft auch beim Treffer, Texturansichten werden
  nie wiederverwendet. Aus mit `LARP_BYTE_VIEWS_REUSE=0`. Zweig `exp33`, Tag `vim-33exp1`.
  Riskant, weil eine veraltete Ansicht falsche Bilder geben koennte.

## Nicht genommen

- **#5690 bis #5698** (MrHumanRebel, 36 Commits): Speicher auf 6-GB-Karten (Texturhaufen
  verdichten, Alias-Pool kachelweise, UI-Ziele halbe Groesse), dazu Kopien frueher senden, Mip-Texturen
  auf Threads und direkt in den Kartenspeicher schreiben. Jeder Commit hat Konflikte in VI-Ms
  `cardmem.rs`, `texheap.rs`, `heaps.rs`, `sparse.rs` und `host.rs`. Seine Karte hat 12 GB, der
  Speicherteil bringt dort nichts. Die CPU-Teile (#5696 bis #5698) bauen auf dem Speicherteil auf.
  Fuer eine eigene Runde merken.
- **#5673** (Present und Grafik-Queue unter einer Sperre, gegen einen Treiberabsturz): Present haelt
  dann den Abgabe-Thread an, Risiko fuer das Bildtempo mit FSR-FG. Kein solcher Absturz bei ihm.
- **#5668** (FG-Frist): Konflikt in `dlssfg.rs`, FG-Feinschliff.
- **#5672**, **#5663** (Rest), **#5653**, **#5645**, **#5699**, **#5700**: Konflikte, nur Meldungen
  oder Tests.
- **#5686** (Tuerkisch), **#5677/#5678/#5688/#5689** (Doku): nicht noetig.
- **#5660** (Mausrad im Radial, opt-in): Konflikt in VI-Ms `mouse.rs`, nur auf Wunsch.
- vodka-PRs: #150/#151 (DLSS-G, Ray Reconstruction), #152/#142 (Shader, Neubau), #153
  (Offline-Uebersetzung), #138/#139 (Bildschirm wach, Watchdog), #137/#163/#74/#75/#82/#83
  (Starter, Skripte, Ultrawide): fuer VI-M nicht noetig.
- vodka verworfen (mit Grund): `rt::read` ueber `copy_known` (umgeht den Schutz gegen Umbauten),
  shape_number-LRU (VI-M hat den Cache gegen ein Leck absichtlich klein), HostHeap::make_from ohne
  Sperre, Memo-Span-MRU, standing-table-Abkuerzungen, heapfeed-Coalescer (zu gross), alles mit
  Thread-Prioritaeten oder Ton (vodka v0.5.1 hat das selbst zurueckgenommen).

## Tests

larp-gpu 673 (einzeln; im Verbund wackelt nur der bekannte `held_pix`-Test, einzeln 5 von 5 gruen),
larp-hle 365, larp-loader, larp-game, larp-core, larp-pe gruen. Clippy beide Wege: keine Funde auf
neuen Zeilen.

## Testlaeufe

VI-M 33 (exe EDD7BB65..., LARP_QE_STICKS=1): 16,7 / 16,6 fps (p99 65,5 / 66,5, schlechtestes
Fenster 13,4 / 12,9), kein Absturz, keine Haenger. VI-M 32 hatte 17,0 / 16,7: im Rahmen der Streuung
an der harten Teststelle (alle Versionen seit 20exp1: 16,6 bis 17,2), kein Einbruch.

VI-M 33exp1 (exe 15749E8F...): 16,7 / 16,8 fps (p99 65,4 / 64,0, schlechtestes Fenster 13,4 /
14,0), kein Absturz, keine Haenger.

Screenshots (4 x 73) alle angesehen: keine Bildfehler, auch im Exp keine falschen oder flackernden
Flaechen. Ein heller Fleck in v33-2 bei 250 s ist ein Ast direkt vor der Kamera.
