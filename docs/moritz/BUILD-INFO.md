# Abschluss 2026-12-03: fps-Arbeit beendet, neuer lokaler Fork

Im Einsatz bleibt victory.exe R27b (075d383f...), Profil moritz-start-r27, Shader-Cache am 2026-12-03 07:54 neu vorgeladen. Gemessen: 85,6 bis 92,3 ms Median je Bild (Mittel rund 89,5 ms, 12 fps). R29c (victory-r29c.exe) bringt nichts und ist nicht eingesetzt. Alles liegt jetzt auch im neuen lokalen Fork E:/gta6/VIctory-NVIDIA-M (Zweig main, Commit d276570aa und Nachfolger): Zusammenfassung in docs/moritz/ABSCHLUSS-2026-12-03.md, alle Laeufe in docs/moritz/nachtprotokoll-r27.md, Werkzeuge in tools/moritz. Das urspruengliche Repo E:/gta6/VIctory-NVIDIA bleibt unveraendert.

# Build-Info (Runde 29c, Moritz Victory Fork: Messnacht, KEIN fps-Gewinn, nicht als victory.exe eingesetzt)

Code 89e987370, Branch r26 (Worktree E:/gta6/r25), NUR LOKAL, Build 2026-12-03 04:17 (vor dem Commit gebaut, gleicher Code), Release mit LTO und AVX2 (target-cpu=x86-64-v3). SHA-256 a2c02129e48fe66918e29751b62ed371238a080d298ebe8cf1542b4c9f7141f6. Liegt als E:/gta6/gta6/victory-r29c.exe und E:/gta6/moritz-local/r16/exe/victory-r29c-avx2.exe. victory.exe im Spielordner bleibt R27b (075d383f...).
Runde 29c, Code: Umbau 1-4 (gemerkte Anfragen, uebernommene Listen-Ansichten), Tabellen-Split (VICTORY_TABLE_CBV_SPLIT, _PAST, _FORCE) mit Zaehlern je Ablehnungsgrund, fester Platz fuer gemerkte Tabelleneintraege, VICTORY_LEAVE_OUT_NAMES, feinere Stufen in VICTORY_CALL_STATS, libopus (VICTORY_OPUS_NATIVE). Alle neuen Schalter sind aus.
Warum nicht eingesetzt: in rund 60 Laeufen (je 7 min) hat nichts die Bildzeit bewegt (Kontrollen 91-98 ms, 11 fps). Die Exe hat eine neue Uebersetzer-Kennung (Cargo.lock mit libopus): ihr erster Start loescht und baut den Shader-Cache neu (rund 1 h mit Vorladen).
Tests: cargo test --workspace 2.956 gruen, 1 rot (xtask policy: host.rs ueber 1 MiB, schon vorher). Clippy -D warnings gruen (mit und ohne --all-features).
Messwerte und Begruendung: E:/gta6/moritz-local/r16/nachtprotokoll-r27.md (Eintraege 2026-12-02 16:00 bis 2026-12-03 03:55), E:/gta6/HANDOFF.md Abschnitte 6g bis 6i.
Vorige: victory-r27b.exe (im Einsatz), victory-r27.exe, victory-r26.exe.

# Build-Info (Runde 27b, Moritz Victory Fork: die zwei fehlenden Licht-Shader laufen wieder)

Code 647c246a4, Branch r26 (Worktree E:/gta6/r25), NUR LOKAL, Build 2026-12-02 02:32, victory.exe SHA-256 075d383fadba92225d8a8074b140b92b70b9caf02dfece57d88d3fdf82156450 (Kopie victory-r27b.exe; R27 bleibt als victory-r27.exe).
Runde 27b, Code: play.rs, VICTORY_WAVE_FOLDED_SKIP ohne CS_TemporalResolve2_Opaque_FrameStatistics_357e0818 und CS_TemporalResolve1_Alpha_68979fba (44 statt 46 Namen). Die ungefaltete Form dieser zwei wird auf der RTX 2080 SUPER abgelehnt ("no wave32 lowering"), ihre Durchgaenge fielen seit spaetestens R21 weg. Gefaltet uebersetzen sie.
Profil moritz-start-r27 (aktualisiert): 12 DirectStorage-Worker auf -1, MIP_SKIP=1 ab 512 px; RT_SKIP_DEAD=inputs ist raus (Autobench: kein Unterschied). moritz-start-r27f = dasselbe mit ausgeschriebener Liste (fuer die R27-Exe).
Autobench Nacht 2026-12-02 (Open World, 720p, je ~138 s): R27 Basis 86,3-90,8 ms (Mittel 88,4, fps 12); RT_SKIP_DEAD=0 88,6/91,6; =safe 83,4/89,5; ADVISOR=0 90,0/88,1; r27f (beide Shader laufen) 88,2/91,2/93,4/89,2 (Mittel 90,5, fps 11-12). Referenz R23 in 540p: 84,9 ms.
Tests: victory (App) 123 gruen; victory-gpu 1.304 gruen, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features).
Preload: keiner noetig, wenn r27f schon lief (gleicher Cache-Schluessel); sonst alle Shader (~20 min). Licht im Haus: nicht geprueft, die Bench-Route geht nicht hinein.
Vorige: victory-r27.exe, victory-r26.exe, victory-r25c.exe.

# Build-Info (Runde 27, Moritz Victory Fork: zurueck auf den schnellsten sauberen Stand, Shader-Diagnose)

Code fd450a70f, Branch r26 (Worktree E:/gta6/r25), NUR LOKAL, Build 2026-12-02 00:13, victory.exe SHA-256 12a3069d84ef153984acee442ad00045e57f55e037b51bef815089d975a69238 (Kopie victory-r27.exe; R26 bleibt als victory-r26.exe).
Runde 27, Code: die Warnung "shader does not translate" nennt den Programmnamen (pipeline.rs program_name). Der Code der VRAM-Reserve (R26) bleibt drin, ist aber ohne Schalter aus.
Profil moritz-start-r27: wie r25b (12 DirectStorage-Worker auf -1, MIP_SKIP=1 ab 512 px, RT_SKIP_DEAD=inputs). Raus: VRAM-Reserve, CARD_WINDOWS_LATE/MB/PERCENT, AMBIENT_SPECULAR.
Moritz' Sitzungen, Median-Bildzeit im Spiel: R24b 87,8 ms, R25 98,8, R25c 96,8, R25d 104,5 (mit AMBIENT_SPECULAR), R26b 119,0 (mit Reserve; Texturen verhungern, weisse Pflanzen, nur 410 MB Fenster im VRAM).
Tests: victory-gpu 1.304 gruen, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features).
Preload: nur Pipelines. Nachtlaeufe (Autobench) stehen in E:/gta6/moritz-local/r16/nachtprotokoll-r27.md.
Vorige: victory-r26.exe, victory-r25c.exe, victory-r25b.exe.

