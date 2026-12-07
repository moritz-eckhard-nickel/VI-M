# larp-PR-Sichtung nach VI-M 10.1 (2026-12-07, 13 Uhr)

Nur gelesen, nichts gebaut (Moritz spielte). Stand: larp main `bcbd0f14` (#2339), 34 Commits nach
VI-M 10 (`018661f5`); PRs bis #2458 in `E:\gta6\larp-git` als `refs/pr/N`.

## Shader-Vorrat

larp main enthält #2233 (`dc8fb7bd`, Übersetzer 27 % weniger Rechenzeit, „bit-exakt“). Es ändert
`crates/larp-shader/src` und damit den Cache-Schlüssel: **Neubau am Menü**. Es beschleunigt nur den
Neubau selbst. Vorschlag: larp main ohne #2233 nehmen (revert im Merge) und #2233 erst mitnehmen,
wenn ohnehin ein Neubau ansteht. Ebenso #2191 (Schleifen-Hoisting im Übersetzer), #2404, #2410,
#2431 (Shader-Korrekturen).

## CPU (Moritz: „mehr davon“), alle ohne Shader-Änderung, also ohne Neubau

| PR | Größe | Was |
|---|---|---|
| #2416 | 3 Dateien, +104/-75 | keine COM-Casts und doppelten Sperren pro Draw |
| #2458 | 1, +55/-35 | XMA-Ton auf 2 Arbeiter verteilt (Ton war bei vollem CPU das Knistern) |
| #2263 | 1, +359/-15 | sperrfreier RangeFilter pro FrameSet |
| #2266 | 2, +403/-182 | OnceLock/RwLock in resource |
| #2267 | 1, +188/-24 | RwLock VIEWS (descriptor) |
| #2269 | 1, +177/-41 | weniger SeqCst-Zäune in memory |
| #2252 | 1, +243/-7 | Picks::by_watch nach 1-MiB-Eimern |
| #2253 | 1, +70/-92 | Kopier-Uploads früher starten |
| #2165 | 3, +126/-15 | keine Allokation pro Draw (Rechtecke) |
| #2214, #2337, #2338, #2402 | klein | Kopierplanung, Bereiche, eine Uhr-Sperre weniger pro Warten |
| #2456 | 1, +326/-2 | Heap-Scatter per Compute-Shader auf der Karte |
| #2256 | 3, +93/-11 | Dekoder auf Nicht-Bild-Kerne: nur Hybrid/Dual-CCD, i5 mit 6 Kernen wohl nicht |

Vorsicht (Bild/Speicher, erst messen): #2457 (Fahr-Hänger: Pipelines nach dem Laden, Textur-
Streaming getaktet), #2455 (8-GB-Karten: kleinere Heaps; RTX 2080 hat 8 GB), #2346 (Low-VRAM-
Streaming), #2411 (Karte/Handy-Ladehänger).

## Steuerung und Symbole (Moritz' Wünsche)

- Eigene Tasten-/Maus-Symbole in den Hinweisen: #2172, #2365, #2366, #2367, #2368, #2369 (Tastatur-
  bild im Steuerungsmenü). Passt zum Wunsch „neue Symbole per SVG“. Gestapelte Reihe, sehr groß
  (bis 20 000 Zeilen, opt-in `LARP_PROMPT_ICONS`).
- Echte Maus-und-Tastatur-Eingabe im Spiel selbst: #2349 bis #2357 (`LARP_NATIVE_KBM`,
  `LARP_NATIVE_KEYMAP`; Esc geht in Menüs zurück), Tastenbelegungs-Seite #2370, Mauszeiger in den
  Menüs #2372 bis #2377, Karte mit Maus #2353/#2379. Könnte den Waffenrad-Wunsch (E schaltet Reiter)
  sauber lösen. Ebenfalls gestapelt und groß, alles opt-in.
- Klein: #2258 (Tastatur-Karten-Routing und Strg-Alias), #2284 (F10-Hinweis zu W/S).
- Controller über Moonlight: Moritz lässt das, bis er es sagt. #2421 (Impulse Trigger über SDL3)
  und #2228 nur nebenbei.
