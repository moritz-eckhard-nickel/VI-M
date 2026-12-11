# VI-M 49: Sichtung "Bild mit RT aus" (11.12.2026)

Nur gelesen (git log/show/grep). Nichts gebaut, nichts gestartet, kein Repo geaendert.
Basis zum Vergleich: VI-M-18, Zweig `up48` (HEAD 0ad1aa91c, larp main bis 6827bce9a).

## 1. Ausgangslage in VI-M

- `LARP_RT=off` gibt es (larp PR #676, ajcorrea, 03fd7f74f/1895736d5). Abfrage: `crate::rt::off()`
  in `crates/larp-gpu/src/rt.rs:268`. Leerer TLAS, jeder Strahl verfehlt, nichts wird gebaut.
- VI-M hat **kein** `rt::active()`. Alle Fremd-Fixes fragen `!crate::rt::active()`. In VI-M wird
  das zu `crate::rt::off()`. Gleiche Wirkung: bei DarlingLucia (DL) heisst RT aus `LARP_HW_RT=0`,
  dort bindet der Titel ebenfalls einen leeren TLAS ("empty-TLAS fallback", DL `rt.rs:~355`).
- VI-M hat **keinen** Licht-Ersatz (`ambient.rs`). `grep ambient` in `crates/larp-gpu/src` und
  `crates/larp-shader/src`: nichts. Der alte VIctory-Ersatz (`crates/victory-gpu/src/ambient.rs`,
  2545 Zeilen, mit unserem `VICTORY_AMBIENT_SETTLE`) fiel beim Wechsel auf den larp-Baum weg
  (a44a85b3e, 06.12.).
- larp main hat bis heute **keinen** Licht-Ersatz. Er liegt nur in offenen PRs (#2913, #3083, #3084).
- Er spielt als **Series S** (`VI-M-spiel\version-starten.ps1:8` ruft `launch.ps1 -SeriesS`).
  Das ist wichtig fuer Punkt A0 unten.

Was ohne Ersatz passiert (aus den Quellen): Der Titel loest sein indirektes Licht ueber
Screen-Probes und Strahlen auf. Mit RT aus trifft kein Strahl. Ergebnis: draussen Himmelslicht,
drinnen nichts (Waende schwarz), Spiegelungen bekommen das Himmelslicht (Boeden/Augen/Glas
weiss-blau), Nebel und Luft in Raeumen blau/braun, Staub und Glas weisse Punkte.

## 2. Schon in VI-M (nicht noch einmal portieren)

| Was | Quelle | Nachweis in VI-M |
|---|---|---|
| RT aus | larp #676 | `rt.rs:268` |
| Schwarze Haut / dunkle Innenraeume durch fallen gelassene LUT-Shader | larp #347 (Efe Dogan, e4dc5fa7d) | `draw.rs:92` `BAKE_PIXEL_SHADERS` hat 12 Eintraege |
| Spiegel-Makeup macht Gesicht dunkel | larp #3260/#3261 | `by_hash/bounded_scalar_reads.rs:5-12` |
| Nebel-Kacheln am hellen Himmel | larp #2998 | `by_hash/fog_tile_bounds.rs` |
| SSR 4x4-Quadrate, Reziprok-Fix | larp #3251 (9b3d8db98) | Vorfahre von HEAD |
| Verworfene Render-Targets werden geleert | larp #4307 ueber #6026 | VI-M 48 |

## 3. Kandidaten

### A. DarlingLucia RT-aus-Licht (Hauptstueck)

Quelle: `E:\gta6\darlinglucia-git` (Praisser/DarlingLucia). Autor der RT-aus-Fixes: **Praisser**
(mit Claude Opus 5.5 als Co-Autor). Lizenz GPL-3.0-or-later.
Zeilen unten beziehen sich auf DL-Commit 86e4aa1 (v2.4.3).

Der Ersatz selbst (`crates/larp-gpu/src/ambient.rs`, 3798 Zeilen) kam mit DL v2 (26ff11e, 08.12.,
Praisser). Herkunft laut DL `NOTICE` Abschnitt 9: beloooo (VIctory-Belobug-AMD 06031237,
4f45ab88, cd9f78ce), lobomfz/VIctory-xmem PR #186 (Alpha-Volumen), ReTerryDavis/ReVIctory
40b5f9c und cac3d3c (Stencil "innen"), HUAXIANs/VIctory-RTX e49340b (Clean/Chroma-Scrub),
VIctory-7900XTX b4ba4bb/9576c45 (Settle). Dazu larp-PRs von Dan (#2913, #3083, #3084), siehe B.
Alle diese Namen gehoeren in die Credits.

Aufbau von DL `ambient.rs`:
- Zeilen 1-506 Rust (Rollen, Schalter), 508-1438 HLSL (eigene Compute-Passes), 1441-2272 Rust
  (Passes bauen, `after()`), 2273-3798 Tests (~1500 Zeilen).
- Die HLSL wird zur Laufzeit mit FXC kompiliert (`crate::host::compile(..., "cs_5_1")`,
  Zeile 1472). Sie geht **nicht** durch den Shader-Uebersetzer.
- Rollen (Zeile 68ff), erkannt am Namen im Shader-Container (`role()`, Zeile 91):
  `Resolve` = `CS_ScreenProbes_TemporalResolve*` (diffuses Licht, Waende),
  `Radiance` = `CS_CacheScreenSpaceRadiance` (Licht des Bildes als Quelle),
  `Air` = `CS_AccumulateLocalLightInscatteringVolume` (Luft/Nebel im Raum),
  `Alpha` = `CS_SpatialFilterAlpha` (Glas, Staub, Partikel),
  `Miss` = `CS_RayMiss_*` (Spiegelungen, die nichts treffen).
- Ein: `on()` Zeile 185, nur wenn RT nicht aktiv (`standin_enabled`, Zeile 180).
  `LARP_AMBIENT` Standard 0,8.

Die einzelnen Bild-Fixes darin:

| # | Bildproblem mit RT aus | Wo (DL 86e4aa1) | Version |
|---|---|---|---|
| A1 | Raeume dunkel/schwarz, Waende ohne Licht | `Role::Resolve`/`Radiance`, `after()` `ambient.rs:2089`; Stencil "innen" (ReVIctory) `ambient.rs:513`, `draw.rs:4808-4860` | v2 |
| A2 | Neue Flaechen kommen hell und setzen sich dann | `LARP_AMBIENT_CELL_RISE` (0,6 s) `ambient.rs:343-361`, HLSL in `keep` | v2.4.1 (44c39ae) |
| A3 | Schatten-Kopien der Figuren ziehen ueber Waende | `LARP_AMBIENT_MOST` 4 -> 1, `ambient.rs:325-341` | v2.4.1 |
| A4 | Boeden, Augen, Glas spiegeln weiss/blau den Himmel | `Role::Miss`, `LARP_AMBIENT_SPECULAR` 0,6/0,25; `LARP_RAYMISS_SKIP` `draw.rs:4492` (Aufruf 4365, 7531) | v2 |
| A5 | Boeden frosten weiss | Miss-Pass liest echte Szenentiefe aus der Tabelle statt eines leeren Bildes, `draw.rs:4687-4770` | v2.4.2 (5cb2eeb) |
| A6 | Blauer Dunst in Raeumen | Nebel-Composite `577248728544d74b` faellt weg, `pipeline.rs:908`, `skipped_shader` 999-1007; `LARP_RT_OFF_FOG=1` behaelt ihn | v2.4.2 |
| A7 | Tueren, Laken, Rahmen, Vorhaenge am Fenster weiss und koernig | Strahl-Distanzen der "sky gathers" `3592426e3e9142d8` (Primary_GatherVBuffer_WithFar) und `cfd83392ec9ae408` werden als "getroffen, unbeleuchtet" markiert; `pipeline.rs:917-985`, `draw.rs:4420-4469`, `ambient.rs:1700-1772` | v2.4.2 |
| A8 | Innen-Anteil des Bildes messen (fuer A7) | `Meter` (Readback 256 B) `ambient.rs:1588-1636`, `indoor_weight` 1644, Kopie nach `mean` 2170-2190, HLSL `OPEN_IDX` 543/767 | v2.4.2/v2.4.3 |
| A9 | Flackern in Tueren und ueberdachten Veranden | A7 nur bei Innenanteil >= 0,9 an, < 0,6 aus, dazwischen halten; 85 % der Strahlen | v2.4.3 (86e4aa1) |
| A10 | Veranda und Schatten draussen schwarz nach einem Raum | markierte Strahlen gehen zurueck auf "Himmel" (Vorzeichen-Trick -0, 10000) | v2.4.3 |
| A11 | Glas spiegelt weissen Himmel statt Raum, Glastuer flackert | Miss-Pass nimmt Szenentiefe auch fuer Glas, `draw.rs:4757-4768`, `LARP_MISS_GLASS_DEPTH=0` = alt | v2.4.3 |
| A12 | Luft/Nebel im Raum braun/blau | `Role::Air`, `LARP_AMBIENT_AIR` 1,5 | v2 |
| A13 | Staub, Rauch, Glas als weisse Punkte | `Role::Alpha`, `LARP_AMBIENT_ALPHA` 1,0 | v2 |

Bekannt offen laut DL v2.4.3: leichter blauer Schimmer auf Glas innen mit RT aus.

Dateien und Groesse fuer den Port:
- `crates/larp-gpu/src/ambient.rs` neu, ~3800 Zeilen (davon ~1500 Tests, ~930 HLSL).
- `crates/larp-gpu/src/draw.rs` ~650 Zeilen: `ambient()` 4566-4955, `ambient_table_handle` ~4510,
  `sky_gather_zero` 4420-4469, `miss_layer` 4474, `sky_miss_left_out` 4492, Helfer 8686-8800
  (`BuiltCheck` 8750, `ambient_built_word` 8762, Stencil-Pruefungen 8717/8729), dazu 4
  Aufrufstellen (nach Dispatch 4409-4418, nach ExecuteIndirect 7726-7739, `sky_miss_left_out`
  vor Dispatch 4365 und 7531).
- `crates/larp-gpu/src/pipeline.rs`: Feld `ambient` in `Shader` (DL 69, 206, 622) und ~110 Zeilen
  RT-aus-Liste (907-1007) plus Tests.
- `lib.rs` (`mod ambient`), `docs/environment-variables.md`.

Shader-Uebersetzer: **nein**. Weder `crates/larp-shader` noch `shaders/` noch `shader_cache.rs`.
Cache: NONE. Kein Shader-Neubau.

Spielbytes / Spieladressen: **keine**. Geprueft: keine `+0x...`-Adressen, kein Maschinencode.
Es stehen nur Shader-Hashes (BLAKE3 der Container, wie ueberall in larp), Tabellenplaetze
(z. B. `(1, 176)`) und Bildgroessen (2304x576) drin. Darf committet und gepusht werden.

Abhaengigkeiten, die VI-M fehlen oder anders heissen (geprueft in VI-M-18):
- `crate::rt::active()` fehlt -> `!crate::rt::off()` (6 Stellen in ambient.rs, je 1 in draw.rs
  und pipeline.rs).
- `crate::barriers::compute_uav_sync` fehlt (17 Aufrufe). VI-M hat
  `barriers::host_list_global_or_uav` (`barriers.rs:1233`). Kleiner Helfer noetig (~10 Zeilen).
- `crate::descriptor::stage::take` fehlt, VI-M hat `take_decoded` (`stage.rs:1630`). Betrifft
  `ambient_table_handle`. Anpassen.
- `BuiltCheck`/`ambient_built_word` fehlen, kommen aus DL draw.rs mit.
- Vorhanden: `host::compile` (`host.rs:4519`), `host::transition`, `queue::presented`
  (`queue.rs:1249`), `hostmem::Pool::Bind`, `host.uav_buffer`, `descriptor::view`,
  `descriptor::host::placed_texture`, `make_held`, `gpu_handle`, `stage::region_in`,
  `stage::moved`, `title_null`, `tablefill::writes`, `roots_ref`, `host_compute_lost`,
  `table_slots`, `persistent`, `single`, `HeldResource`.
- Hook-Stellen sehen in VI-M anders aus: VI-M `dispatch` (`draw.rs:5092`) beginnt mit
  `pipeline::is_skipped`, kein `DISPATCHED`-Zaehler; `execute_indirect` bei `draw.rs:7889`.
  Gleiche Idee, andere Zeilen.
- `Shader` in VI-M (`pipeline.rs:59`) hat `container` privat und `builder_spilled` extra; Feld
  `ambient` dazu, Rolle in `shader_hashed` (`pipeline.rs:102`) setzen.

**A0, Pflicht dazu: Series-S-Schachbrett-Resolve.** DL sucht das diffuse Licht nur bei `(1, 176)`.
Der Series-S-Resolve `CS_ScreenProbes_TemporalResolve_CB_*` schreibt es bei `(1, 184)`.
Gefunden und gefixt in larp PR #3083, Commit dedfcfd21 (Dan, 10.12.): `LIGHT_CHECKERBOARD`,
`light_at()`. Ohne diesen Fix laeuft A1 bei ihm vermutlich gar nicht (DL bricht dann mit
"another image" ab, `draw.rs:4921`). Vermutung, nicht im Spiel geprueft. ~15 Zeilen.

Risiko:
- Gross (viel Code), aber nur aktiv mit `LARP_RT=off`. Der normale Starter (RT an) bleibt gleich.
- GPU-Kosten: larp #3084 nennt ~1,1 ms je Frame (GTX 1660 SUPER, nur Diffus + Spiegelung). DL hat
  mehr Passes (Luft, Alpha, Stencil, Sky-Gather, Meter). Schaetzung 1,5-2 ms, **geraten**.
  RT aus spart mehr, als das kostet (bei ihm 71 ms Karte), aber messen.
- **Achtung schwarzes Einblenden:** Memory "Black fade-in on turns" (Verdacht Ambient-Ersatz).
  DLs `LARP_AMBIENT_CELL_RISE=0,6` laesst Licht absichtlich langsam steigen und sofort fallen.
  Das kann genau so aussehen. Zum Gegentest `LARP_AMBIENT_CELL_RISE=0`.
- Warm-Manifest: VI-M nimmt jede unbekannte `LARP_*`-Variable in die Kennung
  (`pipeline/manifest.rs:612-619`). Neue Schalter (`LARP_AMBIENT*`, `LARP_RT_OFF_*`,
  `LARP_MISS_GLASS_DEPTH`, `LARP_RAYMISS_SKIP`) beim A/B werfen das Manifest weg (~1 min
  Neubeschreibung, kein Shader-Neubau). Loesung wie larp dedfcfd21: in `RUNTIME_ONLY` (Zeile 54)
  eintragen.
- DL v2.4.3 ist vom 12.12. (indische Zeit), also ganz frisch und nur vom Autor getestet.

Alle Teile lassen sich zur Laufzeit einzeln abschalten (A/B ohne Neubau):
`LARP_AMBIENT=0`, `LARP_AMBIENT_SPECULAR=0`, `LARP_AMBIENT_AIR=0`, `LARP_AMBIENT_ALPHA=0`,
`LARP_RT_OFF_FOG=1`, `LARP_RT_OFF_SKY_GATHER=1`, `LARP_MISS_GLASS_DEPTH=0`,
`LARP_RAYMISS_SKIP=0`, `LARP_AMBIENT_CELL_RISE=0`, `LARP_AMBIENT_MOST=4`.

### B. larp-PRs zum Licht-Ersatz (Dan / Claude)

- **#2913** (110438aca, "Claude", 07.12.): erster Ersatz + `LARP_HW_RT=0`. Ueberholt.
- **#3083** (Dan; 210e98f89, 72c9e6df6, dedfcfd21; Basis Kaz #1918): Ersatz Diffus, 696 Zeilen.
- **#3084** (Dan; + b413a94bc, 24bae4730, 5f986c0af): + Spiegelungs-Ersatz, 802 Zeilen.
- Einfacher als DL (arbeitet mit Ressourcen statt Tabellen-Handles), aber ohne A2-A13.
- Bringt Kaz' Weg mit (#1918: `LARP_RT=0` heisst dort "Uebersetzen ohne Inline-Ray-Queries",
  aendert `crates/larp-shader` -> Cache PARTIAL/FULL). Das beisst sich mit unserem #676.
  **Nicht als Ganzes nehmen.** Nur daraus holen: dedfcfd21 `light_at` (A0) und die Idee
  "`LARP_AMBIENT*` runtime-only im Manifest".

### C. larp PR #4576 (iguessrob, c529c9c2d, 09.12.): "no-rt" Skip-Liste und Barriere

- Bild: (1) Ohne RT werden Boeden und Glas innen mit Himmelslicht ueberflutet: Skip von
  `CS_Primary_RegisterAllocationRequests` (`14264103296aa43a`) und `CS_Primary_UpdateVirtualTable`
  (`715da27a0501263f`) laesst die Primaer-Probe-Tabelle leer. (2) Tote RT-Passes (IrradianceCache
  x5, RTDistantShadow x4) werden ausgelassen (spart Karte). (3) Globale UAV-Barriere um
  `CS_MaterialTilesInitial` (`bad01f53f53248e5`): schwarz flackernde Kacheln an Kanten weg
  (auf GTX 1660 SUPER A/B getestet).
- Dateien: `pipeline/host.rs` +80, `draw.rs` +36, Tests +33. Rest des PR ist Kaz' #1918 (nicht nehmen).
- Shader-Uebersetzer: nein. Spielbytes: nein (nur Hashes; Namen passen zu VI-M `bvh.rs:307-321`).
- Abhaengigkeit: fragt `larp_shader::emit::host_inline_rt()` (fehlt in VI-M) -> `crate::rt::off()`.
  `HostPipeline` (`pipeline/host.rs:574`, compute-Zweig 889) passt.
- Risiko: (1) macht dasselbe Problem wie DL A7 anders und global (auch draussen). Mit A7
  zusammen unklar: ist die Primaer-Tabelle leer, sind A7s Markierungen wirkungslos. (2) kann
  Fernschatten bzw. Irradiance-Cache mit altem Inhalt stehen lassen (geraten). (3) harmlos.
- Empfehlung: (3) mit RT aus fest an. (1)+(2) nur als Schalter, Standard aus, A/B mit Bildern.
  (2) ist auch ein fps-Hebel (Karte), passt zu "erst fps".

### D. SSR-Vorpasses wellenweit (Glas und Lack mit 4x4-Quadraten)

- Quelle: larp PR #4059 (TallTeezSteez, 4579c98b2, 08.12.), gleich in vodka 0bff20b (jhonboy123,
  11.12.). Nicht in larp main, nicht in VI-M (`by_hash/whole.rs` hat 7168dd78/d2b169b8 nicht).
- Bild: Spiegelungen auf Glas und Autolack in 4x4-Bloecken. Mit RT aus traegt SSR die
  Spiegelungen fast allein, darum hier wichtiger.
- Dateien: `crates/larp-shader/src/emit/by_hash/whole.rs` +4 (+12 mit Kommentar), Test +8.
- Shader-Uebersetzer: **ja**. Nur zwei Programme (`CS_RayPrePass_Opaque_SSR`,
  `CS_RayPrePass_Alpha`) bekommen neue Cache-Schluessel (whole.rs:1-3). Cache PARTIAL, klein.
  Ansagen.
- Spielbytes: nein. Risiko: klein. Gilt fuer 32er-Wellen (RTX 3060: ja).

### E. victory-rx580 "floor_gloss_fix" (bymsec, 6f69333, 08.12.)

- Bild: nasse/glaenzende Boeden innen, leuchtende Augen ohne RT. Begrenzt das raue
  Spekular-GI `(1,160)/(1,168)` und glatte Spiegelungen (`CS_TemporalResolve*_Opaque*`) innen.
  Dazu 7def546 (Sprung nur nach oben, Untergrenze 0,04, NaN-Schutz), 644f1c2 (Tiefe/Stencil-UV
  bei halber Aufloesung).
- Code: alte `victory-gpu`-Basis (rx580 main `ambient.rs` 1469 Zeilen). Nur als Idee portierbar.
- DL hat das raue Spekular-GI nicht (kein `rough` in DL ambient.rs). A4/A5/A11 decken Teile ab.
- Uebersetzer: nein. Spielbytes: nein. Empfehlung: erst nach A, nur wenn Boeden/Augen dann
  noch glaenzen.

### F. Gesichtet, nicht nehmen

- vodka 29a22dc (Ausbloke, Pascal-Paket aus cicicitroen/pascal-gtx10): eigener Ersatz
  (Hydra-Linie, 1655 Zeilen, Standard aus) und `LARP_RT_MISS` (Uebersetzer: jede Ray-Query
  verfehlt ohne Traversierung). Kein Bild-Mehrwert gegen DL. `LARP_RT_MISS` waere hoechstens
  ein spaeterer fps-Versuch (Cache PARTIAL/FULL fuer alle RT-Shader).
- vodka 1644ede/580be20/900f726/3e1abea, 08aa0a4: nur RT an bzw. Ray Reconstruction.
- larp #3082 (Dan, Ray-Query-Ersatzshader unter Tier 1.1), #1918/#1830/#1720 (Kaz, smacket):
  fuer Karten ohne DXR 1.1, nicht fuer unser `off`.
- larp #641 (ZerefDragnee1l, d7947b538, RTGI-Muell aus ungeleerten Heaps): teils durch #4307 in
  VI-M; DL hat zusaetzlich einen Muell-Probe-Filter (`LARP_AMBIENT_FILTER`). Nur ansehen, wenn
  bunte Probe-Bloecke auftauchen.
- larp #4039/#521/#408 (ZerefDragnee1l, ScreenProbes-Barrieren, wave32): AMD-lastig, unklar.
- larp #2890 (Bud-Open, Sonnenschatten-Flimmern bei Low-GI, `shaders/replace`): nicht innen.
- larp #4556 (Ambient-Map unter Wine, RTX 5080): nur Wine.
- kestrel-next e053c4f: RT aus = Dispatches fallen lassen. Kein Bild-Fix.
- Delusion: nur `LARP_RT_SANITIZE` (RT an). Revive: Ersatz in r3/r4 entfernt, nichts.
  larpneo: nichts.

## 4. Port-Reihenfolge (Vorschlag)

1. **A (DL v2.4.3 komplett) + A0 (larp dedfcfd21 `light_at`)** in einem Zweig.
   `!rt::active()` -> `rt::off()`. `compute_uav_sync`-Helfer. Neue Schalter in
   `manifest.rs` `RUNTIME_ONLY`. Cache NONE. Tests aus DL mitnehmen (laufen ohne Karte nicht
   alle: `make(...)` braucht `host()`).
   Erster Bildtest: Haus innen, Tuer, Veranda, Glastuer, mit `VI-M-xx-RT-aus-starten.cmd`.
   Danach im Log suchen: "RT off: the picture is indoors/outdoors", "no stand-in for the
   indirect light" (darf bei Series S nicht dauernd kommen).
2. **C(3)** MaterialTilesInitial-Barriere mit RT aus. Klein. Cache NONE.
3. **D** SSR-Vorpasses wellenweit. Cache PARTIAL (2 Shader). Ansagen.
4. **C(1)+(2)** als Schalter, Standard aus. A/B mit Bildern; (2) zusaetzlich fps messen.
5. **E** nur bei Bedarf, als Neuschreibung nach Idee.

## 5. Credits (fuer README/Commit)

- Praisser/DarlingLucia v2, v2.4.1 (44c39ae), v2.4.2 (5cb2eeb), v2.4.3 (86e4aa1), GPL-3.0-or-later.
- In DLs Ersatz enthalten: beloooo (VIctory-Belobug-AMD), lobomfz/VIctory-xmem #186,
  ReTerryDavis/ReVIctory (40b5f9c, cac3d3c), HUAXIANs/VIctory-RTX (e49340b),
  avatarmanz/VIctory-7900XTX (b4ba4bb, 9576c45).
- larp PR #3083/#3084 (Dan; dedfcfd21 Schachbrett-Resolve), #2913.
- larp PR #4576 (iguessrob).
- larp PR #4059 (TallTeezSteez), vodka 0bff20b (jhonboy123).
- victory-rx580 (bymsec), falls E kommt.