# Build-Info (Runde 26, Moritz Victory Fork: VRAM-Reserve fuer die Geometrie-Fenster)

Code c3828ee77, Branch r26 (Worktree E:/gta6/r25, von r25 abgezweigt), NUR LOKAL, Build 2026-12-01 23:31, victory.exe SHA-256 989ebdb8dba7337d82c0877dc21d5391479d9a6cb6523d9ce7e23c25c94edf31 (Kopie victory-r26.exe; R25c bleibt als victory-r25c.exe). Die Exe wurde aus dem Arbeitsbaum vor dem Commit gebaut (gleicher Code).
Runde 26, Code: VICTORY_CARD_WINDOWS_RESERVE_MB (Standard 0): die Textur-Schlange laesst so viel Kartenspeicher fuer die Fenster auf Titelspeicher frei (shadow.rs window_room_kept, resource.rs queue_room_kept an vier Stellen).
Profil moritz-start-r26: RESERVE_MB=1280, CARD_WINDOWS_MB=1280, CARD_WINDOWS_PERCENT=90, CARD_WINDOWS_LATE=1, MIP_SKIP=2, MIP_FULL_PEOPLE=0, AMBIENT_SPECULAR=1; sonst wie r25b (12 DirectStorage-Worker, RT_SKIP_DEAD=inputs).
Vorher gespielt: R25c (LATE ohne Reserve: 0 Fenster auf der Karte, 11 fps), R25d (Obergrenze 1280 ohne Reserve: 274 MB Fenster auf der Karte, 10 fps, rxpci 5,6 GB/s).
Tests: victory-gpu 1.304 gruen, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features). App-Tests unveraendert (123 gruen in R25c).
Preload: nur Pipelines. Nicht gespielt, nicht gemessen.
Vorige: victory-r25c.exe, victory-r25b.exe, victory-r25.exe.

# Build-Info (Runde 25c, Moritz Victory Fork: Screenshot-Taste, Bus-Paket im Profil)

Code 7d42f8280, Branch r25 (Worktree E:/gta6/r25), NUR LOKAL, Build 2026-12-01 22:51, victory.exe SHA-256 5028d9128aef6f5794356d6c700ec750793b59ccade7385b48ca8316768d8bee (Kopie victory-r25c.exe; R25b bleibt als victory-r25b.exe). Die Exe wurde aus dem Arbeitsbaum vor dem Commit gebaut (gleicher Code).
Runde 25c, Code: Screenshot-Taste OE (VK_OEM_3, VICTORY_SHOT_VK) speichert das naechste Bild als PNG nach LOCALAPPDATA/victory/shots (VICTORY_SHOT_DIR); an ausser mit --noscreenshot oder F1 "SCREENSHOT KEY (OE)" (VICTORY_SHOT_KEY=0).
Profil moritz-start-r25c: wie r25b plus Bus-Paket VICTORY_CARD_WINDOWS_MB=2048, VICTORY_CARD_WINDOWS_LATE=1, VICTORY_MIP_SKIP=2 (alle drei neu fuer diesen PC, ungetestet). Rueckfall: moritz-start-r25b.
Messsitzung R25b (Moritz spielte, Pipeline-Zeitmesser + nvidia-smi dmon): Karte 80-99 % belegt bei 100-117 von 250 W, Speicher-Controller 3-7 %, PCIe herein 4-6,5 GB/s; 85-114 ms Kartenzeit in 2.500-3.000 Bindungen von ~1.500 Pipelines, groesste 3,0 ms. 3.856 MB Fenster im PC-RAM, davon 1.507 MB nur an der 649-MB-Obergrenze gescheitert. Moritz: Audio 1a, keine weissen Texturen, Shading weiter kaputt.
Tests: victory (App) 123 gruen; victory-gpu 1.304 gruen im zweiten Gesamtlauf, im ersten 1 rot (shadow::wide_tests::nested_wide_each_scoped_handles_overflow_concurrency_and_panics, Nebenlaeufigkeit, einzeln 5 von 5 gruen). Clippy -D warnings gruen (mit und ohne --all-features).
Preload: nur Pipelines. Nicht gespielt, nicht gemessen.
Vorige: victory-r25b.exe, victory-r25.exe, victory-r24b.exe.

# Build-Info (Runde 25b, Moritz Victory Fork: Antwort auf Moritz' R25-Playtest)

