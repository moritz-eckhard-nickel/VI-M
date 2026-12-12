# VI-M 48 (11.12.2026 spaet nachts)

Basis: VI-M 47 (main dafc95b85). Zweig `up48` im Worktree VI-M-18.

## Was drin ist

- **larp main bis 6827bce9a** (19 Commits, Merge a211cf8a5), darunter Shader-Fixes:
  **Cache PARTIAL, ~1 h Shader-Neubau beim ersten Start.** VI-M bleibt 0 hinter larp main.
- **larp PR #6026** (bringt #4307 zero_textures: verworfene Render-Targets aus dem Pool werden
  geleert, einmal, und im Endzustand zurueckgegeben). Merge d9187e212.
- **Wasser-Halo-Fix** (bunte Raender am Wasser): Pool-Heap-Ueberlappung begrenzt
  (`LARP_ALIAS_OVERLAP_LIMIT`, an). Portiert aus skuza-oss/vodka 79a6612 (larp #1816). 5bbe420c0.
- **RT-Groessen-Cache**: TLAS/BLAS-Prebuild-Groessen werden gemerkt statt jedes Mal den Treiber
  zu fragen. Portiert aus Praisser/DarlingLucia v2.4.0 (krighz). 0f7cc906b.
- **Schnelle Mausschwenks**: `BLEND_US` 1,5 -> 2,5 ms, Bewegung bis 350 ms alt wird noch genommen
  (`STALE_US`), so geht ein Schwenk bei einem Ruckler nicht verloren. LarpCeption d2f1ae8 ueber
  DelusionalWizard/Delusion. b7853f234.
- **Kein Windows-Drosseln**: EcoQoS/Power-Throttling fuer Ausfuehrung und Timer aus
  (Delusion `LARP_QOS`). 2fc246b2f.
- **Deutsch**: neues HLE-Modul `locale`, `LARP_GAME_LANGUAGE` beantwortet das
  `GetUserDefaultLocaleName` des Spiels (Menues, Untertitel). launch.ps1 setzt `de-DE`.
  Zurueck: `set VIM_LARP_GAME_LANGUAGE=system` im Starter. Windows selbst bleibt unveraendert. 2a559c8fa.
- **Scope-Zoom per Mausrad**: mit Scharfschuetzen-/Marksman-Gewehr und gehaltenem Zielen zoomt das
  Rad (D-Pad hoch/runter). Aus: `LARP_SCOPE_ZOOM=0`. Portiert aus Praisser/DarlingLucia v2.3.0
  (2375e9c, scopezoom.rs). 0ad1aa91c.

## Exp-Versionen

- **48exp1** (Zweig `exp48`, Tag `vim-48exp1`): 48 +
  - Prioritaets-Deckel fuer die Spiel-Threads auf CPUs mit <= 12 Threads (`LARP_TITLE_PRIORITY_MAX`,
    `off` = aus). Aus skuza-oss/vodka a89d025 (MiniXS #501).
  - Lock-freies Lesen von Spielspeicher ueber Slots je Thread (`LARP_FAST_READS=0` = alt).
    Aus VictoryX-dev/Revive 26093dd (#58, Szabolcs05).
- **48exp2** (Zweig `exp48b`, Tag `vim-48exp2`): 48 +
  - Ausgabe 1680x1050 und 1920x1200 nativ ueber VI-Ms Ultrawide-Weg (16:10, das 16:9-Interface wird
    seitlich beschnitten). Starter setzt `VIM_LARP_RESOLUTION=1680x1050`.
  - **Nur lokal gebaut, nicht im Git**: larp PR #4616 (Drehgrenze der Kamera raus, Bewegungsvektoren
    bei schnellen Drehungen stimmen; aus SAS CNF LARP LAUNCHER 1.4.2, SASKOMANDO). Enthaelt
    Spielbytes. Patch: `E:\gta6\moritz-local\vim48exp2-turnlimit-local.patch`.

## Gesichtet, nicht drin

- **kestrel-next** (niansi12580): Basis larp ~06.12., fps-Zahlen von Ryzen 9 + 7900 XTX, keine
  Messung gegen larp. Moeglich spaeter: Prioritaet der Aufnahme-Threads (larp #3751/#6004), Tabellen-
  Cache (larp #4836), Fast-List-Cache, `target-cpu=x86-64-v3`. `kn-recomp` (Spielfunktionen ersetzt,
  KI-geschrieben, Spielbytes) nein.
- **DarlingLucia**: RT-aus-Licht (ambient.rs) -> Hauptaufgabe VI-M 49. FOLD_SENDS (mittel, ungemessen),
  Crash-Guard und Wetter (Spielbytes, nur lokal), Mod-Menue, XeSS-FG, Cache-Pruning, DXCache-Trim.
  **Nie dessen nv-profile ausfuehren** (gleicher Profilname "Larp (shader heap)").
- **Revive**: #89 Queue-Coalescing, #92 (Spielbytes), Streaming-Teile, #77 (Shader), #75 (evtl. Flackern).
- **Delusion**: Pipeline-Skip-Filter in make.rs, Wasser-Schaum-Ring, Schatten-Blockregeln (Shader).
- **victory-rx580**: fuer NVIDIA nichts.
- **vodka**: echte Async-Compute-Queue, sendprep (larp #3326), Write-Watch-Striping: gross/riskant.
- **larpneo**: nichts Neues seit 10.12.
- larp-PRs #6011-#6044: nur #6026 genommen.

## RT aus

`LARP_RT=off` gibt es seit VI-M 14 (larp #676). Starter `VI-M-48-RT-aus-starten.cmd`.
Ob es so bleibt, entscheidet das Bild im Haus (VI-M 49).

## Pruefung

- Tests (`--test-threads=1`): larp-loader 105, larp-gpu 973 (+1 rot unter Last:
  `heaps::trim_tests::trim_empty_is_safe_on_empty_pools`, prozessweiter Pool-Zustand aus dem Test davor;
  einzeln gruen), larp-hle 584 (+1 rot unter Last: `haptics::wake_player_interrupts_reconnect_wait_promptly`,
  zeitabhaengig, lief bei Vollast 359 s; einzeln gruen), larp 201+8+4, core/formats/game/shader gruen.
- Clippy beide Wege (`--keep-going`): 27 Funde, 2 auf neuen Zeilen, beide aus larp main
  (5abd782af, #5980, `emit/mod.rs:2072/2078`), keiner aus VI-M-Code.
- Exe `target\vim48a\larp.exe` SHA-256 f45bdc1c66ccf2c8...
- Echter Start (22:36): Shader/Pipelines nach 6 min fertig ("every queued one is made", 89678).

## Testlaeufe (11./12.12. nachts, je ~10 min, Autotest mit Bildern)

| Lauf | fps (Welt, Minuten 2-9) | Absturz |
|---|---|---|
| 48 (v48-1/2) | ~24,6 | 1 von 2 (waehrend eines release-fat-Links nebenbei) |
| 48exp1 (x48-1/2) | ~25 | 0 von 2 |
| 48 RT aus (r48-1..4) | ~25,7 | 2 von 4 (einer waehrend eines Links) |
| 48exp2 1680x1050 (y48-1/2) | ~26,4 (+7 %) | 0 von 2 |
| 47 RT aus (r47-1/2) | ~25 | 0 von 2 |
| 48 ohne RT-Cache / ohne #6026, RT aus (bis48A/B) | ~26 | 0 von 4 |

- Abstuerze immer im NVIDIA-Treiber (`nvwgf2umx.dll+0xb1722c` beim Present wie 46.1, oder `+0x460b97`).
  Kein einzelner Commit schuld (Bisect ohne Befund); haeufiger unter Speicherdruck durch Bauen nebenbei.
  Regel: nie bauen, waehrend er spielt oder ein Testlauf laeuft.
- Bilder: keine Bildfehler. 48exp2 fuellt 16:10 ganz aus, ohne Balken.
- Deutsch: das Spiel fragt `GetUserDefaultLocaleName` ab und bekommt `de-DE`, die Ladetipps bleiben
  trotzdem Englisch. Offen fuer VI-M 49 (Sprache kommt wohl aus dem Spielprofil).
