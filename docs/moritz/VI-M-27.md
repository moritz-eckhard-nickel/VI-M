# VI-M 27 (10.12.2026 mittags)

Basis VI-M 26. Moritz zu VI-M 25exp1 und 25exp2: "Beide gut, einbauen". Per cherry-pick -x:

- Exp1 (Zweig exp25): `LARP_QE_STICKS` (be33bf4ae, eigener Code: Q/E halten + Maus = linker/rechter
  Stick, Ein-Stick-Symbole zeigen Q/E) und larp #5382 (c8e9cc1ab, Tastaturzustand aus
  Fensternachrichten). `launch.ps1` setzt jetzt `LARP_QE_STICKS=1` als Standard; aus mit
  `VIM_LARP_QE_STICKS=0` im Starter.
- Exp2 (Zweig exp25b): larp #5405 (d4bbe74f9, `LARP_FILLED_LEVELS`, Standard an) und die VI-M-Anpassung
  (ac0ee0d68). Aus mit `VIM_LARP_FILLED_LEVELS=0`.

Alle vier Commits ohne Konflikt auf VI-M 26 (die #5409-Dateien fillclose/hudless beruehren sie nicht).

Tests: larp-gpu 636, larp-hle 354, larp-game 72 gruen. Clippy beide Wege: kein Fund auf neuen Zeilen
(git blame).

Testlaeufe (Strasse mit dichtem Gruen, exe A36DC31F..., LARP_QE_STICKS=1): 16,9 / 16,8 fps (Median
59,1 / 59,5, p99 64,8 / 63,8), kein Absturz, keine Hitches; VI-M 26 16,4 / 16,5. Screenshots sauber.
Echter Start aus VI-M-spiel: Titel "VI-M 27", Trainer geladen, Log zeigt LARP_QE_STICKS,
LARP_FILLED_LEVELS on=true und 6 Worker.
