# VI-M 29exp2 (10.12.2026 nachmittags)

Auf Moritz' Wunsch ("5464 und 5498 als exp2"): VI-M 29 + larp #5498 (wie exp2.1, 618e99d62)
+ larp #5464, von Hand portiert.

#5464 (Raytracing-Fehlerkorrektur):
- Ein Auffrischen (PERFORM_UPDATE) einer RT-Struktur an Ort und Stelle ist nur erlaubt, wenn sie
  mit denselben Flags und derselben Geometrie-Anordnung gebaut wurde (D3D12-Regel). Sonst wird
  sie neu gebaut. Vorher prueften larp und VI-M nur Ebene und ALLOW_UPDATE.
- Zwei Bauten in einem Stapel, deren Scratch- oder Zielspeicher sich ueberlappen, bekommen eine
  UAV-Sperre dazwischen (sonst kann der zweite dem ersten dazwischenschreiben). Getrennte Bauten
  bekommen keine.
Bei VI-M: VI-M bereitet Jobs in `prep_job` vor (Einzel- und Stapel-Pfad); die Pruefung steht dort
nach VI-Ms `resolve_job_flags` (bleibt mit seinen Tests). `Structure` merkt sich `build_flags` und
`geom_sig` (auch beim Kopieren), `MappedSnap` traegt sie. Tests von upstream uebernommen.

Erwartung: Bild eher sauberer bei RT-Spiegelungen/-Schatten (falls es dort Fehler gab), etwas mehr
GPU-Arbeit (mehr volle Neubauten, ein paar Sperren). Kein fps-Gewinn erwartet; #5498 gleicht das
eventuell aus.

Tests: larp-gpu 645 (held_pix_drains wackelt unter Last wie bekannt, einzeln gruen), larp-hle 358,
larp-game 72 gruen, die drei neuen RT-Tests gruen. Clippy beide Wege: nur alte Funde (rt.rs
959/5175 = frueher 932/5039, verschoben).
Starter: VI-M-29exp2-starten.cmd.

Testlaeufe (Strasse mit dichtem Gruen, exe 7D9B7198..., LARP_QE_STICKS=1): 17,2 / 16,9 fps (p99
62,7 / 65,4, schlechtestes Fenster 13,6 / 13,2), kein Absturz; VI-M 29 16,9 / 16,9 (p99 64,8 / 64,6).
Kein Unterschied ausser Streuung. Screenshots: alle angesehen, keine Bildfehler (helles Band in
x2-2/034 = Ast direkt vor der Kamera).