Code e2846f1f6, Branch r25 (Worktree E:\gta6\r25), NUR LOKAL, Build 2026-12-01 22:27, victory.exe SHA-256 99710ce690f9db39fd5ff5900d25f2cfc7d96c990c1f77ba112532c1613eb173 (Kopie victory-r25b.exe; R25 bleibt als victory-r25.exe). Die Exe wurde aus dem Arbeitsbaum vor dem Commit gebaut (gleicher Code).
Runde 25b, Code: VICTORY_RT_SKIP_DEAD=inputs (pipeline/make.rs): nur CSComputeSkinning* und CSGenerateHairVB (Geometrie fuer den BVH-Builder) fallen weg, die Screen-Probe-Traces laufen.
Profil moritz-start-r25b: VICTORY_DSTORAGE_WORKERS=12 + VICTORY_DSTORAGE_PRIORITY=-1 (wie bis R23c; seit R24/#4639 waren es 3 Worker auf Prioritaet 0, Verdacht fuer Audio-Aussetzer und langsames Nachladen), VICTORY_RT_SKIP_DEAD=inputs, VICTORY_MIP_SKIP=1 wieder ab 512 px, VICTORY_XMA_PRIORITY raus.
Moritz' R25-Log (4,2 min ab Minute 2, Aufwaermphase): Median 11,0 fps, 98,8 ms, 7.214 verdraengt/min, K 295/min, Submit-Thread 62-80 ms. Shading besser als R24b, im Haus noch falsch, Spiegelungen im Auto kaputt, Audio schlecht.
Tests: victory-gpu 1.304 gruen, 0 rot (ohne parallelen Build). Clippy -D warnings gruen (mit und ohne --all-features). App-Tests unveraendert (122 gruen in R25).
Preload: nur Pipelines. Nicht gespielt, nicht gemessen.
Vorige: victory-r25.exe, victory-r24b.exe, victory-r23c.exe.

# Build-Info (Runde 25, Moritz Victory Fork: Look zuerst nach Moritz' R24b-Playtest)

Code ee696c5db, Branch r25 (Worktree E:\gta6\r25, von r24b abgezweigt), NUR LOKAL, Build 2026-12-01 22:04, victory.exe SHA-256 fd6e315a5371f606638f811087076ef4b8b6d0d09c4a4cd9a96229f721d59119 (Kopie victory-r25.exe; R24b bleibt als victory-r24b.exe). Die Exe wurde aus dem Arbeitsbaum vor dem Commit gebaut (gleicher Code).
Runde 25: Overlay schwarz (host/font.rs theme), Titel "MORITZ VICTORY FORK  R25"; Texturen von Menschen (Vertex-Layout mit BLENDINDICES/BLENDWEIGHT, VICTORY_MIP_FULL_PEOPLE) und von Draws ohne Tiefe/Stencil (Menue, Ladebildschirm, HUD, VICTORY_MIP_FULL_FLAT) bleiben unter MIP_SKIP voll; Series S startet nie unter 720p (play.rs, zurueck mit VICTORY_S_RES_BELOW_720=1).
Profil moritz-start-r25: wie r24b, aber OHNE VICTORY_RT_SKIP_DEAD (Verdacht: kaputtes Shading), VICTORY_MIP_SKIP=1 + VICTORY_MIP_SKIP_MIN=2048 (statt 2 ab 512), VICTORY_XMA_PRIORITY=2 (Audio-Knackser, ungetestet).
Moritz' R24b-Log (11,8 min ab Minute 2): Median 12,0 fps, 87,5 ms, 4.634 verdraengt/min; R23c-Log: 12,0 fps, 83,2 ms, 4.682/min. Texturbloecke 2,6-2,9 GB egal ob MIP_SKIP 0, 1 oder 2.
Tests: victory (App) 122 gruen; victory-gpu 1.303 gruen, 1 rot im Gesamtlauf (host::refresh_tests::only_what_differs_goes_up, bekannt wacklig: einzeln auf r25 3 von 9 gruen, auf unveraendertem r24b 4 von 6 gruen, lief neben dem Release-Build). Clippy -D warnings gruen (mit und ohne --all-features).
Preload: nur Pipelines (Uebersetzer und Cache-Schluessel unveraendert). Nicht gespielt, nicht gemessen, kein Screenshot-Bogen.
Vorige: victory-r24b.exe, victory-r23c.exe, victory-r23.exe.

# Build-Info (Runde 24b, Lite-Forks integriert; Runde 24, 8 Upstream-Merges + Menschen-Ausnahme fuer MIP_SKIP)

Code edecbc2c8 (+ Handoff 46c615d3b), Branch r24b, NUR LOKAL (Push gescheitert: Fork und Upstream am 2026-12-01 per DMCA gesperrt), Build 2026-12-01 20:04, victory.exe SHA-256 ce8e8f800e1560a427096d969b836366399cef8e7d8bec5dee6506fb4d20395e (Kopie victory-r24b.exe; R23c: victory-r23c.exe).
Runde 24: upstream/main 5fabb46ea (F1-Menue, F3-Panel), #4635 PRESENT_PACE, #4488, #4639, #4444, #4757 (Schalter aus), #4683 SHADER_SINK, #4680 GUARDED_UNIFORM (Cache-Schluessel 55 -> Preload ~55 min), MIP_SKIP aus R23c, VICTORY_MIP_FULL_SHADERS (Texturen der Draws dieser Shader bleiben ganz; Hashes noch unbekannt), VICTORY_SKIP_PIPELINES auch im Release.
Runde 24b: lite2 ae76423b3 (Residency-Diagnose, reservierte Texturen bleiben gekachelt), LITE: VICTORY_MAX_ANISO (Standard 16 = gleich), VICTORY_POOL_IDLE_BLOCKS (Standard ohne Grenze). Profil moritz-start-r24b: wie r23c + VICTORY_RT_SKIP_DEAD=safe. Triage der nicht uebernommenen Lite-Commits in HANDOFF.md.
Tests: victory-gpu 1.304 gruen, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features).
Preload: alle Shader (~55 min). Nicht gespielt, nicht gemessen.
Vorige: victory-r23c.exe, victory-r23.exe, victory-r22.exe.

# Build-Info (Runde 23c, VICTORY_MIP_SKIP, Profil r23c 720p; Runde 23, ASK_WIDE)

Code e02fc820a, mit Doku als 6aacd7900 auf Fork moritz-low-vram und main gepusht, Build 2026-12-01 19:05, victory.exe SHA-256 5ba7c7e1083ef42b7243131bd62368204088cee410c9fcaab5d8422cf95886ed (R23: victory-r23.exe).
Runde 23: eigener Code ASK_WIDE (Write-Watch-Abfrage auf die Helfer verteilt, Schalter VICTORY_ASK_WIDE, aus). Acht Schaltertests ohne Gewinn; SEND_FREE_FIRST + CARD_STEPS_LEARN + LATE_FILLS zusammen: schwarze Bilder/Magenta, einzeln sauber. Alle aus.
Runde 23c: VICTORY_MIP_SKIP=<n> (resource.rs skip_floor in base_level): grosse Texturen (ab VICTORY_MIP_SKIP_MIN=512 px) ohne ihre obersten n Stufen auf der Karte. Neues Startprofil moritz-start-r23c: Series S 720p (DLSS Quality), MIP_SKIP=2, THIN_THREADS=8, KEEP_SHOWN=2.
Open-World-Autotest (x16, 540p): R23 12/12/12 fps, Bildzeit 87,7/85,8/85,0 ms. Spiel-Logs Moritz: R23 12 fps (79,6 ms), FG 2x + Limit 10: 10 echte fps sehr gleichmaessig, R23c 720p + MIP_SKIP=1: 13 fps (80,6 ms), fuehlbar fluessiger, kein Unterschied sichtbar; 540p -> 720p im Spiel +1,2 fps.
Tests: victory-gpu 1.337 gruen, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features).
Preload: nur Pipelines. MIP_SKIP=2 ungemessen. Gespielt: R23 (normal und FG), R23c mit MIP_SKIP=1.
Vorige: victory-r23.exe, victory-r22.exe, victory-r21.exe.

