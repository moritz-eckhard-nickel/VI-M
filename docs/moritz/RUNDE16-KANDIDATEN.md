# Runde 16 – Kandidaten aus dem Fork-Scan (2026-11-30)

Basis: Runde 15 + README (`244f44aa1`), upstream/main `41adb551` ist komplett drin.
Geprueft: 68 PR-Heads (Probe-Merge + Konflikt-Hunks gezaehlt), dazu 14 Fork-only-Commits
und der Turing-Fork `OGShotz/VIctory-Turing` (RTX 2070 8 GB, also fast unsere Karte).
Sauber gegen HEAD ist nur #3824 – alles andere ueberschneidet sich mit Code, den wir schon
gemergt haben. Konflikt-Hunks stehen dabei, damit man den Aufwand sieht.

Status: **Pause bis PCIe x16** – nichts davon ist gemessen. Gemergt wird erst im Worktree
`E:\gta6\try-wt`, getestet, dann mit dem Rundenablauf.

## Vergleichswert (wichtig fuer die Erwartung)

`OGShotz/VIctory-Turing` misst eine **RTX 2070 8 GB** (Budget 6,7 GB, kein ReBAR), Ryzen 7 3700X,
Series S 626p, DLSS Balanced, ohne Frame Generation: **12,4 fps Mittel, 11,9 Median**.
Wir: 12,2 / 12,6 auf PCIe **x4**. Ihr Engpass laut eigener Messung: Submit-Thread 44 ms und
Karte 48 ms laufen nacheinander in einem ~80-ms-Frame. Heisst: x16 hilft der Karte, aber der
Submit-Thread (CPU) bleibt die zweite Wand. Darum steht unten viel CPU-Arbeit.

## A – Bildfehler, klein, zuerst

| # | Was | Trifft uns weil | Hunks | Hinweis |
|---|---|---|---|---|
| #3874 | Schattenstrahlen ohne BVH = verdeckt statt lit: **kein weisses Punktgitter im Schatten** | Launcher setzt `VICTORY_BVH_MISS=1` | 2 | Shader-Cache-Key neu (erster Lauf fuellt Cache). Kostet nichts. Rueckweg `VICTORY_SHADOW_RAYS_LIT=1` |
| OGShotz `ba6e5be107` | Wasser auf 32-Lane-Karten: `_Tiled_LocalLights` endet nie – **dunkle Bloecke auf dem Wasser, bis 8,5 ms Karte** | RTX 20 = 32 Lanes; `VICTORY_WATER_LOCAL_PLAIN` fehlt bei uns | Cherry-pick, Konflikt | Cache-Key neu. Rueckweg `VICTORY_WATER_LOCAL_PLAIN=0` |
| #3686 | Descriptor-Heap: Index hinter den Host-Slots liest Null-Slot statt **fremde Tabelle** (Textur als Buffer gelesen; DEVICE_HUNG #3222) | `d7c2d8a7` (das Fenster, das den Fehler aufmacht) ist bei uns drin | 5 | **Kandidat fuer Lucias schwarze Spikes** (falsche Daten fuer einen Frame) |
| #3918 | FG-Reserve doppelt gezaehlt → Slot-Eviction wirft genutzte Texturen weg: **graue Texturen in Cutscenes** | Mit `moritz-start-framegen`: `SLOT_EVICT=1` + `FRAMEGEN_ROOM_RESERVE` | 2 | Nur beim FG-Start wirksam |
| #3881 | `SUBMIT_SPLIT`: Hash-Pass ueber Kopie ohne Barrier (Race) | Launcher setzt `VICTORY_SUBMIT_SPLIT=1` | 3 | Korrektheit, keine Kosten |
| #3917 | Lane-Maske in Teilgruppen (96 Threads) auf 32-Lane-Host falsch | 32-Lane-Karte | 2 | Shader-Korrektheit, Cache-Key |
| #3894 | Dword-Zugriffe verwerfen die zwei unteren Adressbits wie die Konsole | alle | 1 | Shader-Korrektheit, Cache-Key |
| #3792 | Placed Twins: Kopie in falsches Mip → Liste schliesst nicht (0x80070057) | `HELD_LEVELS` an | 3 | Robustheit |
| #3699 | Aside-Queue: Tile-Mapping-Arbeit wurde uebersprungen, Aufrufer hielt sie fuer erledigt | alle | 2 | Korrektheit |
| #3531 | Last-use-Stempel beim Freigeben loeschen | alle | 1 (1 Zeile) | trivial |
| OGShotz `2bd2f313c0` | `GpuParticleEmit _AttachMesh` auf 32 Lanes geweitet | 32-Lane | Konflikt (3 Dateien) | Partikel; Cache-Key |
| #3475 | **Ursache Textur-Flicker**: Kopie freigegeben, waehrend ein neuer Slot sie gleich braucht | alle | 8 (gross, 1268+) | Spaeter, braucht A/B |

