# VODKA als Quelle (ab 10.12.2026 abends)

Moritz: von https://github.com/skuza-oss/vodka "inspirieren lassen", Code und PRs uebernehmen, immer
mit Credits. Lokal: `E:\gta6\vodka-git` (bare, `refs/heads/*` und `refs/pr/*`).

- Lizenz: GPL-3.0 (wie larp), Uebernahme erlaubt; Credits in jedem Commit
  (`Ported from skuza-oss/vodka <hash> (<Autor>)`), in der VI-M-NN.md und in der README.
- Basis: CNFs urspruengliches larp `src_3` (67a25de), nicht LarpCity. Dateien und Strukturen weichen
  stark ab (kein `frame.rs`-SPIN_MARGIN, kein `placement.rs` in VI-M); cherry-pick geht kaum, meist
  Port der Idee von Hand.
- Viele vodka-Commits sind selbst Ports von larp-PRs (Nummern wie #3863, #4037, #4477): erst pruefen,
  ob VI-M die schon hat.

## Erste Sichtung (Stand vodka main f57e5a4, v0.5.1, 134 Commits, 16 PRs)

Eigene vodka-CPU-Arbeit (Kandidaten, je einzeln pruefen):
- 8d16ed3 Wave 1: Memo-Span-MRU, direkte persistente Tabellen, SHAPE_INDEX getaggt, TLS-thin-Pool.
- 45c0aaf / 82fd387 Wave 2/2B: geteilter (sharded) heapfeed-Coalescer, sharded Draw-Zaehler,
  HostList-Dirty-Maske, Submit ohne Zuteilung.
- 6ccc959 Wave 3: standing table ohne Kopie, SoA Memo16, HostList::uses MRU.
- a89d025 / 0208882 / 43d60e8 / 225e47f Phase 1-4: 6C-Scheduler, NVIDIA-Compiler-Drosselung,
  lock-free heaps, O(1) mips_send, lock-free HostHeap::make_from, 6 Translator-Threads.
- abd2817 / 2d1dc51 / 9ac7af7 Wave 5-8: D3D-Hintergrund-Threads drosseln (VI-M 9 hat Aehnliches),
  byte_views-Cache (~2500 SRVs/Bild), rt::read ohne Syscall, table_reading ohne RwLock,
  Batch-Stealing in thin::submitted, SetRoot32BitConstants minimal.
- f57e5a4 v0.5.1: Rueckbau von Prioritaets-Senkungen (Ton-Knistern, Takt). Lehre: Audio-Threads nie
  unter HIGHEST/TIME_CRITICAL druecken. Enthaelt larp #5602 (VI-M 31: bewusst nicht, Fence-Wecken).

Offene vodka-PRs mit Bezug: #138 (Bildschirm wach halten, nicht in totes Fenster praesentieren),
#139 (Watchdog-Fehler einordnen), #142 (Shader, Neubau), #150/#151 (DLSS-G, er nutzt kein FG).

Nicht fuer VI-M: Launcher, MFG-Unlocker/DLSS-G/XeSS (kein FG), AMD-Teile, i18n.
