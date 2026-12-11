# VI-M 46 (11.12.2026): larp main per Merge statt Cherry-Picks

Basis VI-M 45. Moritz' Wunsch: so nah an larp wie moeglich. VI-M war seit 4cca83756
(08.12.) nur per Cherry-Pick nachgezogen; GitHub zeigte 660 Commits "behind", davon fehlten
414 von 514 wirklich. VI-M 46 ist ein echter `git merge` von larp main (de4ae5b48). Danach
ist VI-M 0 Commits hinter larp; kuenftige Runden sind ein normaler Merge.

## Was der Merge bringt

Alles aus larp main bis de4ae5b48, unter anderem: larps Warm-Manifest fuer Pipelines,
`preload_threads`, die F10-Steuerung ohne Zuruecksetzen nach Neubelegung (#2626), larps
Mip-Sperre vor dem Lesen des Upload-Speichers (#4448, in VI-Ms Platzier-Jobs eingebaut),
Heap-Wachstum nach kurzem Speichermangel (#4620), larps neue Raytracing-Ersatzshader
(SKIP_PROCEDURAL_PRIMITIVES, fp16, Load4), `LARP_HOST_FLOAT` wieder als larp-Standard,
Frame-Cap-Pacing, Presenter-Fenster mit Graphics-Queue-Sperre beim Present, und viele
Absicherungen.

**Shader-Cache:** larp hat am Shader-Uebersetzer gearbeitet, der erste Start baut die Shader
neu (etwa eine Stunde).

## Was von VI-M bleibt

Q/E fuer Stick-Raetsel, Esc-Pause, F6, 6 Record-Worker (launch.ps1), eigener Maus-Thread,
hitchcpu, VI-M-Titel, Mods/Trainer, Spielzeit in F10, Pipeline-Cache beim Beenden speichern,
VI-Ms Platzier-Jobs fuer Texturen, Slot-Bloecke, Heap-Splitter, DirectStorage-Planer,
Tastenkappen-Bilder und die Leertaste als Zeichen.

## Wie

149 Dateien mit 594 Konfliktstellen. Doku als Zeilen-Vereinigung (VI-M-Zeilen bleiben),
Uebersetzungen als Schluessel-Vereinigung, 47 RT-Shader von larp. Die 83 Code-Dateien in vier
Gruppen: larps Struktur, VI-Ms eigene Teile hineingetragen. Danach doppelt eingefuegte
Funktionen und Tests entfernt, das Warm-Manifest in `blobs.rs` angeschlossen,
VI-Ms `asked_workers` heisst jetzt `asked_only_workers`. Zwei larp-Tests fuer larps
DirectStorage-Planer passen nicht zu VI-Ms Planer und sind entfernt.

## Tests

larp-core 61, larp-formats 93, larp-game 110, larp-shader 183, larp-loader 99, larp-gpu 915,
larp-hle 550, larp-pe 24, larp 185 gruen. Clippy beide Wege: 23 Funde, alle schon in larp
(21) oder VI-M (2), keiner neu.

## Testlaeufe

Keine Autotest-Laeufe: Moritz testet VI-M 46 per Hand (Shader-Aufwaermen und Spielen).

## VI-M 46.1

Moritz (VI-M 45, Kofferraum knacken): der rechte Stick zeigte J. Seit larp der Tastatur
Standard-Tasten fuer den rechten Stick gibt (I, J, K, L), nahmen VI-Ms Tastenbilder diese
Taste statt des Maus-Bilds. Jetzt zeigt jedes Bild des rechten Sticks mit
`LARP_PROMPT_MOUSE_ICONS` die Maus; Q/E-Bilder (`LARP_QE_STICKS`) bleiben. Test in
`prompts.rs`, larp-game 110 gruen. Kein Shader-Neubau (Uebersetzer unveraendert).
Nur das Exe (DC66A0E3...) und der Starter `VI-M-46.1-starten.cmd`; Titel ueber
`VIM_LARP_WINDOW_NAME`.

## VI-M 46.2

Moritz (46.1, Getraenk in der Hand): Q druecken liess Jason nach links oder rechts laufen statt
zu trinken. Mit `LARP_QE_STICKS` begann das Ziehen des linken Sticks schon nach 2 Mauszaehlern
in einer Abfrage; die Hand bewegt die Maus beim Halten immer etwas. Jetzt startet das Ziehen
erst, wenn die Maus seit dem Druecken 200 Zaehler gewandert ist (halbe Ziehweite); darunter
bleibt Q seine eigene Aktion. Test in `mouse.rs` (82 Maus-Tests gruen). Kein Shader-Neubau.
Exe 79C45A64..., Starter `VI-M-46.2-starten.cmd`.

Absturz 11.12. 20:29 (46.1, nach 33 min): Zugriffsfehler im NVIDIA-Treiber (nvwgf2umx.dll)
beim Present; kein larp-Fehler davor, Karte 7,8/11,3 GB. Einzelfall, beobachten.