## B – CPU / Submit-Thread (i5-10400F, 6 Kerne)

| # | Was | Gemessen (Autor) | Hunks |
|---|---|---|---|
| #3750 | Slot-Eviction-Suche weg vom Submit-Thread (`SLOT_EVICT_ASIDE`) | 28–79 ms/s auf 8-GB-Karte | 3 |
| #3832 | Volle Karte: Textur-Queue Hold/Wake-Thrash + VirtualQuery-Churn | 6 GB: 546 ms/5 s Mutex-Wartezeit | 7 |
| #3877 | Remap-Queue nur jedes Viertel kompaktieren (draussen) | Lock-Zeit unter Queue-Lock | 2 |
| #3565 | Retires gebuendelt, deklarierte CBVs nicht doppelt dekodieren | 15 % → 2 % der Listen-CPU | 4 |
| #3739 | KeyFilter vor SEEDS/HOST_WRITTEN (jede Texturlesung, 8 Threads) | Lock pro Lesung weg | 11 |
| #3858 | Sweep in begrenzten Schritten | Frames > 100 ms: ~25 → 0–2 pro Lauf | 12 |
| #3754, #3811 | Textur-Room pro Block; unbrauchbare Slot-Eviction-Records | klein | 2 / 1 |
| #1988 | Swapchain auf eigener Queue (`PRESENT_QUEUE=1`, opt-in) | 5090: +5 % | 1 (377+) |
| Ahmedx360 `efcc79758` | List-Scratch in VRAM spiegeln statt ueber PCIe lesen | ungemessen; **interessant gerade bei x4** | Cherry-pick, Konflikt |
| Ahmedx360 `38554b701` | Fence-Waits nicht hinter Submission-Lock (Lock-Convoy) | Autor: „nicht auf Windows kompiliert/gemessen" | Konflikt |
| #3102-Port (`VICTORY_CBV_ROOT`) | heisse Table-CBVs als Root-SRVs | bei OGShotz an; fehlt bei uns komplett | – |

Alle in B nur mit A/B (gleiche Aufnahme, Submit-Thread-ms und fps), nach dem PCIe-Fix.

## C – gross, spaeter einzeln

#3854 (71 Dateien, Submit auf eigenem Thread + AVX2), #3499 (Page Marks, 3080: 18,3 → 20,0 fps; braucht #3641),
#3474 / #3426 (Memory-Guard / Pipeline-Starvation, ueberschneidet unseren Guard), #3500 (8 GB + 6 Kerne, Teil schon drin `4054d195`),
#3631, #2504, #3502. Jeweils eigene Runde mit Messung.

## D – nicht nehmen / schon erledigt

