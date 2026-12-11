# VI-M 37 (11.12.2026 nachts, Nachtschleife)

Basis VI-M 36. Gesichtet: larp main b09438524..cc87ef841 (2 Merges), neuer larp-PR #5732.
vodka: main 9ce1d88..901ec6c (v0.5.3 und v0.5.4), neuer PR #233.

## Genommen

- **Eigener Maus-Thread** (Schalter `LARP_MOUSE_RAW_THREAD=1`, im Standard aus), aus vodka
  79a6612 (skuza-oss, `vodka-raw-mouse` in `crates/larp-hle/src/mouselook.rs`, GPL-3.0),
  angepasst an VI-Ms `gameinput/mouse.rs`. Die Maus meldet ihre Bewegung (Raw Input) an ein
  unsichtbares Fenster auf einem eigenen Thread (`vim-raw-mouse`, Prioritaet ueber normal). Die
  Bewegung wird gezaehlt, wenn sie kommt, und wartet nicht mehr auf die Nachrichtenschleife des
  vollen Spiel-Threads, die nur einmal pro Bild laeuft. Bei 1000-Hz-Maus und ~17 fps nimmt das
  dem Spiel-Thread bis zu ~60 Fensternachrichten pro Bild ab.
  - Der Teil, der einen Bericht liest, ist jetzt eine Funktion (`take_raw_report`), die beide
    Wege nutzen; der alte Weg ueber das Spielfenster bleibt, wenn der Schalter aus ist oder der
    Thread nicht startet.
  - Karte: solange die Karte offen sein kann, stupst der Thread das Spielfenster mit einer
    eigenen Nachricht an; dessen Thread prueft die Karte und gibt die Maus frei wie bisher.
  - Q/E-Sticks (`LARP_QE_STICKS`) lesen dieselben Zaehler wie vorher.
  - Die Cursor-Klammer wird vom Thread aus geprueft (wie vorher bei jedem WM_INPUT).
  - Starter `VI-M-37exp1-starten.cmd` schaltet ihn ein (gleiche exe).

## Nicht genommen

- larp **#2268** (Overlay: Abgriffe flach, Upload-Puffer im Pool): 4 Konflikte gegen VI-Ms
  Overlay, das das Leistungsfeld schon auf seinem eigenen Thread zeichnet.
- larp **#2676** (Speicherkonto bei Budget-Ueberschreitung als info): nur Logging, 4 Konflikte
  gegen VI-Ms eigenes `LARP_MEM_LOG`.
- larp-PR **#5732** (DLSS Ultra Quality): nur DLSS, er nutzt FSR.
- vodka v0.5.3/v0.5.4, sonst: die meisten portierten larp-Fixes (#5488/#5522, #5122/#5470,
  #5466, #5473, #5461, #5490, rt_read/rt_write) und DirectStorage-Prioritaet NORMAL,
  Alias-Pool-Residenz HIGH, Worker nach RAM hat VI-M schon. Async-Compute-Barrieren: VI-M hat
  keine Compute-Listen. #5464 (PERFORM_UPDATE) liegt als VI-M 29exp2 bei ihm zur Beurteilung.
  Wenderaten-Grenze (Patch im Spielcode an fester Adresse): nie. DLSS-G, MFG, XeSS, Reflex,
  Launcher, Make-up-Shader (Shader-Neubau): nicht fuer ihn / bewusst draussen. #1816
  (Wasser-Saum), BLAS-Slab #158, F10-fps live (#219): Kandidaten fuer spaeter, von Hand.
- vodka-PR **#233** (16:10-Aufloesungen): er spielt 1920x1080.

## Tests

larp-hle 391, larp-gpu 708 gruen. Clippy beide Wege: keine Funde auf neuen Zeilen.

## Testlaeufe

exe 7B51230E..., je 10 min, LARP_QE_STICKS=1:
- Standard (Maus-Thread aus): 16,9 / 16,8 fps (p99 66,0 / 65,3), wie VI-M 36 (16,8 / 16,8).
- Mit LARP_MOUSE_RAW_THREAD=1: 16,6 / 17,1 fps (p99 67,5 / 63,3); Log: "Raw Input on its own
  thread". Im ersten Lauf fuhr `tasten-test.ps1` Tastatur und Maus per SendInput (W halten, Maus
  allein, Q/E + Maus): die Kamera drehte; danach ging die Figur geduckt (vom Tastentest, im
  zweiten Lauf ohne Tastentest nicht). Im zweiten Lauf griff ein Hund an, die Figur starb
  (Grau, Schwarz, Weiss, Neustart in der Stadt): Spielgeschehen.
- Kein Absturz, keine Haenger, keine Bildfehler (sheets33/v37-*, v37m-*). Ob sich die Maus
  ruhiger anfuehlt, kann nur er sagen: VI-M-37exp1-starten.cmd.