# Build-Info (Runde 22, Profiler-Lauf, THIN_THREADS=8, #4774 Teil 1 als Schalter)

Code 73d4d9814, mit Doku als 056fcf7de auf Fork moritz-low-vram und main gepusht, Build 2026-12-01 09:35, victory.exe SHA-256 3d9ce36ed5ec811f4af1023933c5412912ad2cd6eb635fd093d69fa0a24205c8.
Runde 22: upstream #4774 Teil 1 (No-op-Refreshes schon in Batch::add verworfen) sicher portiert: ohne Verbreitern von Batch::ahead, Snapshot per Generation; Schalter VICTORY_FLUSH_FAST_NOOP=1, Standard aus. Startprofil + VICTORY_THIN_THREADS=8.
Profiler (Diagnose-Build R21, VICTORY_PROFILE=1): kein einzelner Hotspot; Submit-Thread 8,9 % Warten auf Helfer, 6 % GetWriteWatch, 6 % memcpy; List-Threads draw::State::tables 6,5 %. Die Diagnose-Exe uebersetzt beim ersten Start alle Shader neu (~50 min).
Open-World-Autotest (x16): R22 12/12/12 fps, Bildzeit 87,9/82,6/87,4 ms. FLUSH_FAST_NOOP=1 und CARD_AWAKE=1 ohne Gewinn. THIN_THREADS 4: 91-92 ms (schlechter), 8: 82,8/82,9/79,8 ms, 10 % 11/11/11 (ins Profil), 10: 84-87 ms.
Tests: victory-gpu 1.333 gruen, 2 rot im Gesamtlauf (only_what_differs_goes_up bekannt wacklig, cardmem a_buffer_and_a_heap_are_counted_until_they_go), beide einzeln 3/3 gruen. Clippy -D warnings gruen (mit und ohne --all-features).
Preload: nur Pipelines (Uebersetzer unveraendert). Nicht gespielt.
Vorige: victory-r21.exe, victory-r20.exe, victory-r19.exe.

# Build-Info (Runde 21, #4532 #4712 #4682; Runde 20, #4653 #4655 MANY_CHUNK)

Code 005f411f7, mit Doku als e0a4cda90 auf Fork moritz-low-vram und main gepusht (R20 = 86d00f539 darin), Build 2026-12-01 06:5x, victory.exe SHA-256 6f01bec63d843a853230baf74e386da27f8209827695fd580425eb94fcdadc2d (R20: 9ecc7ad14afa8731a93526367d3b1e9a62381d2dbf728462821e6d1aaacc5443).
Runde 20: upstream #4653 (Write-Watch nur neue Zeilen, VICTORY_HEAP_ASK_LINES an), #4655 (Zeichen-Queue hohe Prioritaet, VICTORY_QUEUE_HIGH/GPU_PRIO an), VICTORY_MANY_CHUNK als Schalter (#1556, Standard 64).
Runde 21: #4532 (ahead-Snapshot je Generation), #4712 (Early-Z fuer Shader mit Sampled-Marks; Feld writes_uavs wieder eingefuegt, Testfall 5 ohne DXIL-Validator), #4682 (Rueckkopieren von Texturen parallel).
Open-World-Autotest (x16): R20 12/12/12/12 fps, Karte 94-97 % belegt. R21 11/12/12, p95 116-139 ms, Karte 85-89 % belegt (wartet 8-11 ms/Bild auf den Submit-Thread). Schalter ohne Gewinn: WAIT_RESIDENT=textures, OFF_LINE=1, STORE_BESIDE=1, MANY_CHUNK=8.
Tests: R21 2.976 gruen (nach Testfix), R20 2.970 + 1 Wackeltest (only_what_differs_goes_up, einzeln 3/4 gruen). Clippy -D warnings gruen (mit und ohne --all-features).
Preload-all R21: 55,6 min (Shader-Uebersetzer geaendert, alle ~26.000 Shader neu). Nicht gespielt; Moritz hat dem Autotest zugeschaut: kaum weisse Texturen, Haus in der Einfuehrungsaufnahme ~1,5 s bis vollstaendig.
Vorige: victory-r20.exe, victory-r19.exe, victory-r18b.exe.

# Build-Info (Runde 19, Open-World-Autotest, upstream/main, KEEP_SHOWN=2)

Code 52627ad82, mit Doku als 8704cc250 auf Fork moritz-low-vram und main gepusht, Build 2026-12-01 03:13, victory.exe SHA-256 caa18ee2e76c0ab8ad9ac09c5a8df9b30bc79b8b47a76cec478cadbd82c16d8d.
Runde 19: upstream/main 7d93ee075 gemergt (4e0a210ba, Konflikte meist Fork-Seite), PRs #4341 (Profiler, nur Diagnose-Build), #4376 (Flacker-Zeile), #4644 (nur Schalter, Standard gleich), #1938 (14-fps-Lock mit FG/Reflex, Cherry-Pick). Startprofil + VICTORY_KEEP_SHOWN=2 (#4602).
Neuer Test: moritz-openworld.ps1 (Handoff Abschnitt 5). Spielstand beginnt draussen auf der Veranda; Weg = Kamera Richtung Land (inputs\weg-haus.txt, draussen=7000).
Open-World-Autotest (x16): R18b 12,0/12,0/12,0 fps, 10% 10-11, p95 139-143 ms, K 374-688, verdraengt 5.700-6.700/min (neue Basis). R18b+KEEP_SHOWN=2: 12/13/12, grauer Platzhalter 220-231 Tsd. -> 121-138 Tsd. (-42 %), K 976-3.615. R19: 13/12/12, p95 132-141 ms, K 653-2.120, verdraengt 7.000-7.900/min.
Tests: 2.971 bestanden, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features). Preload-all: 89.071 Pipelines, 0 fehlerhaft, 12 min.
Nicht gespielt. Vorige: victory-r18b.exe, victory-r18.exe (schlecht), victory-r17b.exe.