| # | Warum |
|---|---|
| #2988, #2600 | nur fuer 10–12-GB-Karten; 8 GB hat Levels-on-demand / Fenster schon |
| #1938 | Reflex-14-fps-Lock nur mit `CARD_AWAKE=1`; bei uns aus |
| #2042, lasagnaoasis `5ae799a4fb` | `ALIAS_TARGETS` ist bei uns schon standardmaessig aus |
| #3788 | Screen-Wait: wir starten mit `VICTORY_SCREEN_WAIT_MS=0` |
| #3602 | vkd3d/Linux-Teil (Regel: kein Linux) |
| Marker689 `5b3c4b2b67` | Watch-Wartezeit 2 ms – OGShotz hat es wieder zurueckgenommen (`0419662d6`) |
| mikeyoubeach `b16fc58894` | Watchdog-**Byte-Patches am Spiel** (Regel 1, nur lokal); Series S haben wir schon; FG laeuft bei uns ueber MFG Unlocker |
| boludoz `5c48595197` | Deadlock in `nothing_new_in` – die Funktion gibt es bei uns nicht |
| #3904, #3920, #3838, #3701, #3626, #3844 | nur Logtext, Stats-Panel, Doku, Diagnose, Testfixes |
| #3641, #3568, #1518 | allein ohne Wirkung bzw. opt-in ohne Nutzen fuer uns |

## Stand Runde 16 (Bildfehler-Runde, FPS egal; Moritz 2026-11-30)

In `r16-prep` gemergt: #3874, #3531, #3894, #3918 (nur Eviction-Haelfte; die FG-Haelfte deckt
unser `FG_ROOM_ONCE` schon ab), #3881, #3686 (+ Testanpassung), OGShotz `ba6e5be107` (Wasser),
#3475 als Hand-Port des Kerns (`VICTORY_SWEEP_HELD_GRACE_S=10`).
Nicht: #3917 (kollidiert mit unserer `launched_mask`-Logik, gleiche Stelle wie #3871),
#3699 (der Fehler existiert bei uns nicht: `with_copy_queue_sync` fuehrt `f` immer aus),
#3792 (Seed-Kopie bei uns umgebaut, `seed_copy_shape`; spaeter von Hand).

## cool_fox (DoubleGhosty, 2026-11-30 angesehen)

Abzweig von upstream am 2026-11-25, 286 eigene Commits; der Grossteil ist ueber upstream schon bei uns.
- `VICTORY_AMBIENT_FLOOR` (98c3333): **haben wir schon im Code**, Launcher setzt es nicht. cool_fox/Proton
  nimmt 0,4: Zelle im Prolog, Leute nicht mehr als Silhouetten. **A/B gegen die schwarzen Flaechen.**
