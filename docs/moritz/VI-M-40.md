# VI-M 40 (11.12.2026 morgens, Nachtschleife)

Basis VI-M 39. Gesichtet: larp main fd255240d..e04f8f0a1 (2 Commits), neuer larp-PR #5821.
vodka: main 901ec6c..8c65543 (v0.5.5), neue PRs #272, #274, #276.

## Genommen

- **larp Release v1.3.1** (e04f8f0a1, "Merge release/v1.3.1 into main (#5804)"), als ein
  Cherry-pick mit 17 von Hand geloesten Code-Konflikten. Darin:
  - F10/settings.ini: **Sichtfeld (FOV)** fuer dritte/erste Person, zu Fuss und im Fahrzeug;
    Schalter fuer **Vignette, Filmkorn, Linsenreflexe**, HDR-Zeilen. Standard ueberall: wie das
    Spiel es zeichnet (nichts aendert sich, solange er nichts umstellt).
  - **Wetter-Fix** (haengendes Wetter), nur auf Wunsch (`weather_fix`, `LARP_WEATHER_FIX=1`), Standard aus.
  - Maus/Tastatur: **Tab + Q** wechselt das Waffen-/Item-Rad auch im Auto und auf dem Motorrad;
    Classic-PC-**Strg ist B** (zurueck) in Kino-Kamera und Werkstatt-Menues; Maustasten auf
    Bewegungstasten loesen nicht mehr zusaetzlich ihre Pad-Taste aus.
  - Speicher: der gemeinsame Alias-Pool bekommt die Prioritaet der Render-Targets (#4650) und so
    viele Seiten, wie seine Zahl fasst (#4585); Pipeline-Worker uebersetzen einen neuen Shader
    nicht mehr doppelt (#4434); eine Zeile pro Minute zur Sitzung im Log.
  - `larp recommend` (Empfehlungen fuer diesen PC, nur auf Befehl), OptiScaler/MFG-Unlocker-Erkennung
    (bei ihm nicht installiert, also ohne Wirkung).
- VI-M-Anpassungen: VI-Ms Draw-Scale-, Leute- und Verkehrsregler bleiben neben den neuen Zeilen;
  Boote behalten ihre Leertaste (VI-M-Regel); VI-Ms `frame_rate` (0 = eigener Wert) und sofort
  wirkende RT-Schatten bleiben, die zwei larp-Tests dazu wurden angepasst; larps play.log-Kopf
  (header.rs) fehlt in VI-M, `recommend` hat seinen eigenen CPU-Namen.

## Nicht genommen

- larp **#5811** (CI) und PR **#5821** (GPU-Tests auf nicht unterstuetzten Karten ueberspringen).
- vodka v0.5.5: der Rot-Rauch-Fix betrifft `narrow_guarded_selects`, das es in VI-M nicht gibt
  (der Fehler existiert hier nicht). Warm-Pipeline-Manifest (nur Startzeit, 760 Zeilen) spaeter
  pruefen. RR-Moire (DLSS RR), XeSS-ini, 16:10, Sprachen, Launcher: nicht fuer ihn.
- vodka-PRs **#272** (DLSS 5 Neural Rendering, nur DLSS), **#274**/**#276** (Uebersetzungen).

## Tests

larp-game 89, larp-hle 452, larp-gpu 732, larp-core 47, larp 125 gruen. Clippy beide Wege
(larp, larp-game, larp-hle, larp-gpu, larp-core): keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 40 (exe 815682F1..., LARP_QE_STICKS=1): 16,9 / 16,7 fps (p99 64,8 / 65,0, schlechtestes
Fenster 13,5 / 13,6), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v40-1, v40-2);
wie VI-M 39 (16,9 / 16,8). Im Log: Hooks fuer Bildeffekte und FOV installiert (ohne Einstellung
wirkungslos), jede Minute eine Sitzungszeile.
