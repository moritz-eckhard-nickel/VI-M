# VI-M 20 (10.12.2026 nachts)

Basis VI-M 19 (+ launch.ps1 behaelt ein vom Starter gesetztes `LARP_DEFER_RECORD`). Neu aus larp:

- #4910 `perf(gpu)`: Aenderungsprotokolle der Deskriptoren groesser (`ENDED_LOG` 1<<16 -> 1<<18,
  stage `LOG` 65536 -> 1<<18, `MET_LOOK` 4096): ein Streaming-Schub beim Zielen liess den
  Heap-Pass auf alle ~90.000 Slots zurueckfallen (~0,1 s). Konflikte: VI-M hatte die Logs schon
  vergroessert; PR-Werte genommen, Tests beider Seiten behalten.
- #4914 `perf(gpu)`: Scratch-Chunks wachsen 1. Chunk -> 1 MiB -> voller Chunk. Konflikt nur bei
  Tests (beide behalten).

Starter: VI-M-20-starten.cmd (ohne Record-Worker) und VI-M-20exp1-starten.cmd (6 Worker).
Tests: larp-gpu 627 gruen. Messung: Moritz von Hand; Vergleich mit vim19/vim19exp1-Testlaeufen.
Nicht uebernommen: #4911 (gepoolte Heaps fuer Buffer-Kopien bis 1 MiB; heaps.rs-Konflikt, spaeter).
