# VI-M 29exp2.1 (10.12.2026 nachmittags)

Auf Moritz' Wunsch ("nur 5498 als exp2.1"): VI-M 29 + larp PR #5498, von Hand portiert (618e99d62).

Was es tut: Raytracing-Strukturen von Dingen, die sich nie bewegen (Haeuser, Felsen, die beim
Laden "rehydrierte" Welt), werden mit PREFER_FAST_TRACE gebaut statt wie vom Spiel angegeben:
einmal etwas langsamer gebaut, in jedem Bild schneller durchsucht (GPU). Bewegliche
(ALLOW_UPDATE/PERFORM_UPDATE) und die Top-Level-Strukturen bleiben wie sie sind.

Bei VI-M: VI-M hat schon `effective_flags` (opt-in Fast-Build fuer TLAS und bewegliche BLAS); die
Regel von #5498 ist ein Schritt danach (`static_blas_flags`), in `header()` und bei rehydrierten
Jobs nach dem Entfernen von PERFORM_UPDATE (die Groessen folgen den Flags).
Schalter: `LARP_RT_FAST_TRACE_STATIC` (Standard an; im Starter `set VIM_LARP_RT_FAST_TRACE_STATIC=0`
schaltet aus).

Tests: eigener Test `static_blases_prefer_fast_trace_and_never_combine_fast_build`; mit exp2
zusammen larp-gpu 645, larp-hle 358, larp-game 72 gruen. Clippy: kein Fund auf neuen Zeilen.
Starter: VI-M-29exp2.1-starten.cmd.

Testlaeufe (exe 004660F4..., LARP_QE_STICKS=1): 16,8 / 16,9 fps (p99 64,2 / 63,9, schlechtestes
Fenster 13,0 / 13,9), kein Absturz; Log: LARP_RT_FAST_TRACE_STATIC on=true. Wie VI-M 29.
Screenshots: alle angesehen, keine Bildfehler.
