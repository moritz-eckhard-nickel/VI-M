# VI-M 35 (10.12.2026 nachts, Nachtschleife)

Basis VI-M 34. Gesichtet: larp main bis 3575cd33c. larp hat in dieser Zeit rund 80 aeltere GitHub-PRs
nach git.larpcity.xyz gebracht (#5536) und viele alte PRs einzeln gemergt. Neue PRs: nur #5730
(Doku). vodka: main unveraendert (9ce1d88), neuer PR #196 (Fenster bei uebergrossem Swapchain), fuer
VI-M nicht noetig.

## Genommen (je Merge per cherry-pick -x -m 1, sauber)

Bildtempo und CPU:
- **#4283**: ein Thread, der noch an einem aelteren Bild arbeitet, nimmt dem neueren Bild nichts
  von dessen Warte-Budget fuer Pipelines (vorher setzte er es zurueck und wartete ein ganzes
  Budget). Konflikt nur im Testblock: die zwei Tests dieses PRs genommen, die anderen Tests
  brauchen larp-Teile, die VI-M nicht hat. Der Code-Teil ist genau der des PRs.
- **#716**: zu grosse indirekte Dispatches in vier statt zwei Teile (nur ueber 1440p Renderhoehe).

Steuerung und Menue (er spielt Maus und Tastatur):
- **#1893**: Tastatur-Fahren im Menue an/aus ohne Neustart.
- **#3669**: Eingabe wird freigegeben, wenn F10 mit gehaltenem Stick schliesst.
- **#2670**: Karte ziehen bei grossen Mausbewegungen.
- **#3574**, **#3655**, **#3279**: Menue-Kleinigkeiten (Tab sichtbar, `;`/`#` in Pfaden, Texte).

Grafik und Laden:
- **#4257**: die FidelityFX-Bibliotheken laden aus dem Ordner des Loaders (FSR).
- **#2911**: Barrieren: eine Textur mit ACCESS_COMMON-Paar wird abgewiesen (D3D12.X).
- **#3541**, **#4042**, **#1117**, **#2668**: andere Karten, Wine, Ultrawide (fuer ihn ohne Wirkung).

Stabilitaet: #3695, #3263, #3271, #3162, #4003, #4023, #4275, #4303, #4428, #4353, #3284, #3102.
Diagnose, Werkzeuge, Tests, Doku: #3907, #4284, #3575, #2633, #4065, #4054, #3590, #3619, #2574,
#4124, #3614.

## Nicht genommen

- **Shader-PRs** (#3436, #3260, #3261, #2998, #3531, #4426, #5457, #5460, #3110): jeder aendert den
  Shader-Uebersetzer, also ~1 h Shader-Neubau beim ersten Start. Interessant fuer spaeter:
  #4426 (Sonnenschatten-Mips auf NVIDIA einen Texel daneben: dunkle 16x16-Quadrate) und
  #5457/#5460 (RT- und Mesh-Shader schneller). Nur gesammelt in einer Runde mit Ansage.
- **#4219** (wiederverwendete Listen nicht unnoetig leeren, CPU): 6 Konflikte in VI-Ms `draw.rs`
  und `list.rs`. Kandidat fuer eine eigene Runde.
- **#3364** (jeder Tasten-/Mausdruck kommt auch bei Rucklern an): 7 Konflikte in VI-Ms `mouse.rs`
  (Q/E-Sticks). Kandidat, von Hand.
- **#4189** (bei zwei gehaltenen Puzzle-Tasten bewegt die Maus nur den zuletzt gedrueckten Stick):
  widerspricht VI-Ms Q+E-Kurzschluss (beide Sticks zusammen, sein Wunsch).
- **#2045**, **#3321**, **#4568**, **#4570**, **#4408**, **#4079**, **#3563**: Konflikte in VI-Ms
  `mouse.rs`, `settings.rs`, `frame.rs`.
- **#3169** (AMD), **#2577** (FG 4x, er nutzt 2x), **#2335** (RT-Zaehler, VI-M hat es seit
  VI-M 14), **#4581** (wait-Befehle, VI-M schreibt sie beim Laden um), **#4169** (schon drin),
  **#2469**, **#3899**, **#3298**, **#4238**, **#4356**, **#3235**, **#4373**, **#4461**, **#3130**,
  **#3606**: Konflikte, schon drin oder nicht fuer ihn.
- **#5536** (80 PRs auf einmal): Konflikte in 30 Dateien; die Einzel-Merges oben decken einen Teil.

## Tests

larp-gpu 693, larp-hle 377, larp-loader 62, larp-formats, larp-game, larp-core, larp-pe, larp
gruen. Clippy beide Wege: keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 35 (exe 1E349F6A..., LARP_QE_STICKS=1): 16,9 / 16,8 fps (p99 63,4 / 64,3, schlechtestes
Fenster 13,9 / 13,8), kein Absturz, keine Haenger; wie VI-M 34 (16,6 / 16,8). FSR laedt weiter
(Log: FidelityFX loader, Frame-Generation 3.1.6). Screenshots (2 x 73) alle angesehen: keine
Bildfehler (das weisse Bild bei 10 s ist das sich oeffnende Fenster).
