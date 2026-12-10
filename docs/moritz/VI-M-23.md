# VI-M 23 (10.12.2026 frueh)

Basis VI-M 22 (6 Record-Worker Standard). Neu, per cherry-pick -x:

- #5349 `perf(input)`: der SDL-Thread (Takt 1 ms) listet Geraete nur alle 8 ms statt jeden Takt;
  ein getrennter offener Pad erzwingt sofort einen Scan.
- #5329 `fix(shader)`: LDS-Guard fuer den Sphere-Emitter-Shader 06cf47dbd76827cd (wave32 waechst um
  24 Bytes, ein Shader neu).
- #5305 `fix(formats/texture)`: dicke 3D-Mips nach Tiefen-Slabs adressiert wie addrlib.
- #5323 `fix(gpu)`: vierte Rechteck-Ecke f16 ties-to-even, NaN bleibt. Testmodul-Namenskonflikt mit
  dem VI-M-Test in primitive.rs behoben (eigener Commit: `half_tests`).
- larp main 35b8afa53 (#5283): LARP_CARD_TIMES ueber larp_core::switch.

Nicht genommen: #5350 (nur Warnung, 341 Zeilen in pipeline/make.rs), #5346 (loescht Pipeline-Blob-
Ordner im Cache), #5343 (opt-in Shader), #5336/#5331/#5333 (Steuerung), AMD/Linux, Doku, Mess-Tools.

Tests: larp-gpu 632, larp-hle, larp-formats, sphere_idle_lds gruen; queue::held_pix_drains... wackelt
einmal unter Last, einzeln 5x gruen. Clippy: nur vorbestehende Funde.

Testlaeufe (Strasse mit dichtem Gruen): 16,6 / 16,8 fps (Median 60,4 / 59,6, p99 66,2 / 64,4; Lauf 1
mit 7.252 Draws statt ~6.500 und einem Hitch); VI-M 22 16,9 / 16,9, VI-M 21 16,7 / 16,9. Kein Einbruch,
Screenshots ohne Bildfehler.
