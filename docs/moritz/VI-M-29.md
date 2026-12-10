# VI-M 29 (10.12.2026 nachmittags, Nachtschleife)

Basis VI-M 28. Neu aus larp main (be4c52ed1..d4592b398), per cherry-pick -x:

- #5470 `fix(gpu/shadow)`: entfernte und ersetzte Schatten-Kopien werden ausserhalb der
  BUFFERS-Schreibsperre freigegeben (weniger Wartezeit anderer Threads). Konflikt nur zwischen
  Testmodulen (beide behalten).
- #5488 `fix(gpu/descriptor)`: `Shifts` besitzt seinen Puffer, damit `stage::REGION` nie eine
  freigegebene Abbildung beschreibt. Konflikt in der Feldliste von `HostHeap`: VI-M hat statt der
  `buffers`-Sperre ein Bitfeld, behalten; nur der `shifts`-Typ von larp. Der neue Test steht bei VI-M
  in `heap_pass_tests` und bekam die Importe.
- #5469 Geraeteverlust meldet wartende Freigaben, #5473 Stream-Shader-Bytecode unausgerichtet lesen,
  #5480 Padding in GameLicense nullen, #5484 RT-Barriere vor `rt::copied`, #5490 xasync haelt Queue
  und Callback vor dem Status.

Nicht genommen:
- #5464 (in larp main als 86ae4598a): RT PERFORM_UPDATE, Konflikte mit VI-M `prep_job` (wie in VI-M 28).
- #5461, #5466: hat VI-M schon (VI-M 28).
- larp main 478d13d3f (#5471 rechter Stick per Tastatur im F10-Menue): Steuerung, kollidiert mit
  seinen Q/E-Sticks; nicht ohne seinen Wunsch.
- #5504 (Heap-Pass-Fertigmeldung nach dem Aufnehmen): 5 Konflikte in draw.rs, dem Aufnahmepfad
  der 6 Record-Worker. Spaeter mit Ruhe.
- #5479 (grosse BC-Mips auf der Karte entkacheln, spart CPU): 5 Konflikte in mips.rs/host.rs mit der
  VI-M-Streaming-Logik (#5399/#5405) und Bildrisiko (falsch entkachelt = Muelltexturen). Kandidat
  fuer einen Exp-Build.
- #5497 (Root-SRVs SLOT_STRIDES/SLOT_SHIFTS als DATA_STATIC_WHILE_SET_AT_EXECUTE): VI-M schreibt die
  Shift-Tabelle waehrend des Laufs (`write_shift`), das verletzt die Zusage; Bildfehler-Risiko.
- #5498 (PREFER_FAST_TRACE fuer statische BLAS): Konflikt in rt.rs.
- #5475/#5476/#5477/#5478 (grosse Shader-/Barrieren-Umbauten, Shader-Neubau), #5499 (nur >= 14 GiB),
  #5501/#5502 (Barrieren, Bildrisiko), #5500 (Tastensymbole), #5493, #5481.

Tests: larp-gpu 642, larp-hle 358, larp-game 72 gruen (held_pix_drains wackelt unter Last wie
bekannt, einzeln 3x gruen). Clippy beide Wege: kein Fund auf neuen Zeilen.

Testlaeufe (Strasse mit dichtem Gruen, exe 398EC952..., LARP_QE_STICKS=1): 16,9 / 16,9 fps (Median
59,2 / 59,5, p99 64,8 / 64,6), kein Absturz, keine Hitches; VI-M 28 17,1 / 16,8. Screenshots sauber.
