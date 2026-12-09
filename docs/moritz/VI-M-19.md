# VI-M 19 (9.12.2026 nachts)

Basis VI-M 18. Neu aus larp:

- #5104 `perf(gpu/host)`: fertige small_list/copy_list-Leases und gehaltene Shadows gehen an
  `larp-reaper`; ein Allocator wird nur inline zurueckgesetzt, wenn keiner frei ist. Weniger
  `ID3D12CommandAllocator::Reset` auf dem Submit-Thread.
- #4774 `perf(gpu/safecopy)`: SSE2-Pfad fuer Lesekopien bis 1 KiB (plus Doku-Commit).

Nicht uebernommen (Konflikte, spaeter): #4914 (Scratch-Chunk, host.rs), #4911 (gepoolte Heaps fuer
Buffer-Kopien bis 1 MiB, heaps.rs), #4910 (Streaming-Burst im Heap-Pass, descriptor.rs).

Messung: eine Lauf t19-1 (19,7 fps, p99 57,6 ms, 5986 Draws) vor dem Abbruch; Moritz testet von Hand.
Tests: larp-gpu 624 gruen; Clippy unveraendert (71 / 88 vorbestehend).

Ab jetzt (Moritz, 9.12. 23:20): jede Nacht neue PRs und Upstream einbauen, je 2 Testlaeufe mit
Bildern (Bildfehler?) und fps (kein massiver Einbruch gegen vorher), dann 1,5 h warten, wieder.
