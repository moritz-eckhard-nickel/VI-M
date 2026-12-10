# VI-M 21 (10.12.2026 nachts)

Basis VI-M 20exp1 (6 Record-Worker Standard). Neu aus larp:

- larp main 25234f619 (#4477) `perf(hooks)`: der Busy-Wait des Titels auf einen Zaun (+0x4FB0AD0)
  wird per Detour zu kurzem Spin + WaitOnAddress; Wecken, wenn der Zaun weiterzaehlt. Aus:
  `LARP_OPT_FENCE_WAIT=0`. Konflikte: run.rs (beide Hooks behalten), environment-variables.md.
  Die Funktions-Signatur (16 Bytes Prolog) kommt aus larp selbst wie die 96 anderen in hooks.rs.
- #5119 `perf(gpu/shadow)`: uploaded copies der Buffer-Objekte als Stuecke der Card-Heaps statt
  committed (larp: 5.900 Kopien, 1,1 s Recording-Thread-Zeit beim ersten Weltbild). Konflikt nur
  im Import; der Test landete im VI-M-Modul `trim_tests` und bekam eigene Imports.
- #5122 `fix(gpu/shadow)`: Relay-Referenz nimmt nur, was im Titelspeicher ankam.

Nicht genommen: larp main komplett (31 Konflikte, Shader-Key-Aenderungen = Shader-Neubau),
#4911 (heaps.rs-Konflikt), #5103 (Root-Signatur-Cache, nur Pipeline-Bau), #5136 (opt-in Shader).

Tests: larp-gpu 630, larp-hle 332, larp-game 72 gruen. Clippy: keine neuen Funde.

Testlaeufe (neuer Startort: Strasse mit dichtem Gruen, sein Spielstand ist weiter; nicht mit den
Bar-Laeufen vergleichbar): VI-M 21 16,7 / 16,9 fps (Median 59,8 / 59,0, p99 65,7 / 63,9); VI-M 20exp1
am selben Ort 16,9 (59,1 / 64,3); VI-M 21 mit LARP_OPT_FENCE_WAIT=0 16,7 (59,8 / 64,8). Kein Einbruch,
kein messbarer Gewinn; Screenshots ohne Bildfehler.
