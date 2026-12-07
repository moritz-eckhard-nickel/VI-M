# larp-PR-Sichtung nach VI-M 11 (2026-12-07, Nachmittag)

Nur gelesen. Stand: larp main `ecbd66eb0`, 8 Commits nach VI-M 11 (`76b227c38`); PRs bis #2569 in
`E:\gta6\larp-git` als `refs/pr/N`. 48 PRs sind offen und neu (Liste: Scratchpad `prs-neu.txt`).

## larp main (8 Commits, kein Shader-Neubau)

- #2100 **mimalloc** als Speicher-Verteiler: eigene Haufen pro Thread, die Übersetzer- und
  Aufnahme-Threads stehen nicht mehr an der Sperre des System-Heaps an. CPU.
- #2007 Pipeline-Start: vorgewärmtes Verzeichnis, gespeicherte Root-Signaturen, schnellere Arbeiter.
- #2490, #2485 DualSense-Touchpad (Controller, für Moritz gerade egal), #1801 Test, Rest CI/Doku.

## Offene PRs, die sich lohnen

| PR | Was | Für Moritz |
|---|---|---|
| #2546 | DLSS auf Turing/Ampere: Preset E (CNN) statt M (Transformer) | RTX 2080 = Turing. M ist auf Turing teuer, E deutlich billiger. Vermutlich der größte fps-Hebel hier. Bild etwas weicher. Geht auch ohne Bau: `LARP_DLSS_PRESET=E` |
| #2563 | Live-Regler für Passanten, Verkehr, Sichtweite (F10) | CPU: weniger Leute und Autos = weniger Arbeit. Hakt Funktionen des Spiels ein (Adressen nur lokal) |
| #2469 | Auslagerungsdatei-Abfrage nur alle 30 s | CPU, klein |
| #2478, #2479 | Puffer wiederverwenden statt neu anlegen | CPU, klein |
| #2505 | Leistungsanzeige nicht mehr im Present-Thread | CPU, klein |
| #2514 | Gebaute Pipelines bleiben bei F10-Neustart und Spielende | weniger Neubau |
| #2544 | `LARP_KEPT_MIPS_MB` greift auch ohne Kartenbudget | Schärfe |
| #2530, #2539 | larp-Einstellungen im Pausenmenü, F10 in Spielsprache | Komfort |
| #2566, #2565 | Opt-in: Vorarbeits-Thread, doppelte Kopien weglassen | erst messen |

## Wasser-Farbblöcke (larp #577, keine fehlenden Dateien)

Alle drei ändern Shader, also Neubau (bei VI-M 11 nur ~15 min):
#1418 neuester Stand `23235ae5` (0 Konflikte), #2410 mit #2404 (1 Konflikt), #637 schwarze Wasser-
Quadrate (3 Konflikte).

## Nicht nehmen

#2522/#2557 (NVIDIA-Shader-Heap-Helfer: ändert Systemeinstellungen), #2564 und #2549 (Shader-
Übersetzer: Neubau ohne Bildgewinn), Sicherheits-/CI-PRs (#2495, #2502, #2503, #2521, #2524, #2527,
#2534), #2507 (Werkzeug), #2489/#2491 (Overlay/Mauszeiger, nicht nötig).
