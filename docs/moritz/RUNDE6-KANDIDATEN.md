# Runde 6: Kandidaten (Stand 2026-11-30, 02:25)

Basis wird Runde 5 (`08d92246`). Noch nichts davon ist gemergt.

## Upstream, laut Scan sauber gegen Runde 5
- **#3551**: Umgemappte Texturen werden nach der Grace-Zeit ihrer Tabelle erneut in die Queue gestellt (Pop-in).
- **#3043**: Format-übergreifendes CopyTextureRegion/CopyResource läuft über einen Buffer (#2914, Bildfehler).
- **#3389**: Skalare cmov werden übersetzt (Shader-Korrektheit).
- **#3553**: DirectStorage liest durch die View der Section.
- **#3126**: XMem: Reservierungen werden nur auf Wunsch write-watched (CPU).
- **#3533**: Leerlaufzeit des Soft-Budgets einstellbar.
- **#3065**: Ambient-Tiefentabelle.
- **#3073**: Optionen, darunter `VICTORY_RESIDENCY_LIMITED`.
- **#2804** (`VICTORY_SHAPE_CACHE`) und **#3523** (`VICTORY_GUARD_SPIN`): beide opt-in, zum A/B-Testen.
- **#3072**: Reflex ohne Framegen (Latenz, keine FPS).
- **#2689**: Fullscreen-Proportionen.
- **#3086** und **#1674**: Diagnose und Tests.

## Upstream mit Konflikt, lohnend
- **#3524**: XOR-Tiling, Flight-Texbacks dedupliziert.
- **#3561**: edge2labs, Allokations-Latenz.
- **#3476**: Textur-Queue mit 95 % weniger Lock-Waits.
- **#3531**: Last-Use-Stempel beim Streamen.
- **#2587**: Submit ohne Allokation.
- **#1556**.
- **#3502**: Rest 6ec7160e und 92a46db2.
- **#3503**: 62636b8d, Leaks.

## Forks (fork-prs-neu.md)
- **Ahmedx360 #1** fe992a48b: Reserve für Render-Targets 40 → 35 %, View-Heap nicht halbiert (8-GB-Karte).
- **iclytiktok #8** 4e6d4bf0e: Worker-Limits nach CPU, frühes Aussortieren unveränderter Spans, Bitmap-Allocator für Slots.
- **HQasper #8** 945ff6e9c: Große Upload-Buffer werden auf 64 KiB gerundet statt auf eine Zweierpotenz.
- **rubenalkapov**:
  - #5 b0387a6fa: Slot-Eviction über dem Budget.
  - #8 8af618372: Wait vor dem Haut-Bake (schwarze Arme; kostet eventuell Framezeit).
  - #10 64fcffa6a: Textur-Queue, XOR-Tiles, Stutter-Fixes.
- **seninhas**:
  - #27 a968a7b2e: Warm-up.
  - #28 d347e39e6: CPU-Paket.
  - #29: BACK_WATCH, opt-in und riskant.
- Nicht nehmen: die CI-PRs von iclytiktok, Proton (MCraftetHD, oreo1298), breathnature (Disassembly) und die Diagnose von icher06.

## Messen
- Vorher und nachher je ein Autotest mit `moritz-autotest.cmd`.
- Die Aufnahme kommt aus `inputs`; das Ergebnis steht in `inputs\results.txt`.

## Stand 2026-11-30 03:00 (Limit erreicht)
- Runde 5 ist auf dem Fork (7341b85d). Die Vergleichslaeufe Runde 5 gegen 4.1 liefen um 02:51 noch (Log: E:\gta6\moritz-local\autotest-vergleich.log, Ergebnisse in inputs\results.txt).
- Runde 6 im Worktree try-wt: 10 Upstream-PRs und 4 Fork-Commits gemergt, noch nicht kompiliert.
- Screenshots: Defender blockiert moritz-shots.ps1 (Bildschirm-Abgriff). Das wird nicht umgangen. Stattdessen: Diagnose-Build (victory-diag.exe) mit VICTORY_CAPTURE + VICTORY_CAPTURE_ON_REQUEST=1, Anfrage-Datei next-frame.request alle 5 s. Der Modus -Bilder in moritz-autotest.ps1 ist noch einzubauen; den Aufruf von moritz-shots darin entfernen.
- Kein Fehler, nicht noetig: View-Heap-Kappung (kein Slot ueber 606.783 genutzt) und die Render-Target-Reserve (schon 0).

## Stand 2026-11-30 04:20: Runde 6 fertig, Rest = Runde 7
- Runde 6 auf dem Fork (4411a279): alle 10 sauberen Upstream-PRs, HQasper, rubenalkapov #5/#8, seninhas #27, zwei eigene Fixes. Tests alle gruen. Autotest: 10,3 FPS Median bei 21 % mehr Draws, Tiefs besser als Runde 5.
- Runde 7 (offen): iclytiktok CPU-Paket (66fd67c5, 263141f4, 98c9f7dc), #3524, #3561, #3476, #2587, #3531, #3503 62636b8d (Leaks), rubenalkapov #10 64fcffa6a, seninhas #28 d347e39e6; #3072 #2689 #3086 #1674 noch pruefen.
- Eigene Arbeit: Submit-Thread (preparing ~45 ms, Refreshes/Copies), Bilder aus dem -Bilder-Lauf auf Fehler ansehen.

## Stand 2026-11-30 05:40
- Runde 7 auf dem Fork (52c083a4). Runde 8 im Worktree: #3695 #3694 #3681 #2102 #3675 #3690 #3689 #3673 #3670 #3671 #3668 (Tests laufen).
- A/B CPU-Worker 6/4/4 (iclytiktok): Paar 1 10,9 gegen 10,7, Paar 2 10,8 gegen 11,3 FPS Median. Kein Gewinn, nicht uebernommen. Rauschen zwischen Laeufen etwa +-0,5 FPS.
- Befund: im spielbaren Teil ist die Karte 90-100 % beschaeftigt (Log "the card's clock per frame"). Engpass jetzt die GPU, nicht mehr der Submit-Thread. Naechster Schritt: Diagnose-Lauf mit VICTORY_GPU_TIMES=1 (GPU-Zeit pro Pipeline), dann gezielt die teuersten Passes angehen.

## Stand 2026-11-30 07:15
- Runde 9 + eigener Fix Kartenpuffer frueh auf dem Fork (878b2e22). Laengster Frame 4,4 -> 3,2 s.
- Rest im ersten Szenen-Frame (Log 060048, 06:02:22-25): 3.682 Kartenkopien 1,3 s (~0,35 ms je, jetzt aus dem Vorrat: CPU-Seite fuellen, erste Uebertragung), 0,5 s beim ersten Binden einer neuen Pixel-Pipeline (70f21bca), Rest unklar. Ideen: CPU-Seite der Kopien ebenfalls vorab (CardCpu::allocate), Pipelines des ersten Szenen-Frames vorab (warm/preload deckt sie offenbar nicht).
- Offen aus dem Scan: #3699 (Submit-Waits begrenzt, Konflikt), #3474, #3631 (8-GB-Streaming, gross), #3524, #3476.
- #3700 nicht noetig: unser make.rs wartet schon begrenzt (hurry + wait_loop, compile_grace 50 ms).
