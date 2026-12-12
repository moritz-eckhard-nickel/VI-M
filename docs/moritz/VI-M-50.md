# VI-M 50 (12.12.2026)

Basis: VI-M 49 (`up49`, 70d018e19). Zweig `up50` im Worktree VI-M-18.

Ziel (Moritz): wieder ganz auf larp-Stand, alles Neue aus den Forks, 1680x1050 immer, und nichts Wackliges.

## Was drin ist

- **larp main komplett** bis 85c5af108 (327 Commits, darunter die Linux-Linie v1.3.1): VI-M ist 0 Commits hinter
  larp. github.com/larpcity/larp und git.larpcity.xyz/larpcity/larp haben denselben Stand.
  **Cache PARTIAL: der erste Start baut Shader neu.**
  - Behalten von VI-M: Stufen der Pipeline-Arbeiter (statt larps `boost_maker`), Frame-Latenz-Deckel,
    Mesh-LocalSize, eigene dstorage-Arbeiter, Q/E, Zoom.
  - Von larp nachgeholt, was VI-M 46 ausgelassen hatte: Root-Signaturen und `ID3D12Device2` nur einmal (#2007,
    Dr.Jumbled).
- **1680x1050 immer**: ein 16:10-Monitor bekommt seine eigene Groesse, wenn die Datei eine groessere nennt. Dazu setzt
  `launch.ps1` sie fuer jede Exe, die sie kennt. Moritz hat auch seine `settings.ini` umstellen lassen. Andere Groesse:
  `VIM_LARP_RESOLUTION` im Starter.
