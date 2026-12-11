# VI-M 39 (11.12.2026 frueh, Nachtschleife)

Basis VI-M 38. Gesichtet: larp main ed8d2d657..fd255240d (11 Commits), neuer larp-PR #5811.
vodka: main unveraendert (901ec6c), neuer PR #262.

## Genommen (cherry-pick -x, sauber)

- **#4359**: der Loader nimmt die DLL-Importnamen des Spiels nur innerhalb des Spielordners
  (ein Name mit `..` oder absolutem Pfad kann keine DLL von woanders laden).
- **#2265**: der Crash-Handler kuerzt den Modulpfad sicher (vorher konnte ein langer Pfad im
  Crash-Handler selbst eine Panik ausloesen, der eigentliche Absturzbericht ging verloren).
- **#3303**: eine Warnung, wenn `LARP_LOG`/`RUST_LOG` nicht lesbar ist (vorher still ignoriert).

## Nicht genommen

- Doku **#4152**, **#5727**, **#4673**, **#5025**: Konflikte mit VI-Ms eigener README und Doku.
- **#1852** (Agenten-Doku, CLAUDE.md importiert AGENTS.md): nicht fuer VI-M.
- **#5806** (Linux-Skripte, Nix): er spielt unter Windows.
- Werkzeuge **#5290**, **#5307** (measure, queue-report): VI-Ms Fassungen weichen ab.
- larp-PR **#5811** (CI fuer Linux), vodka-PR **#262** (Launcher-Uebersetzungen): nicht fuer ihn.

## Tests

larp-loader 66, larp-core 45, larp-gpu 708, larp-hle 400 gruen. Clippy beide Wege
(larp-loader, larp-core): keine Funde.

## Testlaeufe

VI-M 39 (exe 389A0F79..., LARP_QE_STICKS=1): 16,9 / 16,8 fps (p99 66,7 / 65,8, schlechtestes
Fenster 13,0 / 13,2), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v39-1, v39-2);
wie VI-M 38 (16,9 / 16,9). Das Spiel laedt seine DLLs mit #4359 wie vorher.