- `VICTORY_EARLY_LIST` (f7b7da39a): warmer Start zeichnete Himmel gebaendert/ohne Wolken (#59). Nur falls
  Moritz das sieht; Konflikt in `pipeline/make.rs`.
- Haare an (342cfbe60): betrifft nur deren eigenen Cut vom 26.11., bei uns gibt es den nicht.
- Rest: AMD/RDNA2, Proton, 16 GB, X3D-CPUs, Launcher/Release – nicht fuer uns.

## Moritz' Beobachtungen beim R16-Autotest (2026-11-30)

- **Handybildschirm in Cutscene 1** bleibt leer, seit etwa Runde 12 (vorher ging er). Regression suchen:
  Runden 11/12/13 per Bildlauf an derselben Stelle vergleichen, dann die Commits dazwischen eingrenzen.
- **Wieder mehr weisse Texturen und Grafikbugs** in Runde 16. Verdacht zuerst auf die neuen Teile:
  #3475-Port (`VICTORY_SWEEP_HELD_GRACE_S=0` als Gegenprobe), #3894 (`VMEM_ALIGN4`), #3874.

### R16 gemessen (15:00-15:31)

- Autotest: Lauf 2/3 12,5 / 12,9 fps (R15: 12,2 / 12,6). Warnungen im Log 1204 -> 161,
  "Textur still geaendert, neu hochgeladen" 978 -> 55.
- Bildlauf ohne Floor (`shots\20261130-150904-r16_bilder_lauf1`): Zelle sauber, keine weissen Texturen.
- Bildlauf mit `AMBIENT_FLOOR=0.4` (`shots\20261130-152512-...floor04...`): **Aufnahme verrutscht**
  (Sync griff noch am Fenster, Lucia lief 60 s nicht) -> nicht vergleichbar, wiederholen.
  Dabei aber **ein Frame mit schwarzem Polygon-Fleck auf Lucias Ruecken** (`frame-31966.png`,
  Nachbarn sauber) = der bekannte Lucia-Spike. #3686 hat ihn also nicht behoben.

## Ablauf Runde 16 (wenn Pause vorbei)

1. A-Block mergen (Konflikte von Hand), Tests, Builds.
2. Erster Lauf fuellt den Shader-Cache (Key aendert sich) – verwerfen.
3. Bild-Lauf an Balkon/Schatten, Wasser, Korridor 1:53, Lucia 1:10 (Video + Frame-Diff, nicht nur 0,1-s-Bilder).
4. B-Block einzeln per A/B, nur behalten, was misst.

## Neuer Bench (moritz-bench.ps1, 2026-11-30 15:35-15:56)

- Szenen: `testenv-prolog` (Zelle, ~4400 draws) und `bench-nach-prolog` (PR #611, Jason am Haus am
  Wasser, offene Welt, ~8800 draws). Spielstand nach Prolog doppelt gesichert (`saves-backup\*.zip`).
- moritz-input: neue Zeile `R` = Messung erst ab hier (2-s-Proben und Log). Bench: `-Settle` s nach dem
  Laden ohne Eingabe/Messung, jetzt 45 s (25 s reichten in der offenen Welt nicht: Einstiegskamera lief noch).
- A/B `AMBIENT_FLOOR=0.4` (Diagnose-Build + Bilder, je 1 Lauf): Zelle 11,5 -> 10,8, offene Welt 7,5 -> 8,4 fps
  = Rauschen. Im Bild an denselben Stellen kaum Unterschied. **Kein Gewinn, nicht in den Launcher.**
  Die schwarzen Flaechen (Korridor 1:53) sind in diesen Szenen nicht zu sehen; dafuer eigener Lauf noetig.

### R16-Grundlinie mit dem neuen Bench (normaler Build, 90 s Bewegung, 16:22-16:57)

| Szene | Lauf 1 (Cache) | Lauf 2 | Lauf 3 |
|---|---|---|---|
| Knast | 11,9 | (Haenger) | 12,1 (p95 115 ms) |
| Offene Welt | 8,4 | 8,6 | 8,4 (p95 ~185 ms, ~8400 draws) |

**Haenger in Knast Lauf 2** (Log `...152816-6992.log`): Log hoert 16:32:34 mitten im Laufen auf, kein
ERROR/Panic/device removed, Fenster "Keine Rueckmeldung". Letzte Zeilen: Sweep (32,7 ms, eigener Thread),
"black face fix"-Admits. 1 von ~15 Laeufen heute, in R15 nicht gesehen. Verdacht: #3475-Port
(`note_named` nimmt `PLACED_TEXTURES` beim Slot-Schreiben, Sweep prueft `held_now_or_lately`) -> Lock-Reihenfolge
pruefen; Gegenprobe `VICTORY_SWEEP_HELD_GRACE_S=0`. Beim naechsten Haenger: Prozess-Dump ziehen, bevor das Skript schliesst.

### R16b Haenger-Fix (b9a68bf00, victory-r16b.exe, SHA 2873B464688A...)

`placed_named` nur noch `try_lock` auf `PLACED_TEXTURES`. Bench 3+3 Laeufe 17:27-17:57: **kein Haenger**,
Zelle 12,9 / 12,4 / 12,9, offene Welt 9,0 / 8,6 / 9,2 fps. Bei einem Haenger auf ~15 Laeufe noch kein Beweis.