- **Listen-Arbeiter**: geweckt ab 64 Befehlen statt bei jedem (`LARP_DEFER_BATCH`), Prioritaet ueber normal
  (`LARP_DEFER_PRIORITY`, nach larp #6004, yahiake).
- **Raytracing**: statische Strukturen mit `PREFER_FAST_TRACE` (larp #5498, larp-local; aus mit
  `LARP_RT_FAST_TRACE_STATIC=0`; war als 29exp2.1 sauber), geteilte Puffer nur einmal gehalten (#6124, Logan).
- **Streaming**: reine zlib-Daten bleiben entpackt im Ladecache (#3629, byburak3525, Altroo; der Cache fuellt sich
  einmal neu), ein voller Textur-Heap sagt sofort nein (#3700, Pop993), Geometrie-Kopien ohne Kernel-Aufruf (Idee
  larpneo aa60a1f).
- **Stabilitaet**: Views freigegebener Texturen gehen sofort (nach #4831, ZorionTen). Das Original konnte sich mit
  `take_kept` gegenseitig sperren (VIEWS und Eintrag in umgekehrter Reihenfolge), hier eigene Fassung. Ein Fence-Warten
  macht kein D3D12-Geraet (#6123, Logan).
- Zaehler je Draw nur im Diagnose-Bau (#5018, stpwin).

## Bewusst nicht drin

- git.larpcity.xyz #5408 (SnakeD): nimmt die Sperren der Listen weg, die unsere Arbeiter brauchen.
- #4557 (Codex): richtig, kostet aber CPU bei jedem Schreibzugriff. #1229 (talfour): Risiko falscher Texturen.
- #4769 (Tevan Carrell): Konflikt mit unserem Upload-Code, kleiner Gewinn. #4239 (libdeflate): nach #3629 kaum noch noetig.
- #5707 (`LARP_HEAP_DIRECT`), FOLD_SENDS (DarlingLucia), #3326: nur als eigener Exp.

## Pruefung

- Tests: larp-core 78, larp-formats 95, larp-game 114, larp-shader 314, larp-loader 106, larp-hle 613, larp 215,
  alle gruen. larp-gpu 1089 gruen, 1 rot: der bekannte Wackeltest `heaps::trim_tests::trim_empty_is_safe_on_empty_pools`
  (allein gruen, im vollen Lauf schon in VI-M 49 rot).
- Clippy mit und ohne `--all-features`: laeuft durch, nur Stil-Hinweise, keiner in den neuen Stuecken dieser Version.
  Mit `-D warnings` bricht larps eigener Code ab (larp-formats, larp-shader); nicht angefasst, weil
  jede Aenderung an larp-shader den Shader-Cache leert.
- fps dieser Version: **nicht gemessen**, Moritz spielt selbst. Die Zahlen der PR-Autoren gelten fuer deren PCs.

## Credits

larp / LarpCity und alle dort, yahiake, Psy4Jok3r, larp-local, Pop993, Logan, stpwin, byburak3525, Altroo, ZorionTen,
Dr.Jumbled, larpneo, Praisser (DarlingLucia), niansi12580 (kestrel-next), skuza-oss (vodka), Szabolcs05 (Revive),
DelusionalWizard (Delusion), bymsec (victory-rx580).

# VI-M 50.1 (12.12.2026)

VI-M 50 selbst kam nicht in den Spielordner, gespielt wird 50.1.

- **Oberflaeche bei 1680x1050**: larp legt die 16:9-Oberflaeche auf 16:10 nach der Hoehe an und schneidet links und
  rechts je etwa 93 Pixel ab (Startbild "PLAYE", HUD-Raender). Jetzt passt sie in die Breite
  (`crates/larp-gpu/src/planes.rs`), ihre erste und letzte Zeile gehen in die 52 Pixel darueber und darunter weiter.
  `interface_area` (Mauszeiger auf der Karte) rechnete schon so. Gilt auch fuer 1920x1200.
- **Ersatz-Shader**: `bin\shader-replace` war seit dem 08.12. nie ersetzt worden, weil Versionen nur als Exe kamen. Es
  fehlten larps Aenderungen seitdem (seit 49 allein: Wasser-Kacheln 235cae5c0, Schatten-Kaskaden 69b17a98a,
  Lichtstrahlen 1a4d2dc53, #1119). Jede Version bringt jetzt ihren Ordner
  `bin\shader-replace.<version>` mit, `launch.ps1` waehlt ihn passend zur Exe. Ein frischer Satz liegt nach dem Bau in
  `<Worktree>\target\shader-replace` (nicht in `VI-M\target`).

## Was beim Spielen von 50.1 herauskam (12.12., Moritz von Hand)

- **04:35 Absturz im NVIDIA-Treiber**, 45 Sekunden nach dem Laden der Welt: `nvwgf2umx.dll+0x460b97`, aufgerufen von
  `SetPipelineState` (`draw.rs:4219`) auf einem Listen-Arbeiter. Das ist Absturz B aus `VIM49-ABSTURZ.md`. Die Schutz-Teile
  aus VI-M 49 verhindern ihn also nicht, auch `DATA_VOLATILE` auf NVIDIA nicht.
- Das Minidump zeigt zum ersten Mal alle Threads: **alle 6 "D3D Background Threads" uebersetzten gerade** (5 im
  Compiler `nvgpucomp64.dll`, einer im Treiber selbst).
- 04:36 bis 04:54: 17 Minuten, 6 Sterne, Airbase und Stadt, ohne Absturz, von Moritz beendet.

Median-fps ohne Frame-Gen nach Draws. 49 rechnete 1920x1080, 50.1 rechnet 1680x1050 (15 % weniger Pixel), und die
Szenen waren verschieden. Es ist also kein reiner Vergleich der Versionen.

| Draws | 49 (zwei Laeufe) | 50.1 |
|---|---|---|
| 2000-3000 | 26,9 / 27,5 | 26,9 |
| 5000-6000 | 21,7 / 18,5 | 22,2 |
| 7000-9000 | 18,5 / 15,2 | 17,9 |
| ueber 9000 | 15,5 / 14,2 | 16,3 |

Airbase: 2.500 bis 3.200 Draws, 27 bis 28 fps im Minutenmittel, oft am Deckel von 30. Stadt: bis 10.000 Draws, 16 bis
18 fps, Karte 95 bis 99 %. Auffaellig sind die letzten 2 Minuten: nur 6.700 Draws, trotzdem 15 bis 16 fps bei 99 % Karte.

# VI-M 50.2 (12.12.2026)

- **Absturz-Schutz**: auf NVIDIA unter Windows sind die Hintergrund-Compiler des Treibers jetzt von selbst aus
  (`background_mode`, `host.rs`). Braucht den Windows-Entwicklermodus, der ist auf dem PC an.
  Wieder an: `set VIM_LARP_D3D12_BACKGROUND=on` im Starter.
- Dass die Abstuerze daher kommen, ist wahrscheinlich, aber **nicht bewiesen**. Bewiesen ist es erst nach vielen
  Stunden ohne Absturz.
- Preis: in VI-M 17 kostete der Schalter etwa 3 ms im Median. In 50.2 nicht gemessen.
- Der Schalter entwertet die Pipeline-Liste nicht mehr (`manifest.rs`), Hin- und Herwechseln kostet also keine Wartezeit.
  Cache: NONE. Nur die uebliche Vorbereitung der Pipelines beim ersten Start einer neuen Exe.

Geprueft: alle Tests auf genau diesem Stand gruen, dazu ein neuer fuer den Schalter. Nur der bekannte Wackeltest
`trim_empty_is_safe_on_empty_pools` war im vollen Lauf rot und allein gruen. Clippy laeuft durch, nur Stil-Hinweise.
**Noch nicht geprueft: ein echter Start.** Moritz spielte etwas anderes, darum lief kein larp.
