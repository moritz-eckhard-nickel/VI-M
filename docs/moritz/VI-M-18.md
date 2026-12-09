# VI-M 18 (9.12.2026 abends)

Basis: VI-M 17 (vim-17) mit dem Werkzeug aus 17.1 (`LARP_SLOW_FRAMES`, Hitch-Messer aus ohne
`LARP_HITCH_CPU=1`). `LARP_D3D_BG=free` aus 17.1 ist wieder aus: Moritz fuhr durch die Stadt mit
13-15 fps bei 7000-9500 Draws, am Abend davor 18,5 fps bei gleichen Draws. Der Test am Haus zeigte
das nicht (dort haben NVIDIAs Hintergrund-Compiler wenig zu tun).

## Neu

- Fruehe Kopien (`host::heap_early`, nach larp PR #4495 von Hand portiert): sobald 512 KiB
  Heap-Feed-Kopien oder Uploads genommener Buffer/Buffer-Objekte warten, gehen sie sofort auf die
  Copy-Queue, wo gerade keine Submission vorbereitet wird (`try_lock`). Die naechste Submission geht
  wie vorher hinter sie (`behind_copies`); ihre Upload-Buffer haelt `EARLY_HELD` bis diese fertig
  ist. VI-M zaehlt auch die Kopien der Heap-Feed-Shards. Die Pieces bleiben, anders als im PR, auf
  der Copy-Queue hinter den Tiles. Aus: `LARP_EARLY_COPIES=0`.
- Strg+F5 statt F5 fuer "Zu-Fuss-Modus erzwingen": F5 ist unter larp die Menue-Taste des
  Kerosene-Trainers und schaltete den Modus mit (Auto fuhr mit Maustasten, W/S taten nichts).

## Messung (bench-nach-prolog, 2 Laeufe je Seite, abends; alle Versionen abends ~4 ms langsamer als vormittags)

| | fps | Median | p99 |
|---|---|---|---|
| VI-M 18 | 20,6 / 21,0 | 47,9 / 47,5 | 57,4 / 57,1 |
| VI-M 18, `LARP_EARLY_COPIES=0` | 19,1 / 19,3 | 52,2 / 52,1 | 58,9 / 57,9 |
| VI-M 17 | 19,7 / 19,0 | 51,1 / 52,8 | 58,3 / 58,0 |

Draws 5650-6200 in allen Laeufen. Beim Fahren noch nicht gemessen (es gibt keinen Fahr-Autotest).

Nachmessung 21:20-22:30, 3 Paare VI-M 18 gegen VI-M 17 (gleiche Bedingungen):

| | fps | Median | p99 |
|---|---|---|---|
| VI-M 18 | 20,9 / 18,8 / 20,1 | 47,8 / 53,0 / 49,3 | 56,2 / 60,4 / 57,2 |
| VI-M 17 | 20,7 / 19,9 / 19,2 | 48,4 / 50,5 / 52,0 | 57,6 / 58,5 / 58,8 |

Alle 5 Paare zusammen, draw-korrigiert (fit.py): Median etwa 0,45 ms, p99 etwa 0,6 ms besser; im
Mittel 20,3 gegen 19,7 fps. Der Gewinn ist also eher 0,5 fps als die 1,5 fps der ersten zwei Paare;
die Laeufe streuen um +-1 fps.

## Nicht uebernommen

- larp main erneut: 31 Konflikte (Shader-IR, draw.rs, heaps.rs), frueher ohne CPU-Gewinn.
- Rest von PR #4495 (6-GB-Karten: Pressure, Chunk-Verschieben, Mip-Threads): baut auf Teilen auf,
  die VI-M nicht hat; gedacht fuer 6-GB-Karten.
