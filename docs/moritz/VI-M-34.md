# VI-M 34 (10.12.2026 nachts, Nachtschleife)

Basis VI-M 33. Gesichtet: larp main bis 712074ef1 (#5714), larp-PRs #5701 bis #5729, vodka main
9ce1d88 (v0.5.2) und vodka-PRs bis #186.

## Genommen

- **#5712** `fix(hle)`: eine Registry-Abfrage mit gesetztem reservierten Zeiger wird abgewiesen.
- **#5706** `perf(gpu)` (subbon), **opt-in**: `LARP_SUBMIT_AHEAD=1` legt das Vorbereiten und
  Abschicken der Befehlslisten (und die Signal/Wait-Aufrufe dahinter) auf einen eigenen
  FIFO-Thread; der Spiel-Thread kehrt zurueck, sobald die Listen abgenommen sind. Aus (Standard): der
  Weg bleibt wie bisher. Von Hand angepasst: VI-M hat `pipeline/manifest.rs` nicht (weggelassen),
  `held` ist ein `VecDeque` (`push_back`), und eine Queue mit gehaltener Arbeit geht ueber
  `waiting_add`, das auch VI-Ms sperrfreies `WAITING_NONEMPTY` setzt (ohne das haetten die
  schnellen Pruefungen die wartende Queue uebersehen).

## Exp: VI-M 34exp1 (gleiche exe, eigener Starter)

`VI-M-34exp1-starten.cmd` startet VI-M 34 mit `LARP_SUBMIT_AHEAD=1`. Kein eigener Bau.

## Nicht genommen

- **#5718** (clzero-Schleifen beim ersten Fehler umschreiben): VI-M schreibt sie schon beim Laden
  um (`zero_loops=10`), im Spiel wird praktisch nichts mehr nachgebildet. Dazu 3 Konflikte mit
  VI-Ms Decodier-Cache.
- **#5717** (pieces fast, opt-in): 7 Konflikte in `pieces.rs`.
- **#5719** (Kopien in place, opt-in), **#5707** (direkte GPU_UPLOAD-Schreiber, opt-in):
  Konflikte in `heapfeed.rs`, `shadow.rs`, `xmem.rs`.
- **#5708** (Treiber-Shader-Cache aus dem Arbeitsspeicher nehmen, opt-in): Arbeitsspeicher, kein
  CPU-Hebel.
- **#5690** (in larp main: Streaming-Druck auf 6-GB-Karten): Konflikte in `cardmem.rs`, seine Karte
  hat 12 GB.
- **#5710**, **#5714**, **#5699**, **#5700**: Konflikte, Pruefungen und Tests.
- vodka v0.5.2: DLSS-FG/Streamline-Pacing (er nutzt FSR-FG), COM-Pinning in `list/thin.rs`
  (gibt es in VI-M nicht), Wetter-Fix (Spiel-Hooks, opt-in), Launcher. vodka-PRs #178 (auf
  Pipelines warten), #182/#183 (DLSS-G-Pool), #186 (Alias-Pool-Residenz unter 10 GiB): nicht fuer
  seine Karte oder FG-Weg.

## Tests

larp-gpu 675, larp-hle 366 gruen. Clippy beide Wege: keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 34 (exe C3CD7E4B..., LARP_QE_STICKS=1): 16,6 / 16,8 fps (p99 66,6 / 64,7, schlechtestes
Fenster 13,1 / 13,9), kein Absturz, keine Haenger; wie VI-M 33.

Mit `LARP_SUBMIT_AHEAD=1` (34exp1): 17,8 / 17,0 fps (p99 65,3 / 64,5, schlechtestes Fenster 11,8 /
13,8), kein Absturz, keine Haenger. Das Log zeigt die Arbeit des Threads ("submit ahead ... title
submissions"). Zwei Laeufe sagen nichts Sicheres ueber kleine Unterschiede; er urteilt von Hand.

Screenshots (4 x 73) alle angesehen: keine Bildfehler. In x34-1 bei 450-470 s roter Schleier,
Schwarz und Luftbild: die Figur wurde von der Polizei erwischt (zwei Sterne, Leben leer) und
wiederbelebt, Spielgeschehen.
