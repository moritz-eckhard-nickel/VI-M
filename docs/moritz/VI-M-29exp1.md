# VI-M 29exp1 (10.12.2026 nachmittags)

Auf Moritz' Wunsch ("als vim29exp1 machen und dann mehrere viele screenshots ob bildfehler gibt"):
VI-M 29 + larp PR #5479 `perf(gpu): detile large addressable BC mips on card`.

Was es tut: grosse 2D-BC-Mip-Stufen (komprimierte Texturen), die beim Streaming geladen werden,
entkachelt jetzt ein Compute-Shader auf der Grafikkarte statt der Prozessor. Spart CPU-Arbeit
beim Nachladen (CPU ist die Wand), kostet etwas GPU-Zeit.

Anpassungen an VI-M (Commit a1e222a58):
- mips.rs `landed()`: VI-M stellt den Upload einer Aenderung nur ein, wenn ihr Lesen nicht
  fehlschlug; jetzt auch, wenn nur Karten-Entkachelungen (`d.gpu`) entstanden sind, sonst gaelten
  ihre Stufen nie als fertig (wichtig fuer #5405 FILLED_LEVELS).
- mips.rs `detile()`: VI-Ms wiederverwendete Scratch-Vektoren bleiben, nur ueber die CPU-Teile.
  Geladene Texturen und die verzoegerten Detiles von VI-M bleiben auf der CPU.
- host.rs: VI-M buendelt Kopien in Wellen; eine Karten-Entkachelung wird sofort aufgezeichnet,
  darum wird die offene Welle vorher geleert (ein frueherer Upload in dieselbe Textur bleibt davor).
- detile_gpu-Test laeuft ohne D3D12-Debug-Schicht (hier nicht installiert): auf der RTX 3060
  Byte fuer Byte gleich wie die CPU-Entkachelung (BC1/3/4/5/6H/7, alle Swizzles).

Tests: larp-gpu 645 (+ GPU-Vergleichstest mit --include-ignored), larp-hle 358, larp-game 72 gruen.
Clippy beide Wege: kein Fund auf neuen Zeilen.

Starter: VI-M-29exp1-starten.cmd. Kein Schalter zum Ausschalten (wie upstream); zurueck mit
VI-M-29-starten.cmd.

Testlaeufe (Strasse mit dichtem Gruen, exe 577EA0A8..., LARP_QE_STICKS=1), 3 Laeufe:
- e29-1: 16,4 fps, Median 60,5, p99 73,2, schlechtestes 5%-Fenster 9,5 fps (7.246 Draws, viel)
- e29-2: 16,4 fps, Median 60,6, p99 68,4, schlechtestes Fenster 12,6
- e29-3: 16,8 fps, Median 59,4, p99 63,9, schlechtestes Fenster 14,0
VI-M 29: 16,9 / 16,9, p99 64,8 / 64,6. Kein Gewinn messbar, in 2 von 3 Laeufen etwas laengere
langsamste Bilder (kein massiver Einbruch). Kein Absturz, keine Hitches.
Screenshots: alle 219 angesehen (Uebersichten je 25 Bilder): keine kaputten, schwarzen oder
blockigen Texturen. Unscharfe Bilder nur, wo die Kamera in einem Ast/Auto steckt (e29-1 061,
e29-3 059), wie in frueheren Laeufen.
Urteil: Bild ok, fps an der Teststelle nicht besser. Bleibt Exp, sein Handtest entscheidet
(Streaming beim schnellen Fahren ist, wo es helfen koennte; das misst der Autotest nicht).