# Build-Info (Runde 18b, R18 ohne #4493/#4509/#4506, Exit-Fix)

Commit f3c301d9e (Code), mit Doku als 53e822db0 auf Fork moritz-low-vram und main gepusht, Build 2026-12-01 01:50, victory.exe SHA-256 686bea16215cb570c305bcb9accdf537d2d004c6b18d2c188e4b498afcc80ed6.
Runde 18b: Spieltest R18 (2026-12-01) zeigte mehr Weiss und Low-Poly, Licht im Haus kaputt. Raus: #4493 und #4509 (Textur-Hash jedes 64. Bild, neue Texturen kalt: bis 4 s zu spaet bei 15 fps), #4506 (Marks aus: Slot-Eviction gab nichts mehr frei, Karte 6.679 von 6.928 MB).
Exit: Abbau-Wartezeit 4 s statt 15 s; der Waechter schreibt "victory reap: ... ended it outright" ins Log, wenn er hart beenden musste.
Startprofil wieder wie R17b (ohne Satz aus #3199 und STORE_BESIDE); .cmd pausieren nur noch bei Fehler.
Tests: 2.935 bestanden, 1 rot: host::refresh_tests::only_what_differs_goes_up wackelt (einzeln 3 von 4 gruen, nicht von R18b). Clippy -D warnings gruen (mit und ohne --all-features).
Erster Start uebersetzt die Shader neu (Marks wieder an): mit --preload-all starten.
Vorige: victory-r18.exe (schlecht), victory-r17b.exe, victory-r16b.exe.

# Build-Info (Runde 18, weisse Texturen und CPU-Zeit)

Commit d68007402 (Fork moritz-low-vram und main, mit Handoff als 9031159f6 gepusht), Build 2026-11-30 23:28, victory.exe SHA-256 36b12c02dcd838dd4b1c9ae17cab3388fb8a93c8b6b76574b7565d625c2912f6.
Runde 18: R17-Fixes (952780208, a50a71cdb, c394183f3), upstream/main e1251c319 (#4231, #4176), PRs #4441 #4509 #4493 #4506 #4432 #4348 #4339 #4242 #4319. Ausgelassen: #4454.
Tests: 2.936 bestanden, 0 rot. Clippy -D warnings gruen (mit und ohne --all-features).
Startprofil performance-r18: Satz aus Issue #3199 + VICTORY_STORE_BESIDE=1 (siehe moritz-start-performance.ps1).
Shader-Uebersetzung geaendert (Sampled-Marks aus, WAVE_FOLDED im Profil): erster Start baut alle Shader vorher.
Vorige: victory-r17b.exe, victory-r17.exe, victory-r16b.exe.

# Build-Info (Runde 17, upstream/main + offene PRs)

Commit dd6800dcf (Fork moritz-low-vram, gepusht mit Handoff als 0f55f74eb; Testfixes 952780208 lokal), Build 2026-11-30 19:46, victory.exe SHA-256 d302900deeb6004db0b9a493a0f66f4fdf23a9438c9774b31b9989d385607e19.
Runde 17: upstream/main 84bd61e2c (386 Commits) gemergt (bb3e54185), dazu 87 offene Upstream-PRs, die sauber passten (Liste in MERGED-PRS.md).
Raus mit dem Merge: unsere host/send.rs-Extras (direkte Sends, pack_scatter, Spare-Low-Water, #3881), unser Heap-Allokator, #3798 (BCPack AVX-512), unser Hurry-Code auf #2580 (upstream zurueckgenommen: schwarze Schattenflaechen beim ersten Start).
Tests: gpu 1.285 + 5 rot, shader 614 + 2 rot, xtask 8 + 1 rot, Rest gruen. 7 davon sind Testfehler (PR-Tests schon auf ihrem Zweig kaputt, Upstream-Tests fuer Code, den der Fork anders hat, ein Upstream-Fehler) und lokal angepasst, noch nicht neu gelaufen; offen: shader a_join_fed_by_a_scalar_load_is_data_on_the_retry (Kontrolle verweigert nicht mehr).
Hardware: GPU jetzt PCIe Gen3 x16 (vorher x4); alle FPS-Zahlen davor nicht vergleichbar, Basis neu messen.
Shader-Cache-Key geaendert (FORMAT im Key): erster Start uebersetzt neu, dauert laenger.
Vorige: victory-r16b.exe, victory-r16.exe, victory-r15.exe.

# Build-Info (Runde 16, Bildfehler)

Commit 03ef9fc16 (Fork moritz-low-vram), Build 2026-11-30, victory.exe SHA-256 353b6037df6c73f287a387d030817a63f46b60485bee845a9112f4a3c0449bad.
Runde 16: upstream #3874 #3686 #3918 (Eviction-Haelfte) #3881 #3894 #3531; Fork OGShotz ba6e5be107 (Wasser 32 Lanes); eigener Port Kern von #3475 (VICTORY_SWEEP_HELD_GRACE_S=10).
Tests: gpu 1.153, victory 116, shader 587 gruen (2 Tests nach #3686 angepasst).
Shader-Cache-Key geaendert (neue Schalter): erster Start uebersetzt neu, dauert laenger.
Diag-Build: E:\gta6\gta6\diagictory.exe. Vorige: victory-r15.exe, victory-r14.exe.

# Build-Info (Runde 15)

Commit ae9daff06 (Fork moritz-low-vram), Build 2026-11-30 12:4x, victory.exe SHA-256 c4a09849bad5ceb471052fb80aa4cdb6e4937dcd7e52e9aa391e1d59a61a4959.
Runde 15: upstream #3896 #3809 #3895 #3888 #3868 #3627 #3889; eigener Fix Fenster auf der Karte fuer 8-GB-Karten (window_card_mb=649 statt 0).
Tests: gpu 1.151, hle 496, loader 79, victory 116, shader gruen (nach Revert von #3871).
Autotest performance (Lauf 1 fuellt den Shader-Cache): Log-Median 13,4 / 12,2 / 12,6 FPS, p95 104,2 / 112,4 / 114,3 ms (Runde 14: 11,4 / 11,4). Gewertet Lauf 2/3: +8-10 %.
A/B Runde 14: SWEEP_ASIDE=1 11,9 / 11,6 (p95 94,6 / 97,4 ms), FRAME_PACE=auto 11,1 (p95 116 ms, ein Lauf, abgebrochen).
Hardware: GPU mit PCIe Gen3 x4 statt x16 (CPU-Slot, Link trainiert x4); Karte ~120 von 250 W, Speichercontroller 6 %.
Vorige: victory-r14.exe, victory-r13.exe, victory-r12.exe.

# Build-Info (Runde 14)

Commit 274947b86 (Fork moritz-low-vram), Build 2026-11-30 11:35, victory.exe SHA-256 676b2b67b7eb15024501aa07c31202e382407c2c0ef9d508809600376795e367.
Runde 14: upstream #3840 #3850 #3833 #3851.
Tests: gpu 1.149, hle 495, loader 79, victory gruen.
Autotest performance: Log-Median 11,4 / 11,4 FPS, p95 101,1 / 110,3 ms, laengster 3,77 / 3,94 s (Runde 13: 12,0 / 11,4).
Bilder (diag): Zelle nach der ersten Cutscene alle 0,5 s (Runde 13, 120 Bilder) und alle 0,1 s (Runde 14, 82 Bilder): keine schwarzen Artefakte, kein weisser Blitz.
A/B Runde 13 + VICTORY_LDS_BOUNDS=0: Median 11,7, p95 96,7, p99 107,6 ms; bleibt aus (Shader ohne Grenzpruefung).
Vorige: victory-r13.exe, victory-r12.exe, victory-r11.exe.

# Build-Info (Runde 13)

Commit 83cd71f57 (Fork moritz-low-vram), Build 2026-11-30 10:1x, victory.exe SHA-256 f9d0da0b15d69644615b037373820405ce0b0c4dca2c811a8839587b56118c28.
Runde 13: upstream #2240 #2234 #3818.
Tests: gpu 1.135, hle 494, victory gruen.
Autotest performance: Log-Median 12,0 / 11,4 FPS, p95 106,1 / 104,2 ms, laengster 4,21 / 3,87 s (Runde 12: 11,4 / 11,6).
Vorige: victory-r12.exe, victory-r11.exe.

# Build-Info (Runde 12)

Commit 8d3138a63 (Fork moritz-low-vram), Build 2026-11-30 09:1x, victory.exe SHA-256 9955e297f0895d8e9ec6ca053b6377e4d9e2bf694b9645dab4edc6816b0f672c.
Runde 12: Licht-Nachziehen nach Zeit, upstream #3799 #3785 #3798; heraus #1944 #3804 #3808.
Tests: gpu 1.131, hle 494, loader 79, pipeline 15, formats 85 gruen (Shader-Crate unveraendert seit Runde 11).
Autotest performance: Log-Median 11,4 / 11,6 FPS, p95 102,9 / 111,8 ms, laengster 4,27 / 4,06 s (Runde 11: 11,8 / 12,0).
A/B (je Lauf, Log-Median): PORT_CBV 11,5 (nach Cache-Lauf), PORT_DESCRIPTORS+JOURNAL 12,0 / 11,5 / 11,9, foxhound-Rest 10,7, CARD_BUFFERS_MB=2048 11,9: kein Gewinn ueber dem Rauschen, alles aus.
Vorige: victory-r11.exe.

# Build-Info (Runde 11)

Commit (siehe Fork moritz-low-vram, Basis 63a6575a0), Build 2026-11-30 08:40, victory.exe SHA-256 82c1285d6708d9e8d1905d42a386337c73ddaee6d64d9146f519e8ddb9271c5f.
Runde 11: 150 upstream-PRs (alle sauber mergebaren ausser Linux/Proton/Wine und AMD/FSR), dazu #3063 #2246 #1853 #2785 von Hand eingearbeitet; heraus #3472 #2330 #1581 (Tests rot). Fork-Commits Runde 11a.
Tests: gpu 1.130, hle 494, loader 79, shader 574, pipeline 15 gruen.
Autotest performance (2 Laeufe): Log-Median 11,8 / 12,0 FPS, 10% 9,1 / 8,2, min 6,3 / 6,8, p95 103,4 / 103,1 ms, p99 116,6 / 118,0 ms, laengster 4,69 / 4,04 s (Runde 10: 10,3 / 10,0, p95 130 / 127 ms, laengster 3,10 / 2,48 s).
Preload: 101 statt 44 Shader. Vorige: victory-r10.exe.

# Build-Info (Runde 10)

Commit 9b773386 (Fork moritz-low-vram, Merge b1cd295eb), Build 2026-11-30 07:4x, victory.exe SHA-256 f29380b568306aebe249df276d46fc6cbc8009f99115b3ff80e23abf2acee43a.
Runde 10: upstream #3729 #3743 #3759 #2678 #3762 #3753 #3730 #3751 #3747 #3740 #2689; heraus #3760.
Tests: gpu 1.090, hle 463, loader 76, shader 563 gruen.
Autotest (2 Laeufe): Log-Median 10,3 / 10,0 FPS, 10% 8,3 / 8,1, min 4,8 / 6,0, laengster 3,10 / 2,48 s (Runde 9b: 11,9 / 10,2, 8,0 / 5,6, 5,3 / 2,9, 3,16 / 3,21 s).
Vorige: victory-r9b.exe (Runde 9 + Kartenpuffer frueh), victory-r9.exe, victory-r8.exe.

# Build-Info (Runde 9b)

Commit 878b2e22 (Fork moritz-low-vram), Build 2026-11-30 06:5x, victory.exe SHA-256 9c8495fb82df13e007267076d131ad754b85730d1c66f820aaee74875614d095.
Runde 9 plus eigener Fix 5585a6c9: Kartenseite der vorab gemachten 64-KiB-Buffer schon waehrend der Logos (VICTORY_BUFFERS_AHEAD_EARLY=0: aus).
Autotest (2 Laeufe): laengster Frame 3,16 / 3,21 s (vorher 4,66 / 4,41 s), Log-Median 11,9 / 10,2 FPS, p99 125,8 / 133,0 ms.
Runde 9 ohne Fix: victory-r9.exe.

# Build-Info (Runde 9)

Commit b5363dca (Fork moritz-low-vram, Merge bdddd3f09), Build 2026-11-30 06:3x, victory.exe SHA-256 32684aa07cf01f5fea11593381e1822b727786638b0a3cae4fe5f1c562cf6305.
Runde 9: upstream #3717 #3702 #3698 #3718 #3712 #3722 #2938 #3726, eigener Fix VICTORY_LIGHT_LOOP_LOCAL im Shader-Cache-Key.
Tests: gpu 1.086, hle 462, loader 76, shader 561 gruen.
Autotest (2 Laeufe): Log-Median 10,6 / 11,2 FPS, p95 116 / 115 ms, p99 139,5 / 133,1 ms (Runde 8: 10,9, 116,6, 141,1 ms).
Vorige Runden daneben: victory-r8.exe, victory-r7.exe, victory-r6.exe, victory-r5.exe.

# Build-Info (Runde 8)

Commit 4451edf6 (Fork moritz-low-vram, Merge 00a0aa62), Build 2026-11-30 05:3x, victory.exe SHA-256 ef6768ad12593b664ac9bff1b7da3c976b9db3a5d73aee6ef6e9366445a4c8cc.
Runde 8: upstream #3695 #3694 #3681 #2102 #3675 #3690 #3689 #3673 #3670 #3671 #3668.
Tests: gpu 1.082 gruen (0 rot, Flake behoben), hle 461, loader 76, shader 561 gruen.
Autotest: erster Start Treiber-Absturz im Menue (nvwgf2umx.dll, 0xc0000409), zweiter Start 06:01: Log-Median 10,9 FPS, 10% 6,8, min 4,0, p95 116,6 ms (Runde 7: 10,7 / 6,6 / 1,9 / 126,7 ms).
Falls der Absturz wiederkommt: victory-r7.exe liegt daneben. Autotest-Waechter: Absturz = Code 2 und ABSTURZ-Zeile in inputs
esults.txt.

# Build-Info (Runde 7)

Commit 52c083a4 (Fork moritz-low-vram, Merge 45d9e948), Build 2026-11-30 04:5x, victory.exe SHA-256 3521694c085cd887df9488fec1761d22fb5cab3ce6761b4b6838276db6b88ef4.
Runde 7: upstream #3603 #3607 #3596 #3592 #3612 #3584 #3657 #3618 #3630 #3634 #3574 #3649 #3588 #2689 #3458; heraus #3582 #3599.
Tests: victory-gpu lib 1.066 gruen (2 bekannte Flakes), hle 461, loader 77 (8/8 Laeufe), shader 558 gruen.
Autotest 05:04: Log-Median 10,7 FPS, 10% 6,6, min 1,9, p99 142,8 ms, laengster 4.251 ms (Runde 6: 10,3 / 7,5 / 0,9 / 140,6 ms / 4.942 ms).
Runde 6 liegt als victory-r6.exe daneben, Runde 5 als victory-r5.exe. Bilder: moritz-autotest.ps1 -Bilder (diagictory.exe, Schalter per --set).

# Build-Info (Runde 6)

Commit 4411a279 (Fork moritz-low-vram, Merge 5f872e04, Diagnose-Fix 8d2428be), Build 2026-11-30 03:5x, victory.exe SHA-256 d845e613f918615e360342837cd84d9ed159169913f71b74c08efa891677c1d9.
Runde 6: upstream #3551 #3043 #3389 #3553 #3126 #3533 #3065 #3073 #2804 #3523, Forks HQasper 945ff6e9c, rubenalkapov b0387a6fa 8af618372, seninhas a968a7b2e, eigene Fixes (shader_cache-Test, Diagnose-Build).
Tests: Workspace-Check sauber; victory-gpu lib 1.056 gruen, victory-hle lib 452 gruen, victory-shader lib 550 gruen, nichts rot.
Autotest 04:15: Log-Median 10,3 FPS, 10% 7,5, min 0,9, p99 140,6 ms, 4.464 Draws (Runde 5: 11,1 / 5,0 / 0,2 / 142,4 ms, 3.689 Draws).
Runde 5 liegt als victory-r5.exe daneben. Diagnose-Build fuer Bilder: diagictory.exe (moritz-autotest.ps1 -Bilder).

# Build-Info (Runde 5)

Commit 08d92246 (Fork moritz-low-vram, Merge 98ef7938), Build 2026-11-30 02:28, victory.exe SHA-256 962b03eb063c0f552e550c204c9cece76f01582da5907fb55dea09a26be6c08c.
Runde 5: Fork-Picks (JustOptimize, KingDariusStim, edge2labs, gabrielsouza250g, yassirboudir), upstream #3487 #3480 #3486 #3478 #2605 #2764 #3514 #3500, Teile von #3501 #3502 #3503 (RUNDE5-HANDOFF.md).
Tests: Workspace-Check sauber; victory-gpu lib 1.049 gruen, 2 rot (shader_cache bekannt, card_steps-Flake); victory-shader lib 547 gruen.
Neuer Uebersetzer: erster Start baut Shader neu (Preload). 4.1 liegt als victory-4.1.exe daneben.
Autotest: moritz-autotest.cmd (Aufnahme ab Spielstand-Schnappschuss, Sync von selbst), Ergebnisse in inputs\results.txt.
# Build-Info (Runde 4.1)

Commit siehe Fork moritz-low-vram (Handoff-Commit nach 54d3f957), Build 2026-11-30, victory.exe SHA-256 d0474073ed34b4d080965f6d588d40e2ec056f03cc2f920661de216aa88bc6cf.
Upstream main 41adb551 drin, ~120 PRs (MERGED-PRS.md). Tests: victory-gpu lib 1.029 gruen, 1 bekannt rot; victory-shader lib 544 gruen.
Start: moritz-start-performance.cmd (oder moritz-start-r5.cmd mit Testschaltern). Erster Start baut Shader neu (Preload).

# Build-Info (Runde 3.1)

Aktuell: Commit `892f5876` (Fork `main` und `moritz-low-vram`), Build 2026-11-29 23:1x, SHA-256 siehe `SHA256SUMS.txt`.
Runde 3: upstream main `716a0c99`, #3124, #3128 (Sampled Eviction an), #2493 (aber `VICTORY_SMALL_WHEN_FULL=0`: Absturz), Fix F (Eviction-Leerlauf 12 s).
Tests: `-p victory-gpu -p victory` 1.040 gruen, 2 rot (`shader_cache` bekannt, `cardmem` Flake); ganzer Lauf vor Fix F 2.217 gruen, 3 bekannte rot.
Autotest (`moritz-autotest.cmd`) 23:32: Boot, 12,6 FPS beim Fahren, Cutscene 20 FPS, Karte 6,4 von 6,8 GB.

Darunter: Stand Runde 2.

# Build-Info (Runde 2)

| | |
|---|---|
| Datum | 2026-11-29, 22:00 |
| Repo | `https://github.com/moritz-eckhard-nickel/VIctory-NVIDIA` |
| Branch | `moritz-low-vram`, auch `main` im Fork (beide `64fb918a`) |
| Commit | `b5642ada45682b5d2394b2f08536c00521c0f615` (sauberer Baum bis auf die Handoff-Doku, die danach als `64fb918a` kam) |
| Basis | upstream `main` `cec481f4`, eingemergt |
| Host | Windows 11 Pro 10.0.26200, nativ (kein Cross-Build) |
| Karte | NVIDIA GeForce RTX 2080 SUPER, 8 GB, Treiber 621.01 |
| Toolchain | rustup 1.29.3, rustc 1.98.1 (48a229cea 2026-09-01), Ziel `x86_64-pc-windows-msvc` |
| MSVC | VS Build Tools 2026 (18.3), MSVC 14.50.35717, Windows SDK 10.0.26100.0 |
| Befehl | `cargo build --release --locked -p victory` (1 min 21 s, 0 Fehler) |
| SHA-256 | `3c9461473c17b39184812fcdc4fcbe7fe122993c02f5f2f872de84c9f65b1c35`, siehe `SHA256SUMS.txt` |

`victory.exe --help` und `victory.exe play --help`: laufen (Exit 0).

Was drin ist: `MERGED-PRS.md` (Runde 1: 8 PRs, Fixes A bis D; Runde 2: 15 PRs, 4 Commits aus
#1944, Fix E).

## Tests

`cargo test --workspace --locked --no-fail-fast`, nativ, RTX 2080 SUPER als D3D12-Geraet:
**2211 gruen, 3 rot, 81 ignoriert**. Die drei BC7-Tests aus Runde 1 sind gruen (Fix D).

| Test | Ursache | Stand |
|---|---|---|
| `victory-shader` `emit::cost::tests::every_rewrite_has_a_switch_in_the_fingerprint` | alte Build-Skript-Ausgabe im Test-Ordner (`target\debug`), nicht im Code | nach `cargo clean -p victory-shader` gruen |
| `victory-gpu` `shader_cache::tests::every_switch_of_the_translator_is_in_the_key` | Key-Liste nennt `VICTORY_SCALAR_SPLITS`, das der Translator nicht mehr liest | rot wie auf upstream `main` |
| `xtask` `policy::tests::repository_passes_policy` | `frame_users.rs`, 2022 Hex-Ziffern | rot wie auf upstream `main` |

Clippy (`--workspace --all-targets --locked`): Exit 0, alle Warnungen stehen schon in upstream
`main`.

## Nicht getestet

Spieltest von Runde 2 steht aus. Vergleich mit Runde 1 (performance, 21:25): Frame-Median
240 bis 340 ms (3 bis 4 FPS), Karte in 113 von 146 Messungen ueber Budget, 251 Pipelines mit
E_OUTOFMEMORY abgelehnt (`retried=0`), Memory Guard 12-mal verschoben.

## Start

- `moritz-start-performance.cmd` (Doppelklick, zuerst probieren): Series S, DLSS Performance,
  keine Frame Generation, Maus und Tastatur, `VICTORY_SCREEN_WAIT_MS=0`.
- `moritz-start-stable.cmd`: Series S, DLSS aus, keine Frame Generation, Maus und Tastatur.
- `moritz-start-framegen.cmd`: wie performance, dazu DLSS Frame Generation 2x ueber den MFG
  Unlocker. Verdoppelt nur die gezeigten Bilder, unter etwa 30 echten FPS ruckelt es, und es
  kostet 1,5 bis 2 GB Grafikspeicher. Erst probieren, wenn performance mindestens 30 FPS hat.
- Jeweils auch als `.ps1`: `powershell -NoProfile -ExecutionPolicy Bypass -File .\moritz-start-performance.ps1`.
- Weitere Schalter anhaengen, z. B. `moritz-start-performance.cmd --set VICTORY_RESIDENCY_PRIORITY=0`
  (Liste in `MERGED-PRS.md`). `-Preload` baut die Shader auf jeden Fall vorher, `-NoPreload` nie.
- Gespeicherte F1-Werte gewinnen gegen die Flags (`play.rs`, `settings`). Die Skripte nehmen
  deshalb vor jedem Start `VICTORY_MENU_CONSOLE`, `_DLSS`, `_S_RES` und `_FRAMEGEN` (framegen
  auch `_FG_TYPE`) aus `%LOCALAPPDATA%\victory\victory-settings.txt` und legen vorher eine
  Sicherung `victory-settings-moritz-<Zeit>.bak` daneben. Alle anderen Zeilen bleiben.
- Beim ersten Start pro Build und Profil wird `--preload` angehaengt (Marke unter
  `%LOCALAPPDATA%\victory\moritz-preloaded`). Neuer Build heisst: der erste Start baut die
  Shader wieder vorher, das dauert.
- Saves, Caches, Settings, Logs und NVIDIAs DLSS-Dateien liegen unter `%LOCALAPPDATA%\victory`.
  Logs: `%LOCALAPPDATA%\victory\logs`.
- `victory.exe` und die Skripte liegen auch in `E:\gta6\gta6` (gleiche Hashes).
