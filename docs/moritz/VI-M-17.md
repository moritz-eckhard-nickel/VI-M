# VI-M 17 (9.12.2026 vormittags)

Basis: VI-M 16 (tag `vim-16`). Dazu neue larp-PRs der Nacht, die die Arbeit pro Draw und beim Bauen
neuer Pipelines verkleinern (cherry-picks, `-x` nennt den larp-Commit):

| PR | Was |
|---|---|
| #4176 | draw::State merkt sich die Pipeline; RwLock statt Mutex in den RT-Walks |
| #4083 | Scratch der bereiten Slots wird wiederverwendet |
| #4169 | kleine gepackte lineare Textur-Zeilen gebündelt kopiert |
| #4228 | ziplogs: UTF-8-Puffer wiederverwendet |
| #4316 | DXIL-Bitcode direkt in Bytes (aendert den Uebersetzer-Schluessel: Shader einmal neu, schon gebaut) |
| #4404 | mips_send: O(1)-Suche, Barrieren gesammelt |
| #4212 | Tabellen-Listen per Bump-Allocator ohne Sperre (VI-M: ueber `scratch_words`, 4-Byte-Platz) |
| #4230 | rt::heap_structures-Pruefung einmal pro Befehlsliste |
| #4237 | Constants::At-Rohslots pro Befehlsliste dedupliziert |
| #4391 | Uploads in Write-Back-Speicher, falls Upload-Heap-Schreiben langsam ist (nur dann) |
| #4241 | Textur-SHADER_READ-Uebergaenge pro Liste dedupliziert und gesammelt |
| #4434 | Pipeline-Worker kompilieren denselben neuen Shader nicht doppelt (VI-M: eigene Asked-Worker bleiben) |
| #4258 | Hintergrund-Detiling auf bis zu 2 Workern (6C/12T) |

Nicht genommen: #4136, #4178, #4234 (VI-M hat dasselbe schon: `Picks::update`, `published_spans`,
`keep_two`), #4219 (kollidiert mit der Defer-Queue in list.rs), #4119 (Hybrid-CPU-Teile, Rest pro
Submission), #4175 (12 Konflikte), larp main v1.3.0 (keine CPU-Arbeit, Schattenshader kollidieren mit
VI-Ms eigenem Fix), #4057 (schon in VI-M 16 abgelehnt).

## Messung (vim-test, offene Welt zu Fuss, je ~10 min, draw-korrigiert mit fit.py)

Restabweichung von der gemeinsamen Geraden (kleiner = besser), Mittel ueber die Laeufe:

| | Median | p95 | p99 |
|---|---|---|---|
| VI-M 16 (v16-1, v16-2, v16-4, ct-1) | +0,3 ms | +0,7 ms | +0,8 ms |
| VI-M 17 (v17-1..3) | -0,4 ms | -0,9 ms | -1,0 ms |

Also etwa -0,6 / -1,5 / -1,8 ms. Bilder unveraendert (Screenshots alle 10 s).
v16-3 zaehlt nicht (Moritz hat kurz das Pad genommen).

## Sonstige Befunde des Vormittags

- `LARP_D3D12_BACKGROUND=off` (Entwicklermodus an): Median ~3 ms *schlechter* bei gleichen Draws
  (bgoff-1..3 gegen v16-1/2), p99 gleich. Der Treiber baut im Hintergrund schnellere Shader. Bleibt aus.
- Profil VI-M 16 (sampler, 90 s): Spiel 42 %, larp.exe 38 %, nvwgf2umx 13 %, nvgpucomp64 0,3 %.
  Neun Spiel-Threads je ~8 % durchgehend; kein Spin. Bei uns kein einzelner Hotspot: Tabellenaufbau
  (`stand`/`stage_lists`) ~8 %, Allokator ~5 %, Speicherlatenz beim Lesen der Deskriptoren.
- Zaehler (`LARP_CARD_TIMES=1`) pro Bild: ~13.500 Tabellen-Fills, 117.000 Eintraege, 34.000 aus der
  vorigen Fill uebernommen, ~83.000 neu uebersetzt.
- Process Lasso ProBalance senkt larp auf "niedriger als normal", sobald das Fenster nicht vorne ist
  (37x in 2 h beim Spielen am 8.12.). Empfehlung an Moritz: larp.exe von ProBalance ausschliessen.
- Maschine waehrend eines Laufs: larp 8,8 von 12 logischen CPUs, Rest ~0,8.

Werkzeug neu: `linesym.py` (Scratchpad) bildet Sampler-Adressen ueber die PDB-Zeilentabellen auf
Quellzeilen ab.
