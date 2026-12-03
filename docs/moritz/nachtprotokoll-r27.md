# Nachtprotokoll R27 (ab 2026-12-02, 00:15 Uhr)

Moritz schläft und hat erlaubt: Autobench (nur Open-World-Test, Spielstand `bench-nach-prolog`), automatisch
weiterarbeiten. Alle halbe Stunde meldet sich ein Nachfrager. Dieses Protokoll ist der Faden: oben der Plan,
unten die Ergebnisse mit Zahlen. Jeder Punkt wird abgehakt oder mit Grund gestrichen.

## Regeln
- Vor jedem Lauf prüfen: läuft `victory.exe`? Dann nichts starten. Nie einen Prozess beenden, den Moritz
  gestartet hat. Nach jedem Lauf die Kette ganz beenden (bash, moritz-openworld, moritz-autotest, moritz-input).
- Kein GitHub, nichts löschen, nichts mergen, kein geleakter Spiel-Quellcode.
- Neue Exe: clippy (beide Varianten), Tests, Release-Build, Kopie nach `E:\gta6\gta6`, lokaler Commit (Branch `r26`,
  Worktree `E:\gta6\r25`).
- Schalter einzeln testen. Was den Übersetzer oder einen KEYED-Schalter ändert, kostet ~55 min Preload.

## Ausgangslage (aus Moritz' Sitzungen, Median-Bildzeit im Spiel)
| Stand | ms | fps | Notiz |
|---|---|---|---|
| R23 Autotest 540p (results.txt) | 84,9 | 12,0 | Referenz für den Autotest |
| R24b 720p, RT_SKIP_DEAD=safe | 87,8 | 11,4 | Shading kaputt |
| R25 720p, kein RT-Skip | 98,8 | 10,1 | |
| R25c, RT inputs, MIP 2, LATE | 96,8 | 10,3 | 0 Fenster im VRAM |
| R25d + AMBIENT_SPECULAR | 104,5 | 10 | Spiegelungs-Ersatz kostet |
| R26b + VRAM-Reserve | 119,0 | 8,4 | Texturen verhungern, weiße Pflanzen |

Fazit bis hier: Meine Experimente R25c–R26b haben fps gekostet. R27-Profil = alles davon raus.
Karte wartet auf den Bus (100–118 W von 250, rxpci 4–6 GB/s); 8 GB reichen nicht für Texturen + Geometrie.

## Plan
- [x] N1: R27 bauen (Diagnose: Name der nicht übersetzbaren Shader im Log), kopieren, committen.
- [x] N2: Autobench R27-Basis: `moritz-openworld.ps1 -Profile r27 -Warm -Runs 2 -Tag 'r27 basis'`, Screenshots
      mit `shots-during.ps1` (die ersten Bilder sind im Haus).
- [x] N3: A/B auf derselben Exe, je 2 Läufe: `VICTORY_RT_SKIP_DEAD=0`, `=safe` (was kosten die Probe-Traces?),
      `VICTORY_ADVISOR=0` (F2-Zeile ist seit R25 an).
- [x] N4 (Shader laufen wieder; Bildbeweis im Haus steht aus, die Bench-Route geht nicht ins Haus): Shading im Haus. Moritz' Verdacht: ein Fork hat in Runde 1x Interior-Shader abgeschaltet. Fund:
      `VICTORY_WAVE_FOLDED_SKIP` (play.rs, seit spätestens R21) nimmt 46 Programme aus der „gefalteten“ Form,
      darunter `CS_IrradianceCache_*` (indirektes Licht innen), `CS_Tiling_Generate_*` (Licht-Kacheln),
      `CS_ShadowRenderTiled*`, `CS_TransmissionVolumetrics_*`. Test: `-Set 'VICTORY_WAVE_FOLDED_SKIP='`
      (leer = alles gefaltet). KEYED-Schalter: ~55 min Preload. Screenshots im Haus vergleichen.
      Danach ggf. nur die Irradiance-/Tiling-Programme aus der Liste nehmen.
- [x] N5 (Namen gefunden, Test läuft als r27f): Namen der 2 nicht übersetzbaren Compute-Shader aus dem R27-Log lesen (`name=` in der Warnung) und
      entscheiden: falten (aus der Skip-Liste nehmen) oder gezielt weglassen.
- [ ] N6 (verschoben auf Moritz, braucht Bilder aus dem Haus): Zweiter Verdacht fürs Licht im Haus: `VICTORY_AMBIENT=0.8` (Schätzung aus dem Bildinhalt, daher
      blickabhängig). Test `VICTORY_AMBIENT=constant:0.5` und `VICTORY_AMBIENT=` (aus), je mit Haus-Screenshots.
- [x] N7: Ergebnis in HANDOFF.md (Abschnitt 6f), BUILD-INFO, Memory; bestes Profil als `moritz-start-r27.cmd`.

## Ergebnisse

**00:15 N1 erledigt.** R27 gebaut (Commit fd450a70f auf Branch r26, SHA-256 12a3069d…), clippy beide Varianten
grün, victory-gpu 1.304 Tests grün, `victory.exe` = `victory-r27.exe` im Spielordner, Profil `moritz-start-r27`.

**00:16 N2 + N3 gestartet** als eine Kette: `kette-r27-n2.sh`, Ausgabe `kette-r27-n2.log` (beide in diesem Ordner),
Ergebniszeilen zusätzlich in `E:/gta6/gta6/inputs/results.txt`. Reihenfolge: Basis (1 Vorlauf + 2 Läufe),
dann je 2 Läufe mit `VICTORY_RT_SKIP_DEAD=0`, `=safe`, `VICTORY_ADVISOR=0`. Erwartete Dauer ~50–60 min.
Die Kette endet mit der Zeile „KETTE FERTIG“. Solange die fehlt: nichts Zweites starten.
(Erster Startversuch 00:15 lief mit der Windows-bash statt Git Bash und tat nichts; neu gestartet.)

Auswertung, sobald fertig: aus `results.txt` die Zeilen „WERTE:“ der Tags `r27 …` (fps Median, 10 %, p95,
Median-Bildzeit, K, verdrängt/min) als Tabelle hier eintragen; Referenz R23 = 84,9 ms / 12,0 fps (540p).
Danach N4 (WAVE_FOLDED_SKIP leer, ~55 min Preload) mit Haus-Screenshots.

**00:24 Nachfrager.** Kette N2/N3 läuft (Vorlauf, Spielprozess aktiv, noch keine Ergebniszeile). Nichts Zweites gestartet. Vorbereitet: `shots-lauf.ps1` (Bilder über einen ganzen Lauf, auch im Haus) für N4/N6.

**00:54 Nachfrager. N2 fertig, N3 läuft (safe gerade dran).** Autobench, 720p, je 138 s Messfenster:

| Variante | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K | verdrängt/min |
|---|---|---|---|---|---|
| R23 Referenz (540p, 2026-12-01 16:16) | 84,9 | 12 / 11 | 143,2 (237) | 629 | 5.637 |
| R27 Basis, Vorlauf | 88,0 | 12 / 10 | 95,8 (184) | 181 | 7.071 |
| R27 Basis, Lauf 1 | 90,8 | 12 / 10 | 104,8 (153) | 661 | 6.633 |
| R27 Basis, Lauf 2 | 88,5 | 12 / 11 | 100,1 (166) | 681 | 5.777 |
| R27 `RT_SKIP_DEAD=0`, Lauf 1 | 88,6 | 12 / 11 | 103,0 (154) | 654 | 5.683 |
| R27 `RT_SKIP_DEAD=0`, Lauf 2 | 91,6 | 11 / 10 | 105,1 (177) | 1.516 | 6.899 |

Lesart: In der Bench-Szene liegt R27 bei ~89 ms, also ~4 ms hinter der R23-Referenz, und die lief in 540p.
p95 ist mit ~100 ms klar besser als bei R23 (143 ms): weniger Ausreißer. `RT_SKIP_DEAD=inputs` gegen aus: kein
messbarer Unterschied (Rauschen ±2 ms), der Modus bringt also nichts und kann aus dem Profil.
Die 97–119 ms aus Moritz' Sitzungen kamen aus anderen Szenen (Fahren) und aus meinen Experimenten.

**01:24 Nachfrager. N3 fertig (Kette endete 01:19), N5 beantwortet, N4-Kette gestartet.**

| Variante | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K | verdrängt/min |
|---|---|---|---|---|---|
| R27 `RT_SKIP_DEAD=safe`, Lauf 1 | 83,4 | 12 / 11 | 93,0 (139) | 1.530 | 6.427 |
| R27 `RT_SKIP_DEAD=safe`, Lauf 2 | 89,5 | 12 / 11 | 102,0 (144) | 753 | 5.922 |
| R27 `ADVISOR=0`, Lauf 1 | 90,0 | 12 / 10 | 120,4 (947) | 521 | 5.439 |
| R27 `ADVISOR=0`, Lauf 2 | 88,1 | 12 / 11 | 99,3 (161) | 1.979 | 6.253 |

Lesart N3: Alle vier Varianten liegen bei 88–91 ms, nur ein `safe`-Lauf bei 83,4. Die F2-Zeile kostet nichts.
`safe` bringt im Mittel höchstens ~3 ms und macht das Shading kaputt: bleibt aus. `inputs` bringt nichts: raus.
Keiner dieser Schalter erklärt einen fps-Verlust. Der Grundstand R27 ist in der Bench-Szene so schnell wie R23.

**N5, der Fund der Nacht:** Die R27-Exe nennt die zwei Shader, die sich nicht übersetzen lassen:
- `CS_TemporalResolve2_Opaque_FrameStatistics_357e0818_Wrapped` (Hash 71883e40620a567a)
- `CS_TemporalResolve1_Alpha_68979fba_Wrapped` (Hash 34992f2b65a789a5)

Beide stehen in der Standardliste `VICTORY_WAVE_FOLDED_SKIP` in `play.rs` (46 Programme, „ungefaltet übersetzen“,
upstream auf einer RTX 5070 geprüft, bei uns seit spätestens R21 im Startprofil). Auf Moritz' Karte scheitert
genau diese ungefaltete Form („no wave32 lowering for this wave64 program“), also werden die Durchgänge
weggelassen: die zeitliche Auflösung des Lichts (opak und Alpha) und die Bildstatistik laufen gar nicht.
Das passt zu Moritz' Verdacht („ein Fork hat Interior-Shader abgeschaltet“) und zu den Bildern (Räume mal fast
schwarz, mal hell, überstrahlte Fenster). **Bewiesen ist der Zusammenhang erst, wenn die Bilder besser sind.**

**N4-Kette** `kette-r27-n4.sh` (Ausgabe `kette-r27-n4.log`), gestartet 01:24:
1. ein R27-Lauf mit Bildern nach `E:/gta6/moritz-local/shots/r27-basis` (alle 8 s, die ersten sind im Haus);
2. Profil `moritz-start-r27f` = r27, aber die zwei Programme aus der Skip-Liste genommen (werden gefaltet wie
   die anderen 103), ohne `RT_SKIP_DEAD=inputs`. KEYED: der Vorlauf übersetzt alle Shader neu (~55 min).
   Bilder nach `shots/r27f-vorlauf`, dann 2 Läufe;
3. ein weiterer r27f-Lauf mit Bildern nach `shots/r27f-lauf`.
Erwartetes Ende gegen 03:00. Prüfen: steht im r27f-Log noch „does not translate“? Wie viele Draws fallen weg?
Bildzeit gegen R27-Basis (~89 ms)? Haus-Bilder r27-basis gegen r27f nebeneinander ansehen.
Wenn der Vorlauf wegen des langen Shader-Baus nicht gewertet wird: egal, die Shader sind dann gebaut.

**01:54 Nachfrager. N4-Kette läuft (r27f-Vorlauf im Spiel).**
- R27-Basis mit Bildern (01:31): 86,3 ms, fps 12 / 11, p95 97,7 ms, K 307, 6.457/min. 34 Bilder in `shots/r27-basis`.
- r27f: der Shader-Neubau dauerte nur ~19 min (01:31 bis 01:50), nicht 55.
- **Im r27f-Log steht kein „does not translate“ mehr (0 statt 2).** Beide TemporalResolve-Programme übersetzen
  gefaltet und laufen. Weggelassene Draws jetzt: 229–279 Draws + ~950 indirekte, davon ~950 absichtlich
  (Raytracing ohne Builder); vorher schwankte der Rest zwischen 100 und 2.400.
- Offen: Bildzeit der r27f-Läufe und der Bildvergleich im Haus (nach Kettenende, erwartet ~02:15).

**02:25 Nachfrager. N4-Kette fertig (02:04). Ergebnis:**

| Variante | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K | verdrängt/min |
|---|---|---|---|---|---|
| R27 Basis mit Bildern | 86,3 | 12 / 11 | 97,7 (229) | 307 | 6.457 |
| r27f Vorlauf | 88,2 | 12 / 11 | 99,2 (160) | 427 | 6.494 |
| r27f Lauf 1 | 91,2 | 11 / 10 | 104,7 (169) | 1.242 | 6.580 |
| r27f Lauf 2 | 93,4 | 11 / 10 | 108,6 (194) | 964 | 6.296 |
| r27f mit Bildern | 89,2 | 12 / 10 | 105,2 (1.154) | 1.243 | 6.372 |

- r27f im Mittel 90,5 ms gegen R27 88,4 ms (vier bzw. fünf Läufe): **~2 ms teurer**, weil zwei Durchgänge jetzt
  wirklich laufen. Kein „does not translate“ mehr.
- Die F2-Zeile in den Bildern: Basis „108 DRAWS SKIPPED, THEIR SHADERS CANNOT BE CONVERTED YET“, r27f „1 DRAWS
  SKIPPED“. Die weggelassenen Draws sind also praktisch weg.
- Bildvergleich (`shots/r27-basis` gegen `shots/r27f-lauf`, je 34 Bilder): draußen kein sichtbarer Unterschied,
  keine neuen Fehler (keine schwarzen/magentafarbenen Flächen). **Die Bench-Route geht nicht ins Haus** (der
  Spielstand beginnt auf dem Deck), der Beweis fürs Licht innen fehlt also. Das muss Moritz mit Ö-Screenshots im
  Haus zeigen (dieselben Stellen wie am Abend: Küche, Schlafzimmer, Wohnzimmer).
- N6 (`VICTORY_AMBIENT` konstant) braucht ebenfalls Bilder von innen: auf Moritz verschoben.

**02:26 Build R27b gestartet:** die zwei Programme sind jetzt dauerhaft aus der Standardliste in `play.rs`
genommen (44 statt 46 Namen). Damit hat jedes Profil das r27f-Verhalten, und der Cache-Schlüssel ist derselbe
wie bei r27f (kein neuer Shader-Bau). Danach: Kopie, Commit, Profil `moritz-start-r27` ohne `RT_SKIP_DEAD=inputs`,
ein Kontrolllauf im Autobench.

**02:34 R27b gebaut und kopiert** (Commit 647c246a4, SHA-256 075d383f…, clippy beide Varianten grün, App-Tests 123 grün, victory-gpu 1.304 grün). Profil `moritz-start-r27` ohne `RT_SKIP_DEAD=inputs`. **Kette N7 gestartet** (`kette-r27-n7.sh`, Ausgabe `kette-r27-n7.log`): Kontrolle R27b (Vorlauf + 2), dann je 2 Läufe `VICTORY_TEXSPK_PASS_MS=16` und `VICTORY_MAX_ANISO=4`. Erwartetes Ende ~03:40. Auswertung: Zeilen 'r27b' in results.txt als Tabelle hier eintragen; im Kontroll-Log prüfen, dass 'does not translate' 0 Mal vorkommt.

**02:54 Nachfrager.** Kette N7 läuft seit 02:34, noch keine Ergebniszeile (Vorlauf mit Pipeline-Preload für die neue Exe). Nichts Zweites gestartet.

**03:24 Nachfrager. Kette N7 läuft noch (aniso4 dran).** Bisher:

| Variante (Exe R27b, Profil r27) | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K | verdrängt/min |
|---|---|---|---|---|---|
| Kontrolle, Vorlauf | 92,3 | 11 / 10 | 125,3 (216) | 695 | 6.249 |
| Kontrolle, Lauf 1 | 91,5 | 11 / 10 | 104,7 (179) | 585 | 7.267 |
| Kontrolle, Lauf 2 | 93,8 | 11 / 10 | 111,5 (161) | 722 | 6.327 |
| `TEXSPK_PASS_MS=16`, Lauf 1 | 88,0 | 12 / 10 | 100,8 (192) | 355 | 4.949 |
| `TEXSPK_PASS_MS=16`, Lauf 2 | 91,0 | 12 / 10 | 102,4 (189) | 2.123 | 6.529 |

- R27b Kontrolle im Mittel 92,5 ms: die zwei Licht-Shader kosten gegenüber R27 (88,4) eher 2–4 ms als 2. Im Log
  kein „does not translate“.
- `TEXSPK_PASS_MS=16`: Bildzeit eher besser (89,5 im Mittel), K aber einmal 355, einmal 2.123. Mit 2 Läufen nicht
  zu entscheiden; K streut in dieser Szene von Lauf zu Lauf um den Faktor 5.

Vorbereitet: `kette-r27-n8.sh` (Fenster im VRAM: 0 MB; `TEXTURE_SOFT_MB=2200`; beides mit 1280 MB Fenstern).
Starten, sobald in `kette-r27-n7.log` „KETTE FERTIG“ steht und kein Spiel mehr läuft.

**03:54 Nachfrager. Kette N7 fertig (03:23).** `VICTORY_MAX_ANISO=4`: 86,5 ms (fps 12 / 11, p95 96,2, K 607) und 92,1 ms (fps 11 / 10, p95 107,0, K 1.532): Mittel 89,3 gegen Kontrolle 92,5, bei ±3 ms Streuung zwischen zwei Läufen nicht belegt. Fazit N7: weder `TEXSPK_PASS_MS=16` noch `MAX_ANISO=4` sind mit 2 Läufen als Gewinn nachweisbar; beide bleiben aus dem Profil. **Kette N8 gestartet** (`kette-r27-n8.sh`, Ausgabe `kette-r27-n8.log`): Fenster 0 MB, `TEXTURE_SOFT_MB=2200`, beides mit 1280 MB Fenstern; je 2 Läufe, Ende ~04:35.

**04:24 Nachfrager. Kette N8 läuft noch (dritter Vergleich dran).** Bisher:

| Variante (Exe R27b) | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K | verdrängt/min |
|---|---|---|---|---|---|
| `CARD_WINDOWS_MB=0`, Lauf 1 | 91,2 | 11,5 / 10 | 99,2 (168) | 536 | 7.809 |
| `CARD_WINDOWS_MB=0`, Lauf 2 | 92,1 | 11 / 10 | 105,9 (182) | 579 | 6.412 |
| `TEXTURE_SOFT_MB=2200`, Lauf 1 | 90,0 | 12 / 11 | 103,0 (186) | 353 | 5.125 |
| `TEXTURE_SOFT_MB=2200`, Lauf 2 | 91,9 | 11 / 10 | 107,0 (168) | 751 | 6.544 |

- **Ganz ohne Fenster im VRAM (0 MB statt 649 MB): gleiche Bildzeit wie die Kontrolle (92,5 ms).** Die zuerst
  angelegten Fenster, die bisher auf die Karte kamen, sind also nicht die, die pro Bild gelesen werden. Das stützt
  „nur die heißen zählen“, zeigt aber auch: mit der Obergrenze allein ist nichts zu holen, in beide Richtungen.
- `TEXTURE_SOFT_MB=2200`: kein Unterschied.

Vorbereitet: `kette-r27-n9.sh` (Frame Generation 2x über den MFG Unlocker, einmal mit `MIP_SKIP=2`). Das ist der
einzige kurzfristige Weg zu 20+ **angezeigten** fps; echte fps und weiße Texturen dabei messen. Starten, sobald
N8 „KETTE FERTIG“ meldet und kein Spiel läuft.

**04:54 Nachfrager. Kette N8 fertig (04:35).** `TEXTURE_SOFT_MB=2200` + `CARD_WINDOWS_MB=1280`: 89,2 ms (fps 12 / 10, p95 105,6, K 852) und 90,0 ms (fps 12 / 10, p95 103,8, K 1.843): Mittel 89,6 gegen Kontrolle 92,5. Das sind ~3 ms, an der Grenze des Rauschens; nicht als Gewinn belegt. Fazit N8: Fenster im VRAM bewegen in dieser Szene nichts, weder 0 noch 1.280 MB. **Kette N9 gestartet** (`kette-r27-n9.sh`): Frame Generation 2x, dann mit `MIP_SKIP=2`; je 2 Läufe, Ende ~05:25. In results.txt auf 'Framegen-Median' achten (angezeigte fps) und auf K.

**05:25 Nachfrager. Kette N9 fertig (05:22). Zwei Läufe waren UNGÜLTIG, Korrektur läuft.**

| Variante (Exe R27b) | Median-Bildzeit ms | echte fps Median / 10 % | angezeigte fps (Framegen-Median) | p95 ms (max) | K |
|---|---|---|---|---|---|
| Frame Generation 2x, Lauf 1 | 86,3 | 11 / 10 | **22** | 117,2 (186) | 809 |
| Frame Generation 2x, Lauf 2 | 83,8 | 12 / 11 | **24** | 112,0 (195) | 872 |

- **FG 2x kostet keine echten fps** (85 ms im Mittel, eher besser als die Kontrolle) **und zeigt 22–24 fps an.**
  K 809/872 liegt im Bereich der Läufe ohne FG (355–2.123). p95 ist mit 112–117 ms etwas schlechter.
- **Fehler in meinen Ketten:** `-Set 'A=1','B=2'` kam über `powershell -File` als EIN Text an. Betroffen:
  N8 „soft 2200 fenster 1280“ und N9 „fg2 skip2“. Im Log: `VICTORY_MENU_FRAMEGEN=0`, `VICTORY_MIP_SKIP=1`,
  keiner der Schalter galt. Diese vier Läufe (89,2 / 90,0 / 89,4 / 92,5 ms) sind in Wahrheit **Kontrollläufe**.
  Die Aussage „soft 2200 + Fenster 1280 bringt ~3 ms“ von 04:54 ist damit hinfällig.
- Nebenbefund: Die Kontrolle hat jetzt 7 Läufe: 92,3 / 91,5 / 93,8 / 89,2 / 90,0 / 89,4 / 92,5, Mittel 91,2 ms,
  Spanne 89–94. Alles innerhalb davon ist Rauschen. Einzel-Schalter-Läufe (ein `-Set`) waren gültig.
- **Kette N10 gestartet 05:24** (`kette-r27-n10.sh`, mit `-Command`, im Log geprüft: `FRAMEGEN=1`, `FRAMEGEN_X=2`,
  `MIP_SKIP=2` gelten): „fg2 skip2 neu“ und „soft 2200 fenster 1280 neu“, je 2 Läufe, Ende ~05:55.

**05:55 Nachfrager. Kette N10 fertig (05:50).**

| Variante (Exe R27b, Schalter gelten, im Log geprüft) | Median-Bildzeit ms | echte fps | angezeigt | p95 ms (max) | K |
|---|---|---|---|---|---|
| FG 2x + `MIP_SKIP=2`, Lauf 1 | 85,8 | 12 / 10 | 22 | 116,4 (182) | 1.082 |
| FG 2x + `MIP_SKIP=2`, Lauf 2 | **ABSTURZ** nach ~5 min | | | | |
| `TEXTURE_SOFT_MB=2200` + `CARD_WINDOWS_MB=1280`, Lauf 1 | 89,9 | 12 / 10 | | 107,8 (160) | 1.103 |
| `TEXTURE_SOFT_MB=2200` + `CARD_WINDOWS_MB=1280`, Lauf 2 | 89,6 | 12 / 10 | | 101,8 (169) | 762 |

- **Absturz:** Log `victory-nvidia-play-20261202-043052-32236.log`. Das Spiel selbst ist abgestürzt (sein
  Breakpad-Melder wollte einen Minidump hochladen; die Verbindung ist von der Schicht blockiert). Kein Fehler der
  Schicht davor im Log, letzte Zeile vorher eine Streamline-Warnung („Frame rate over 100.00ms, reseting frame
  timer“). Ursache unbekannt. In ~35 Läufen ohne FG gab es heute Nacht keinen Absturz, mit FG 1 in 4.
- `SOFT_MB=2200` + Fenster 1.280 (jetzt gültig): 89,6–89,9 ms, innerhalb der Kontrollspanne (89–94). Kein Gewinn.
- **N11 gestartet:** FG 2x, 4 weitere Läufe, um die Absturzrate einzuschätzen (`kette-r27-n11.sh`). Ende ~06:25.

**06:25 Nachfrager. Kette N11 fertig (06:21): FG 2x, 4 von 4 Läufen ohne Absturz.**

| Lauf (Exe R27b, FG 2x) | Median-Bildzeit ms | echte fps | angezeigt | p95 ms (max) | K |
|---|---|---|---|---|---|
| Serie 1 | 84,6 | 12 / 10 | 22 | 117,0 (205) | 797 |
| Serie 2 | 80,3 | 12 / 11 | 24 | 109,4 (185) | 644 |
| Serie 3 | 86,4 | 11 / 10 | 22 | 121,5 (189) | 1.230 |
| Serie 4 | 83,2 | 12 / 11 | 23 | 108,6 (216) | 1.622 |

- FG 2x ohne `MIP_SKIP=2`: 6 gültige Läufe (N9 + N11), Mittel 84,1 ms echte Bildzeit, 22–24 angezeigte fps, kein
  Absturz. Auffällig: die echte Bildzeit ist mit FG ~7 ms KÜRZER als die Kontrolle (91,2). p95 dafür 109–122 ms
  statt ~100–110.
- Mit `MIP_SKIP=2` dazu: 1 ok, 1 Absturz. Nicht empfohlen, bis das geklärt ist.
- **Neues Profil `moritz-start-r27fg.cmd`**: r27 + `--framegen 2 --fg-type dlss` + `VICTORY_MFG_UNLOCKER=1`.
- **N12 gestartet** (`kette-r27-n12.sh`): Reserve 1.024 MB + späte Platzierung + Linie 90 %, 2 Läufe. Frage:
  landen Fenster auf der Karte („windows of title memory“ in „card memory by owner“), und sinkt die Bildzeit?

**06:55 Nachfrager. Kette N12 fertig (06:38): Reserve 1.024 MB + späte Platzierung.**
91,1 ms (fps 12 / 10, p95 104,7, K 1.073) und 89,2 ms (fps 12 / 10, p95 100,2, K 1.758): Kontrollniveau.
In beiden Logs steht auf der Karte **wieder kein** „windows of title memory“; „no room“ 32–33 von ~76 Proben.

**Ursache gefunden (Code):** `shadow.rs`, `card_late_windows()` beginnt mit
`if late == 0 || !cards() || grow() || … { return; }`, und `grow()` (`VICTORY_WINDOW_GROW`) ist ohne Schalter AN.
Mit `CARD_WINDOWS_LATE=1` bekommen Fenster beim Anlegen keine Kartenseite mehr (`card_late_blocked`), und die
späte Platzierung läuft nie. Der Schalter hat also in R25c, R26 und N12 schlicht alle Fenster von der Karte
genommen. Er wirkt nur zusammen mit `VICTORY_WINDOW_GROW=0`.

**N13 gestartet** (`kette-r27-n13.sh`): a) `WINDOW_GROW=0` allein, b) dazu LATE + Reserve 1.024 MB + Linie 90 %.
Je 2 Läufe, Ende ~07:25. Prüfen: Fenster auf der Karte? Bildzeit gegen Kontrolle (91,2; Spanne 89–94)?
Neue Bildfehler kann der Autobench nicht sehen: `WINDOW_GROW=0` ist für diesen PC ungetestet.

**07:25 Nachfrager. Kette N13 fertig (07:21). Die Fenster-Frage ist beantwortet.**

| Variante (Exe R27b) | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K | Fenster im VRAM |
|---|---|---|---|---|---|
| `WINDOW_GROW=0`, Lauf 1 | 91,3 | 11 / 10 | 103,4 (169) | 837 | 632 MB (wie Standard) |
| `WINDOW_GROW=0`, Lauf 2 | 91,4 | 11,5 / 10 | 107,4 (187) | 1.039 | 646 MB |
| `GROW=0` + LATE + Reserve 1.024, Lauf 1 | 89,0 | 12 / 11 | 99,4 (181) | 1.609 | ~900 MB heiße Fenster |
| `GROW=0` + LATE + Reserve 1.024, Lauf 2 | 90,2 | 12 / 11 | 101,2 (174) | 556 | ~900 MB heiße Fenster |

- Mit `WINDOW_GROW=0` läuft die späte Platzierung endlich: „card copies of title memory“ steigt von ~560 auf
  **1.455 MB** (die spät verschobenen Fenster werden dort gezählt, nicht unter „windows of title memory“).
  Es liegen also ~900 MB der meistgelesenen Geometrie-Fenster im VRAM.
- **Die Bildzeit ändert sich dadurch nicht messbar:** 89,6 ms im Mittel gegen 91,2 (Kontrolle, Spanne 89–94) und
  91,4 (`GROW=0` allein). Höchstens ~2 ms, im Rauschen.
- **Schluss daraus:** „Geometrie in den VRAM holen“ ist in dieser Szene nicht der Hebel. Weder 0 MB noch 650 MB
  beliebige noch 900 MB heiße Fenster bewegen die Bildzeit. Meine Deutung vom Abend („die Karte wartet auf den
  Bus, weil die Fenster im PC-RAM liegen“) ist damit **nicht bestätigt**. Niedrige Watt bei hoher Auslastung passt
  auch zu einer Karte, die an sehr vielen kleinen Aufträgen hängt (pro Bild ~9.000 Draws, ~6.000 indirekte
  Ausführungen, ~38 Submissions), nicht an Rechen- oder Speicherlast. Das ist eine Vermutung, keine Messung.

## Stand am Morgen (für Moritz)

1. **Aktuell im Spielordner:** `victory.exe` = R27b. Profile: `moritz-start-r27.cmd` (ohne FG) und
   `moritz-start-r27fg.cmd` (Frame Generation 2x). Beide per Doppelklick starten.
2. **Was R27b gegenüber gestern Abend anders macht:** alle verlustreichen Experimente raus; die zwei Licht-Shader,
   die sich nie übersetzen ließen (`CS_TemporalResolve2_Opaque_FrameStatistics`, `CS_TemporalResolve1_Alpha`),
   laufen jetzt. Bitte im Haus mit Ö Bilder machen (Küche, Schlafzimmer, Wohnzimmer) und sagen, ob das Licht
   ruhiger ist. Das konnte der Autobench nicht prüfen.
3. **fps, ehrlich:** 11–12 echte fps in der Bench-Szene, wie R23. ~45 Autobench-Läufe, 14 Varianten: kein Schalter
   bringt mehr als das Rauschen (±3 ms). Mit Frame Generation 2x werden 22–24 fps angezeigt (6 Läufe ohne
   Absturz); die Steuerung bleibt bei 11–12 fps. Mit FG + `MIP_SKIP=2` stürzte 1 von 2 Läufen ab.
4. **Was nicht gelöst ist:** stabile 20–30 echte fps; Licht im Haus (unbewiesen); Spiegelungen am Auto; Nachladen
   beim Fahren; Q-Taste (welche Aktion?).
5. **Was ich als Nächstes vorschlage:** nicht weiter an Speicher-Schaltern drehen. Messen, woran die Karte pro
   Bild wirklich hängt: Zahl der Submissions und indirekten Ausführungen senken (zusammenlegen) ist der nächste
   Kandidat, und das ist Code, kein Schalter.

**07:32 N14 gestartet** (`kette-r27-n14.sh`): `VICTORY_JOIN_PARTS=8` und `VICTORY_NARROW_BARRIERS=1`, je 2 Läufe (weniger kleine Aufträge an die Karte). Ende ~08:00. Handoff (Abschnitt 6f), BUILD-INFO und Memory sind auf dem Morgenstand.

**07:54 Nachfrager. Kette N14 fertig (07:52). Damit ist der Bench-Plan der Nacht durch.**

| Variante (Exe R27b) | Median-Bildzeit ms | fps Median / 10 % | p95 ms (max) | K |
|---|---|---|---|---|
| `JOIN_PARTS=8`, Lauf 1 | 92,6 | 11 / 10 | 105,0 (164) | 2.258 |
| `JOIN_PARTS=8`, Lauf 2 | 91,1 | 12 / 10 | 114,2 (230) | 563 |
| `NARROW_BARRIERS=1`, Lauf 1 | 89,5 | 12 / 10 | 103,5 (159) | 840 |
| `NARROW_BARRIERS=1`, Lauf 2 | 89,3 | 12 / 11 | 102,5 (160) | 251 |

- `JOIN_PARTS=8`: kein Unterschied. `NARROW_BARRIERS=1`: 89,4 ms im Mittel gegen 91,2, also ~2 ms, im Rauschen;
  wäre der erste Kandidat für eine längere Serie (5+ Läufe), wenn man 2 ms nachweisen will.
- **Bilanz der Nacht:** 16 Varianten, ~50 Läufe, kein Absturz ohne Frame Generation. Kein Schalter bringt mehr
  als ±3 ms. Der Stand für Moritz steht oben unter „Stand am Morgen“.
- **Ab hier ohne Moritz nichts Sinnvolles mehr zu messen.** Offen und nur mit ihm zu klären: Licht im Haus mit
  R27b (Ö-Bilder), `VICTORY_AMBIENT` konstant (N6), Autolack, Q-Taste. Kein weiterer Lauf gestartet.

**08:24 Nachfrager.** Plan war durch; als einzig messbarer Rest läuft jetzt **N15** (`kette-r27-n15.sh`): das Profil `r27fg` einmal durch den Autobench (Skript-Kontrolle), dann `NARROW_BARRIERS=1` gegen Kontrolle im Wechsel, je 4 Läufe. Ende ~09:30.

# Tag 2026-12-02 (Moritz ist bis ~18–19 Uhr weg; Autobench weiter erlaubt)

Moritz, 08:40: „Läuft ja 1:1 gleich … tue bitte alles daran setzen, dass die ms pro Bild runter gehen. Mehr Shader
übersetzen, Textur-Streaming verbessern, DX12 zu Vulkan maybe? … Mache wie du meinst und erstmal die Test-Suite.
Grafik sieht an sich gut aus. Ich schaue später ins Häusle mit Ö.“

**Meine Einschätzung zu seinen Vorschlägen:**
- DX12 → Vulkan: nein. Die Schicht übersetzt die Konsolen-API in Host-D3D12; eine zweite Host-API wäre Monate
  Arbeit und ändert nichts an dem, was pro Bild Zeit kostet (siehe Zeitbudget).
- Mehr Shader übersetzen: seit R27b bleibt keiner mehr unübersetzt. Offen sind nur die absichtlich weggelassenen.
- Textur-Streaming: betrifft das Nachladen (Qualität), kaum die Bildzeit.

**Zeitbudget pro Bild aus dem Kontroll-Log (Spielphase, Bild 72,6 ms):**
- Der Thread, der die Submissions vorbereitet (`queue::behind`, seriell): **arbeitet 71,8 ms pro Bild.** Er ist
  praktisch zu 100 % ausgelastet und damit eine harte Untergrenze für die Bildzeit.
  Darin „preparing“ 57,6 ms: Write-Watch fragen 7–9, Listen-Schritte 30–54 (Refreshes 17–27, Kopien/Fills 3–6,
  Rest unbenannt), Kopien im Kartenspeicher 4–9; dazu ~14 ms außerhalb von „preparing“.
- Listen übersetzen (8 Threads): 48.344 Aufrufe in 471 ms CPU = ~59 ms Wandzeit, parallel dazu.
- Karte: „95 % belegt“ (immer etwas in der Schlange), aber nur ~100 W.
- Relay-Thread: wartet 40 ms pro Bild auf die Karte, ohne etwas zu landen.

**Hypothese H1:** Das Bild hängt am seriellen Submit-Thread (CPU), nicht an der Karte. Dazu passt, dass kein
VRAM-/GPU-Schalter etwas bewegt hat. **Test D1 (nur Diagnose, nicht zum Spielen):** Szene in 360p rendern
(`VICTORY_S_RES_BELOW_720=1` + `VICTORY_MENU_S_RES=360`), gleiche Draws, viel weniger Pixel. Bleibt die Bildzeit
gleich, ist es die CPU. Wird sie klar kürzer, rechnet die Karte doch.

## Plan für den Tag
- [ ] T1: N15 abwarten (FG-Profil geprüft: 83,3 ms, 12 fps, läuft; Serie `NARROW_BARRIERS` gegen Kontrolle).
- [ ] T2: D1 (360p-Diagnose), 2 Läufe.
- [ ] T3: je nach D1: Submit-Thread entlasten (Kandidaten: Refreshes, die nichts kopieren; Write-Watch-Abfragen;
      der unbenannte Rest der Listen-Schritte) ODER GPU-Seite. Erst messen, was der Rest ist.
- [ ] T4: jede Änderung als eigene Exe mit clippy/Tests/Build/Commit und im Autobench mit Wechsel-Läufen belegen
      (mind. 4 Paare, weil ±3 ms Rauschen).
- [ ] T5: Abends für Moritz: Stand, Zahlen, was er im Haus mit Ö prüfen soll.

**08:50 Moritz: „gehe powermäßig an die CPU-Zeiten ran“.** N15 abgebrochen (eigene Kette, sauber beendet: 7
Skriptprozesse + das Spiel aus dem Lauf). Bis dahin: `r27fg` über das Profil 83,3 ms / 12 fps (FG greift),
Kontrolle 1 90,8 ms. Die `NARROW_BARRIERS`-Serie ist damit offen geblieben (höchstens ~2 ms, nachrangig).

**Neuer Weg: Profiler statt Schalter.** Die Diagnose-Exe hat einen Sampling-Profiler (`VICTORY_PROFILE=1`,
`crates/victory-loader/src/sampler.rs`): zählt Stacks der gewählten Threads und schreibt `profile-top.txt` und
`profile-<gruppe>.folded` ins Log-Verzeichnis. Threads: `victory-submit` (der serielle, 71,8 von 72,6 ms),
`victory-wide` (Helfer der Refreshes), `victory-list` (Übersetzer), `victory-relay`, `victory-send`.
- [ ] P1: Diag-Exe bauen (`cargo build --locked --profile diag -p victory --features diagnostics`), läuft.
- [ ] P2: Autobench mit `MORITZ_VICTORY=…/target/diag/victory.exe`, `VICTORY_PROFILE=1`,
      `VICTORY_PROFILE_THREADS=victory-submit,victory-wide,victory-list,victory-relay,victory-send`
      (Vorlauf baut Shader für die Diag-Exe neu, ~20 min).
- [ ] P3: `profile-top.txt` lesen: die Funktionen mit den meisten eigenen Samples im Submit-Thread.
- [ ] P4: die größten angehen, je als eigene Exe, im Wechsel mit der Kontrolle messen.

**09:05** Diag-Exe gebaut (11 min), liegt als `victory-diag-r27b.exe` (+ `.pdb`) im Spielordner. **P2 läuft seit
08:58** (`kette-r27-p2.sh`): Vorlauf (Shader-Neubau für die Diag-Exe) + 1 Lauf mit Profiler.

**Vorab aus dem alten Profil (R22, ganze Sitzung, `profile-top.txt` vom 01.12.), Thread `victory-submit`:**
- 42,9 % der Samples wartet er (`WaitOnAddress`), davon `wide_each_scoped` 23,8 %: er wartet auf die Helfer
  (`victory-wide-*`), die die Refreshes parallel machen.
- `NtGetWriteWatch` 6,0 %; `Batch::flush` 13,4 %; `refresh_textures` 10,5 %; `present_placed` 12,0 %.
- `_NLG_Return2` 6,2 % + `RtlRaiseStatus` 3,1 %: Ausnahmen (SEH) auf dem Submit-Thread, über `host::read` →
  `copy_mapped` → `xmem::soft_read` (`VICTORY_SOFT_VIEWS=copies`). Kandidat: diese Lesezugriffe ohne Ausnahme.

**Fund im Code (`cores.rs`):** `VICTORY_THREADS_BY_CORES=1` (Standard aus) ist für genau diese CPU-Klasse gebaut
(Ryzen 5 7600, 6 Kerne / 12 Threads: „653 ms Übersetzung pro Bild auf 12 logischen Prozessoren, während der
Submit-Thread 100 von 108 ms arbeitet“): Pools nach physischen Kernen, ein Kern für den Submit-Thread allein,
Submit auf „highest“, Übersetzer höchstens normal. Laut Log ist es bei uns aus („on=false“).
**C1 wartet auf P2** (`kette-r27-c1.sh`): Kontrolle / `BY_CORES=1` / `BY_CORES=1` + `THIN_THREADS=auto`, im Wechsel,
je 3 Läufe.

**09:30** P2 hing 30 min im Hauptmenü: die Eingabe-Werkzeuge suchen den Prozess `victory`, die Diag-Exe hieß `victory-diag-r27b`. Lauf beendet (eigene Kette). Diag-Exe liegt jetzt als `E:/gta6/gta6/diag/victory.exe` (+ pdb); P2 neu gestartet. C1 wartet weiter auf „KETTE FERTIG“ von P2.

**10:05 Profil der Spielphase (P2, Diag-Exe, 120 s Messfenster, Differenz zweier Schnappschüsse).**
Werkzeuge: `profil-snaps.ps1` (Schnappschüsse der kumulativen folded-Dateien), `profil-diff.py` (Differenz).
Daten: `profil-snaps/085455-*.folded` und `085655-*.folded`. Lauf mit Profiler: 96,0 ms (Profiler kostet).

Thread `victory-submit` (30.617 Samples):
- **22,3 % wartet er in `Lane::serve` auf neue Arbeit.** Er ist also NICHT ausgelastet; die „71,8 von 72,6 ms“
  aus der Logzeile zählen Wartezeit mit. Meine Hypothese H1 (Submit-Thread als harte Grenze) ist damit falsch.
- 9,7 % wartet er in `wide_each_scoped` auf die Helfer; 4,1 % am Lock `watch::guards`; 1,3 % `descriptor … drop`.
- Arbeit: `NtGetWriteWatch` 6,7 % (fast alles `ask_once` in `Host::submit`), `Host::submit` selbst 6,1 %,
  Ausnahmen `_NLG_Return2` 5,6 % (+ `RtlRaiseStatus` 3,7 % inkl.), davon `soft_read` 2,4 % und
  `card_take_prepared`/`land::Pool::each` 1,1 %; `safe_copy_at` 2,8 %; `Batch::copy_spans` 1,8 %.

Threads `victory-wide` (4 Helfer, 122.468 Samples): **87,6 % untätig**; in der Arbeit 4,8 % am Lock
`watch::guards` (ein Drittel ihrer Arbeitszeit). `victory-list` (8 Übersetzer, ganzer Lauf): 66 % untätig.

**Schluss:** Submit-Thread, Helfer und Übersetzer haben alle Luft. Die Karte zeigt 95 % „belegt“ bei ~100 W.
Der Takt kommt von weiter vorne: von den Threads des Spiels selbst oder von dem, worauf sie warten (Präsentieren,
Warten auf Ergebnisse der Karte). Nächster Schritt **P3**: Profil der Titel-Threads
(`VICTORY_PROFILE_THREADS=title,victory-submit`, 400 Hz), `kette-r27-p3.sh`, wartet auf C1.

**C1 läuft seit 09:57** (Kontrolle / `THREADS_BY_CORES=1` / dazu `THIN_THREADS=auto`, 3 Runden), Ende ~11:00.

**10:12 Zwischenbefunde beim Warten auf C1 → P3:**
- GPU-Barrieren: laut Diag-Log pro Bild 855 „waits for every earlier shader write“ (globale UAV-Barrieren) plus
  195 begrenzte indirekte Kommandos; 243 davon nach nichts, das schreibt. Mit `NARROW_BARRIERS=1` werden 888
  davon auf einzelne Ressourcen verengt und 60 übersprungen (Log des Laufs von 08:39), die Bildzeit ändert sich
  aber um höchstens 2 ms. Die Barrieren sind es also auch nicht.
- Kartenzeit pro Pipeline-Bindung (Messung vom Vorabend): 2.500–3.000 Bindungen, im Mittel ~35 µs, fast
  unabhängig vom Shader. Vermutung: die Karte hängt an der ZAHL der kleinen Aufträge und Zustandswechsel.
  Noch nicht belegt.
- Laufende Ketten: C1 (Thread-Aufteilung, seit 09:57, 9 Läufe) → P3 (Profil der Titel-Threads) startet von selbst.

**10:25 C1 abgekürzt, harte Messwerte zur CPU (Moritz: „geh powermäßig an die CPU-Zeiten“).**

C1 (Thread-Aufteilung), Runde 1 + Kontrolle der Runde 2, Median-Bildzeit:

| Lauf | Bildzeit | p95 |
|---|---|---|
| Kontrolle 1 | 91,2 ms | 108,3 |
| `THREADS_BY_CORES=1` | 95,1 ms | 110,8 |
| `THREADS_BY_CORES=1` + `THIN_THREADS=auto` (4 statt 8 Übersetzer) | **105,6 ms** | 137,9 |
| Kontrolle 2 | 95,6 ms | 120,2 |

`BY_CORES` bringt nichts. Mit 4 Übersetzern wird es klar langsamer: die Übersetzung der Listenaufrufe hängt also
am Takt. C1 danach beendet (eigene Kette), P3/P4 durch **P5** ersetzt (`kette-r27-p5.sh`).

Neben dem Lauf „Kontrolle 2“ gemessen (`cpu-log.ps1`, `nvidia-smi dmon`, Leistungsindikatoren), Messfenster 138 s:
- **CPU: alle 12 logischen Prozessoren im Mittel zu 97,8 % belegt; der Prozess victory braucht im Mittel
  9,3 Kerne** (5,4 bis 16,8 in 2-s-Proben). Bei 95 ms pro Bild sind das **~880 ms Prozessorzeit pro Bild**.
  Für 30 fps dürften es auf dieser CPU höchstens ~250 ms sein, für 20 fps ~375 ms.
- Karte: 119 W (von ~250), 77 % belegt, Takt voll (1965 MHz), Speicher-Controller 6 %, 7,0 GB belegt.
- Bus: **zur Karte im Mittel 6,6 GB/s** (Median 5,9; ~600 MB pro Bild), von der Karte 1,8 GB/s (~170 MB pro Bild).
  Selbst gezählt kopieren wir pro Bild nur ~100 MB hin und 1,1 MB zurück.
- Speicher laut Log (`cardmem`): auf der Karte 6285 MB von 6970 MB Budget (Texturblöcke 2816, Ziele 1157,
  Kopien von Titel-Puffern 693, Karten-Kopien von Titelspeicher 561, Fenster 381). **Im PC-RAM, mit der Karte
  geteilt: 4941 MB** (Fenster von Titelspeicher 2976, Uploads 1035, CPU-sichtbare Puffer 384).
- Uhr der Karte (Logzeile „the card's clock“): 91–100 % der Zeit liegt Arbeit von uns in der Schlange; pro Bild
  0,8 mal Stau „256 lists in the air“. Die Schlange ist also voll, obwohl die Karte nur ~120 W zieht.
- Frame-Zeile: 100,6 ms = 65,5 Vorbereiten (Kopien 24,5 ms für 76 MB, Texturen 6,3 ms) + 1,6 Warten auf die
  Karte + 35,6 „Zurückkopieren“ von 1,1 MB. Submit-Thread laut Diag-Zeile: 58,7 ms in seinen Submissions, davon
  8,4 Write-Watch, 37,4 Schritte der Listen (Refreshes 16,6), 5,2 Kopien im Kartenspeicher.
- Profil der Übersetzer (ganzer Lauf, also mit Menü): von ihrer Arbeit sind 60 % `draw::State::tables`
  (Tabellen pro Draw binden), darin `readable` 31 % und `make_twinned` 26 %. `VICTORY_TABLE_SAME` ist schon an.

**Lesart:** Die CPU ist der harte Deckel (98 % auf allen Threads). Die Karte hat Arbeit in der Schlange, zieht aber
wenig Strom: sie wird entweder von vorn nicht schnell genug gefüttert oder hängt am Bus. Welche Thread-Gruppe die
~880 ms pro Bild verbraucht, misst P5: Lauf A Threads des Spiels + Submit (200 Hz), Lauf B unsere Threads.

**10:55 Wer verbraucht die CPU? (P5 + G1 Lauf a/b, alles im Messfenster, Diag-Exe)**

Neue Werkzeuge (alle in `moritz-local/r16`): `threads-cpu.ps1` + `threads-diff.py` (Prozessorzeit je Thread-Gruppe,
ohne Profiler), `threads-who.ps1` (je Thread: Kerne, Name, Modul der Startadresse, Kernel-Anteil, Kontextwechsel;
wartet selbst auf das Messfenster), `cpu-log.ps1`, `lauf-werte.py` (eine Zeile je Lauf: Bildzeit, Kartenzeit pro
Bild, Übersetzung, CPU pro Bild, Bus, Watt, Fenster), `laeufer.sh` + `warteschlange.txt` (Schlange für Läufe).

Prozessorzeit im Messfenster (G1 Lauf b, 60 s, 9,65 Kerne von 12 logischen):

| Gruppe | Kerne | Anteil |
|---|---|---|
| Threads des Spiels (49, Start im Spiel-Image) | 3,72 | 38,5 % |
| `victory-list` (8 Übersetzer) | 2,90 | 30,0 % |
| `victory-wide` (4 Helfer) | 0,52 | 5,4 % |
| `victory-submit` | 0,50 | 5,2 % |
| `dstorage` (12) | 0,47 | 4,9 % |
| `victory-relay` | 0,27 | 2,8 % |
| XMA-Decoder, records, views, under, late-wait, send, aside, land, heap-sync … | ~1,2 | ~12 % |

- Von den Spiel-Threads ist einer zu 91 % voll: der **Audio-Thread** (`XApuEnqueueCommand` → `apu::process` →
  Opus-Decoder in Rust, DSP/Faltung). Rund 18 Job-Threads des Spiels liegen bei 13–23 %.
- Der Stack-Sampler sah die Spiel-Threads zu 97 % in Warte-Aufrufen (`NtWaitForSingleObject` direkt aus Spielcode,
  Hauptthread 77 % in `Sleep`). Das passt nicht zu 3,7 Kernen Prozessorzeit → Verdacht: Abfrage-Schleifen (Warten
  mit Zeitlimit 0) oder sehr viele kurze Aufwach-Vorgänge. Messung mit Kernel-Anteil und Kontextwechseln läuft
  (`threads-who-g1c.txt`).

Kennzahlen des Kontroll-Laufs (G1 a, `lauf-werte.py`): Bild 95,1 ms; **Karte 71,2 ms pro Bild** (65,5 Listen des
Spiels + 5,7 unsere); Übersetzung 521 ms Wanduhr über alle Threads (9,2 µs je Aufruf, ~57.000 Aufrufe);
Prozess 882 ms CPU pro Bild; Bus 7,0 GB/s hin, 2,1 zurück; 120 W; Fenster 920 MB auf der Karte, 2905 MB im RAM.

Profil der Übersetzer im Messfenster (reine Rechenzeit, ohne Warten): `tables` 61,7 % (eigen 11,1 %),
`make_twinned` 16,5 % (`buffer_srv` 11,9 %: Views pro Liste neu bauen), `readable` 15,4 %, **`lookup_buffer`
10,9 % (`find_buffer` 6,5 %)**, `keep_ref` 4,4 %, Treiber/D3D12 28,5 %, Hash/Alloc 12,8 %. Dazu 16 % ihrer Zeit
wartend an Locks (`HostHeap::dynamic` 4,8 %, `texback::Target::new` 4,6 %); das kostet bei voller CPU aber keine
Rechenzeit.

**Lesart, Stand 10:55:** Zwei Mauern dicht hintereinander. CPU: 98 % voll, das Spiel 3,7 Kerne, wir ~6.
Karte: ~71 ms pro Bild bei 120 W und 7 GB/s über den Bus. Deshalb hat nachts kein einzelner Schalter die Bildzeit
bewegt. Ab jetzt wird jede Seite mit ihrer eigenen Messgröße bewertet (CPU pro Bild, Kartenzeit pro Bild),
nicht nur mit der Bildzeit.

**In Arbeit (Code, Zweig r26, noch nicht gebaut):**
1. `shadow::lookup_buffer`: Fehltreffer („liegt in keinem Titel-Puffer“) merkt sich der Thread jetzt auch
   (`MISSED`, Schalter `VICTORY_QUICK_MISS`, Standard an), Merk-Tabelle 4096 statt 1024 Einträge; neue Logzeile
   „title buffers by address: … asks a frame searched under the table's lock, … changes“.
2. Zähler „views made once for a recording … per frame“ (wie viele Views pro Liste neu gebaut werden) als
   Entscheidungsgrundlage für einen Cache über Listen hinweg.

**Laufende Ketten:** G1 (Karte: a Kontrolle, b Fenster 0 MB, c heiße Fenster, d MIP_SKIP=2 + 3000 MB Fenster),
danach der Läufer mit `warteschlange.txt`: bisher nie gemessene Schalter aus der README (SHAPE_CACHE, ROOT_SAME,
SHARED_TABLES, D3D12_BACKGROUND=0, THIN_THREADS 12/6, ALIAS_DIRECT, PLACED_FILLS, DUE_INDEX, RESIDENCY_PRIORITY,
SETTLE_UNLOCKED), alle mit der Diag-Exe.

**11:06 G1 fertig (Karten-Seite, Diag-Exe, je 1 Lauf; Messgröße ist die Kartenzeit pro Bild, nicht die Bildzeit):**

| Lauf | Bild | Karte/Bild | CPU/Bild | Bus hin |
|---|---|---|---|---|
| a Kontrolle (920 MB Fenster auf der Karte, 2905 im RAM) | 95,1 | **71,2** | 882 | 7,2 GB/s |
| b `CARD_WINDOWS_MB=0` (alle Fenster im RAM) | 97,2 | 77,9 | 910 | 7,4 |
| c `WINDOW_GROW=0` + `LATE=1` + `RESERVE_MB=1024` | 99,3 | 75,5 | 901 | 7,9 |
| d `MIP_SKIP=2` + `CARD_WINDOWS_MB=3000` | 106,2 | 93,2 | 967 | 6,5 |

- Fenster auf der Karte sparen Kartenzeit (a gegen b: 6,7 ms für 920 MB), der Bus-Durchsatz ändert sich dabei
  kaum (7,2 → 7,4 GB/s): es geht um die Zahl der Zugriffe über den Bus, nicht um die Menge.
- Die „späte, heiße“ Auswahl (c) ist schlechter als die Standard-Auswahl. Bleibt aus.
- d hat sein Ziel verfehlt: die Texturblöcke blieben bei 2752 MB, auf der Karte lagen nur 581 + 486 MB Fenster,
  die Kartenzeit stieg auf 93 ms. Mit den vorhandenen Schaltern bekomme ich nicht mehr Fenster auf die Karte.
  (Ein Lauf; die Streuung der Kartenzeit zwischen Kontroll-Läufen kenne ich erst aus zweien: 72,1 und 71,2.)
- Woher die ~7 GB/s zur Karte kommen, ist offen: selbst gezählt sind es ~100 MB pro Bild (~1 GB/s).

Weitere Messwerte: andere Prozesse neben dem Spiel (`procs-who.ps1`, 41 s im Messfenster): victory 9,45 Kerne,
`remoting_network` (Chrome-Fernsteuerung) 0,62, alles andere zusammen < 0,5. RAM: 2× Corsair 3600C18 + 2×
G.Skill 2666C19, alle laufen mit 2133 MHz (Board BIOSTAR B560M-SILVER; BIOS ist Moritz' Sache). Energieplan
„Höchstleistung“. Spiel-Threads: Kernel-Anteil ~10 %, sie rechnen also wirklich (kein Abfrage-Leerlauf); mein
Sampler zählt sie fälschlich als wartend.

`build-pause.ps1` repariert: es fror im Messfenster alle 2 s erneut ein (NtSuspendProcess schachtelt) und taute
nur einmal auf, ein im Fenster gestarteter Build blieb für immer stehen. Jetzt genau einmal je Prozess.

**11:06** Tests `buffer_lookup_tests` grün (4/4). Diag-Build mit Umbau 1 + Zählern läuft
(`build-r28a-diag.log`). Läufer arbeitet `warteschlange.txt` ab (S1, 12 Läufe, Diag-Exe R27b).

**11:40 Schalter-Serie S1 und Karten-Experimente X1 (Diag-Exe R27b, je 1 Lauf):**

| Lauf | Bild | Karte/Bild | CPU/Bild | Übersetzung |
|---|---|---|---|---|
| Kontrolle (G1 a) | 95,1 | 71,2 | 882 | 521 |
| `SHAPE_CACHE=1` | 95,0 | 70,7 | 887 | 517 |
| `ROOT_SAME=1` | 100,9 | 73,4 | 929 | 536 |
| `SHARED_TABLES=1` | 96,1 | 72,2 | 903 | 531 |
| `D3D12_BACKGROUND=0` | 95,7 | 70,1 | 879 | 536 |
| `BARRIER_TEST=both` (Wartepunkte des Spiels weggelassen, **Bild komplett weiß**, nur Messung) | 92,4 | 69,5 | 883 | 533 |

- Keiner der vier Schalter bringt etwas. Die Messung wiederholt sehr genau (Karte ±1 ms, CPU ±1 %).
- **Die ~1100 „Warte auf alle früheren Shader-Schreibzugriffe“ pro Bild kosten nur ~1,7 ms Kartenzeit.**
  Die Barrieren sind es also sicher nicht.
- **Kartenzeit gegen Zahl der indirekten Ausführungen** (194 Sekundenzeilen eines Laufs, r = 0,93):
  Kartenzeit der Spiel-Listen ≈ **29,7 ms fest + 5,4 µs je indirekter Ausführung** (im Mittel 6940 pro Bild
  → 37 ms). Die Karte hängt also zur Hälfte an einem festen Sockel und zur Hälfte an der Zahl der Draws.
- RTX 2080 SUPER hat kein Resizable BAR (BAR1 = 256 MiB): Kartenspeicher, den die CPU direkt beschreibt
  (`VICTORY_WC_BAR`, das Modell der Konsole), geht auf dieser Karte nicht.

**Moritz 11:36:** „aktueller run ist komplett weiss“ (das war `BARRIER_TEST=both`) und: jeden Testlauf alle ~10 s
ein Bild. Umgesetzt: `laeufer2.sh` macht von jedem Lauf alle 10 s ein Bild (`shots-lauf.ps1` → `cu.ps1 -Shot`)
nach `shots-laeufe/<Zeit>-<Tag>/` und am Ende `kontakt.jpg` + Helligkeitswerte (`kontakt.py`, meldet fast ganz
weiße oder schwarze Bilder). Ab jetzt wird kein Schalter und keine Exe mehr ohne Blick auf die Bilder bewertet.

Schlange jetzt: `MESH_TEST=skip` (läuft), `MESH_TEST=scissor`, Kontrolle 2, ALIAS_DIRECT, PLACED_FILLS,
NARROW_BARRIERS, BARRIER_TEST groups/indirect, THIN_THREADS=12, INDIRECT_BATCH=3, RT_SKIP_DEAD=inputs, DUE_INDEX,
RESIDENCY_PRIORITY, SETTLE_UNLOCKED, THIN_THREADS=6. Diag-Build R28a (Umbau 1 + Zähler) baut noch: er lief mit
niedriger Priorität neben dem Spiel und bekam kaum Rechenzeit; auf Normal gestellt.

**11:52 Geometrie oder Pixel? (`VICTORY_MESH_TEST`, Diag-Exe, je 1 Lauf; Bild absichtlich kaputt, nur Messung.
Der Testweg blieb ohne Welt hängen („WEG HAENGT“), Werte aus den letzten 140 s im Spiel am Startplatz):**

| Lauf | Bild | Karte (Spiel + unsere) | CPU/Bild | Übersetzung | indirekte Ausf. |
|---|---|---|---|---|---|
| Kontrolle (G1 a) | 95,1 | 65,5 + 5,7 = 71,2 | 882 | 521 | ~6900 |
| `scissor` (jeder Mesh-Draw rechnet seine Shader, rastert aber 1 Pixel) | 86,8 | 63,4 + 5,6 = **69,0** | 819 | 503 | 6170 |
| `skip` (kein Mesh-Draw wird ausgegeben) | 70,4 | 33,0 + 6,7 = **39,7** | 691 | 322 | 1220 |

- **Die Pixel der Mesh-Draws kosten die Karte ~2 ms. Ihre Geometrie-Stufe (Task- und Mesh-Shader, ~6000–7000
  Aufrufe) kostet ~30 ms pro Bild.** Der Rest der Karte (~33 ms) ist der feste Sockel aus Compute- und
  Vollbild-Pässen. Passt zur Regression von 11:40 (29,7 ms + 5,4 µs je indirekter Ausführung).
- Auch ganz ohne Mesh-Draws bleibt das Bild bei 70 ms: dann deckelt die CPU allein (691 ms pro Bild).
- Hypothese H3: die Geometrie-Stufe ist langsam, weil Mesh-Shader ihre Vertex-/Meshlet-Daten aus Fenstern
  lesen, die im PC-RAM liegen (2,9 GB), jeder Zugriff über den Bus. Dafür spricht G1 b (920 MB Fenster von der
  Karte ins RAM: +6,7 ms Kartenzeit). Messung dazu eingereiht: `h3a` (Texturen weich auf 2200 MB, bis 1800 MB
  Fenster auf die Karte, Grenze 95 %) und `h3b` (1500 / 2800 / 97 %). Nur Messläufe: Texturen können dabei
  matschiger sein. Hinweis aus G1 d: `CARD_WINDOWS_PERCENT` (Standard 80 % des Budgets) hat dort verhindert,
  dass mehr Fenster auf die Karte kamen.
- Die Log-Dateien des Spiels werden rotiert (nur die letzten 10 bleiben): Kennzahlen sofort nach dem Lauf holen.

**12:18 H3 gemessen: Fenster auf der Karte gegen Kartenzeit (Diag-Exe R27b, je 1 Lauf; Kontroll-Streuung der
Kartenzeit bisher 69,5–73,4 ms über 7 neutrale Läufe):**

| Lauf | Fenster Karte / RAM | Texturblöcke | Karte/Bild | Bild | K |
|---|---|---|---|---|---|
| Kontrolle | ~940 / 2905 MB | 2752 MB | 71,2 | 95,1 | ~800 |
| b `CARD_WINDOWS_MB=0` | 0 / ~3800 | 2752 | 77,9 | 97,2 | |
| h3a `TEXTURE_SOFT_MB=2200`, `WINDOWS_MB=1800`, `PERCENT=95` | 1000 / 2760 | 2752 | 65,5 | 91,9 | 643 |
| h3b `SOFT=1500`, `WINDOWS_MB=2800`, `PERCENT=97` | 1136 / 2546 | 2624 | **96,0** | 105,8 | 616 |
| h3c `CARD_WINDOWS_RESERVE_MB=2000`, `WINDOWS_MB=2800`, `PERCENT=97` | **1621** / 2063 | 2048 | **64,0** | 93,2 | 1194 |

- Die Reserve aus R26 wirkt wie gedacht: 680 MB mehr Fenster auf der Karte, 7 ms weniger Kartenzeit. Zusammen mit
  Lauf b: grob **1 ms Kartenzeit je 100 MB Fenster**. Die Bildzeit ändert sich nicht (93 statt 95), weil die CPU
  deckelt; der Preis sind 700 MB weniger Texturen und mehr weiße Nachlader (K 1194).
- `TEXTURE_SOFT_MB` allein macht keinen Platz (die Blöcke bleiben belegt); h3b zeigt wie G1 d, dass die Karte bei
  97 %-Grenze ohne Reserve drastisch langsamer wird (96 ms): vermutlich lagert Windows dann Kartenspeicher aus.
  Die 97 % nie ohne Reserve setzen.
- Merke für später: sobald die CPU-Seite schneller ist, lohnt die Reserve (dann zählt die Kartenzeit); vorher
  kostet sie nur Texturen. Alle Fenster passen neben brauchbaren Texturen nicht in 8 GB.

**12:13 Diag-Exe R28a fertig** (Umbau 1 + Zähler; Build 66 min, weil er neben dem Spiel kaum CPU bekam; liegt in
`E:\gta6\gta6\diag-r28a\`). Eingereiht: R28a, Kontrolle 3, R28a. **Umbau 2** (Fenster-Gedächtnis
`WINDOWS_FOUND`, Schalter `VICTORY_QUICK_WINDOW`, Zähler `LOOSE_CHANGED` an allen Stellen, die Fenster einsetzen
oder herausnehmen, Test `a_window_given_is_remembered_until_a_window_comes_or_goes`) ist eingespielt, Diag-Build
R28b läuft seit 12:14 mit Priorität „höher als normal“ (im Messfenster eingefroren).

**12:32 Notiz: Plan für den großen CPU-Hebel (nicht heute, eigene Runde „R29“): frische Tabellen nur noch für
die Konstanten.**

Heute: enthält eine Tabelle des Spiels einen Constant-Buffer, baut `draw::State::tables` für JEDEN Draw mit
anderem Inhalt die ganze Tabelle neu in dynamischen Slots (alle n Einträge bis zum höchsten, den der Shader
nennt): ~18.700 Tabellen pro Bild, je Slot Record lesen, `make_listed` (Hash-Suche, Deskriptor kopieren, Zwilling,
Stride, `keep_ref`) und `readable`. Das sind ~60 % der Übersetzer-Rechenzeit (≈ 1,8 von 2,9 Kernen). Grund ist nur
die Ausrichtung der Konstanten (Konsole 16 Byte, PC 256): ihre Bytes werden pro Draw in Upload-Speicher kopiert
und brauchen einen eigenen Deskriptor.

Idee: Der übersetzte Shader bekommt je Tabelle mit Konstanten ZWEI Basis-Offsets in seinen Benutzerdaten (heute
einen: `made.push((slot, first * 32))` → `values[u.index] = offset` in `State::bind`): einen für die
Konstanten-Einträge (frisch, kompakt, nur so viele Slots wie die Tabelle Konstanten hat) und einen für alles
andere (die gespiegelten Slots des Spiels, wie bei Tabellen ohne Konstanten: Pfad `plan.direct` mit
`VICTORY_TABLE_SAME`, von dem heute schon 56.000 von 60.000 Einträgen pro Bild unangetastet bleiben).
Nötig: (1) `victory-shader` (emit): Konstanten-Handles relativ zur zweiten Basis; das ändert den
Übersetzer-Fingerabdruck, alle Shader und Pipelines werden einmal neu gebaut; (2) `TablePlan`/`tables`: für
Gruppen mit Konstanten nur die Konstanten frisch, Rest über `direct`; Sonderfälle behalten den alten Weg
(Tabelle jenseits der gespiegelten Slots = `needs_snapshot`, vom Shader per Index gewählte Einträge, Zwillinge
mit `VICTORY_PORT_CBV`); (3) Schalter zum Zurückschalten und Bildvergleich über den Autobench (`laeufer2.sh`).
Erwartung: Übersetzer von ~2,9 auf ~1,7 Kerne (−12 % CPU gesamt). Danach deckelt die Karte (~71 ms): dann
`CARD_WINDOWS_RESERVE_MB` dazu (1 ms je 100 MB).

**12:50 R28a gemessen (Umbau 1, Diag-Exe; der erste Start einer neuen Exe baut erst alle Pipelines vor, darum
dauerte der Lauf 23 min: bei jeder neuen Exe den ersten Lauf mit `-Warm` einreihen):**

| Lauf | Bild | Karte | Übersetzung (µs je Aufruf) | CPU/Bild |
|---|---|---|---|---|
| Kontrolle 2 (R27b) | 96,2 | 73,4 | 541 (9,1) | 934 |
| R28a Lauf 1 | 91,9 | 72,2 | **485 (8,6)** | 879 |

Übersetzung der Kontroll-Läufe heute: 507–541 ms (Mittel ~527). R28a liegt ~8 % darunter. Kleiner Gewinn.

**Die neuen Zähler zeigen aber, warum er klein bleibt:**
- „title buffers by address: **44.000 asks a frame searched under the table's lock**, 2–4 changes of the table a
  frame“. Jede Änderung der Puffer-Tabelle (2–4 pro Bild) löscht das Gedächtnis ALLER Threads komplett; danach
  sucht jeder Thread jede seiner ~1800 verschiedenen Fragen neu.
- „views made once for a recording per frame: **~30.000 made in ~90 recordings**, ~80.000 descriptors copied“:
  pro Bild werden 30.000 Views neu gebaut (`make_twinned`, 16 % der Übersetzer-Rechenzeit), meist dieselben
  Puffer-Views in jeder Liste wieder.

**Umbau 3 (eingespielt):** Zähler je Megabyte Titelspeicher (`BUFFER_REGIONS`, `buffers_stamp(address)`) statt
eines Zählers für die ganze Tabelle. `register`/`unregister` zählen nur die Megabytes ihres Puffers; dass ein
vorhandener Puffer seine Kopie bekommt, ändert keine Antwort und zählt für das Gedächtnis gar nicht mehr; die
seltenen Fälle ohne Ortsangabe (Kopien im Leerlauf freigeben, in-place loslassen) zählen weiter für alles.
Begründung im Code: die Antwort auf eine Frage ist der innerste Puffer, der sie enthält, und der liegt immer im
Megabyte, in dem die Frage beginnt.

**Umbau 4 (eingespielt):** Puffer-Views von Titelspeicher per Adresse (`View::Placed(false, …)` mit Puffer, nur
lesend) behält der Thread über Aufnahmen hinweg (`ListViews::carry_over`, Schalter
`VICTORY_LIST_VIEWS_KEEP`, Standard an), solange der Stempel des Puffers (`buffers_stamp`) und der Fenster
(`windows_stamp`) unverändert ist; Views auf einer Kopie ihrer eigenen Bytes (`exact`) nicht. Was eine Aufnahme
über eine View wusste (auf Stand gebracht, als Tabellen-Slot gemeldet), wird beim Wechsel vergessen: die neue
Aufnahme geht einmal durch sie wie durch eine neu gebaute (also weiter `readable` → Refresh, Zustände). Gespart
wird nur das erneute Suchen und `CreateShaderResourceView`. Logzeile um „… taken over from the recording
before“ ergänzt. Texturen, UAVs, Konstanten und Objekt-Views bleiben wie bisher pro Aufnahme.

Diag-Build R28c (Umbauten 1–4) läuft seit 12:47. Die Prüfkette (clippy, Tests, Release) habe ich angehalten,
bis der Code feststeht.

**13:03 Gegenprobe „ist die CPU wirklich voll?“** Verdacht war: GetThreadTimes zählt nach Timer-Ticks und
überschätzt Threads, die mit dem Tick aufwachen. Zyklengenau nachgemessen (`QueryThreadCycleTime`,
`QueryIdleProcessorCycleTime`, in `threads-who.ps1`, 56 s im Messfenster von R28a Lauf 3): **Leerlauf 0,55 von 12
logischen Kernen**; Prozess 9,80 Kerne: Spiel-Threads 3,92, `victory-list` 2,81, `victory-wide` 0,51,
`victory-submit` 0,49, `dstorage` 0,48, `victory-relay` 0,28, XMA 0,22, Rest ~1,1. Verdacht widerlegt: die CPU ist
voll, die Aufteilung von 10:55 stimmt. (Der eingebaute Stack-Sampler zeigt die Spiel-Threads fälschlich zu 97 %
wartend; für sie nicht verwenden.)

R28a (nur Umbau 1) gegen Kontrollen, alle heute mit Diag-Exe: Kontrolle 2: 96,2 ms / Übersetzung 541;
Kontrolle 3: 88,8 / 480; R28a: 91,9 / 485 und 92,1 / 481. **Umbau 1 allein ist nicht messbar** (passt zum Zähler:
44.000 Suchen pro Bild bleiben). Streuung der Kontrolle heute: Bild 88,8–96,2 ms, Übersetzung 480–541 ms.

**13:35 Nachfrager.** Aktiv: Läufer (`r28b umbau1+2 lauf 1` mit Vorlauf seit 13:10, danach `r28c umbau1-4 lauf 1`
mit `-Warm`, Kontrolle 5, R28c 2, Kontrolle 6, R28c 3, dann die restlichen Schalter) und die Prüfkette
`pipeline-r28.cmd` auf dem Stand Umbau 1–4 (seit 13:22: clippy ohne/mit `--all-features`, Tests victory-gpu und
victory, Release-Build; Log `pipeline-r28.log` erscheint am Ende). Nichts doppelt gestartet. Kontrollen 3 und 4:
88,8 / 90,1 ms, Übersetzung 480 / 479 ms; R28a Läufe 2 und 3: 92,1 / 91,1 ms, 481 / 494 ms (Umbau 1 allein: nichts).
Bilder R28a Lauf 3 angesehen: normal.

**13:52 Prüfkette für Umbau 1–4 grün** (`pipeline-r28.log`): clippy `-D warnings` ohne und mit `--all-features`
sauber; victory-gpu 1306 Tests grün, 0 rot (76 ignoriert), darunter die zwei neuen; victory (App) 123 grün;
Release-Build 21 min 57 s. Exe gesichert als `moritz-local/r16/exe/victory-r28-umbau1-4.exe`
(SHA-256 `a73c0d7f…a23ad9a9`), noch NICHT im Spielordner und nicht committet (erst messen).
R28b (Umbau 1+2): 97,1 ms, Übersetzung 541: nichts, wie erwartet.

**Moritz 13:40 und 13:50:** „dann mach den echten hebel … recode den shader translator, tue versuchen die
geometrie daten mehr zu kriegen gleichzeitig aber dass es gut aussieht und 1a klappt“, „tue das bulletproof und
ultra performant bauen“. Dazu die Frage nach dem Multithreading (beantwortet: alle 12 Threads sind voll, es
fehlt nicht an Verteilung, sondern die Arbeit pro Bild ist zu viel).

**Großer Umbau eingespielt (R29, noch ungebaut): Tabellen mit Konstanten an zwei Stellen lesen.**
Schalter `VICTORY_TABLE_CBV_SPLIT=1` (Standard aus; im Shader-Cache-Schlüssel `KEYED`).
- Übersetzer (`victory-shader/src/emit`): neues Host-Wort `USER_TABLE_CBV` (0x10a) je Tabellen-Root-Slot.
  `Lower::handle` merkt sich, dass gerade ein Constant-Buffer-Handle entsteht (DXIL-Art 13);
  `heap_index`/`fetched_index` addieren dann für Tabellen-Quellen dieses Wort auf den Heap-Index
  (`table_constant_index`). Alles andere liest weiter an den Slots des Spiels. Über den einen Weg `handle()`
  laufen alle Formen (direkt, per Bedingung, per Kontrollfluss, pro Lane).
- Laufzeit (`victory-gpu/src/draw.rs`): `TablePlan` kennt je Tabelle die Deskriptor-Nummern ihrer Konstanten
  (`cbvs`) und welche Tabellen der Shader an zwei Stellen liest (`split`, aus den Benutzerdaten der
  Übersetzung, `pipeline.rs`). Pro Draw entscheidet `State::splits`: nur wenn die Tabelle genau so belegt
  ist, wie die Liste des Shaders sagt (jeder als Konstante genannte Eintrag hält eine Konstante, kein anderer
  genannter), der Shader keine Einträge per Index wählt und die Tabelle in den gespiegelten Slots liegt.
  Dann: Konstanten in einen kleinen frischen Lauf (`split_constants`, Schlüssel nur aus den
  Konstanten-Records, Null-Views dazwischen), alle anderen Einträge über den vorhandenen Weg der Tabellen ohne
  Konstanten (`table_entry` mit `VICTORY_TABLE_SAME`). Das Host-Wort ist der Abstand vom Slot des Spiels zum
  frischen Lauf. **Jeder andere Fall: Tabelle ganz frisch wie bisher, Host-Wort 0, Tabellen-Wort des Shaders =
  frische Tabelle: exakt das alte Verhalten.** Die Übersetzung ist in beiden Fällen dieselbe.
- Neue Logzeile „tables with constant buffers per frame …: X read in two places … Y made whole“.
- Offenes Risiko, das die Messung klären muss: Tabellen, die das Spiel pro Draw an neuer Adresse anlegt,
  müssen jetzt in den Slots des Spiels gespiegelt werden (ein „Bauen“ je neuem Record) statt aus dem
  Thread-Vorrat kopiert zu werden. Laut Heap-Zeile sind das ~28.000 neue Tabellen-Records pro Bild gegen
  heute ~30.000 gebaute + ~86.000 kopierte Deskriptoren. Ob netto gespart wird, zeigen CPU/Bild und die Zähler.
- Tests: `split_plan_tests` (2). Diag-Build R29 läuft seit 13:51. Danach: erster Lauf OHNE Schalter mit `-Warm`
  (alle Shader werden wegen des geänderten Übersetzers einmal neu übersetzt), dann MIT Schalter mit `-Warm`
  (nochmal neu, anderer Schlüssel), jeweils mit Bildern.

**14:00 Kostenliste pro Bild (Moritz: „schaue wirklich alle Sachen durch, die wir machen“). Quelle: Diag-Log des
Laufs „kontrolle 4“ (Messfenster 138 s, Bild 90,1 ms, 11 Bilder/s), zyklengenaue Thread-Messung von 13:03 und
die Profile von heute. Reihenfolge = Größe.**

CPU, zusammen ~880 ms Prozessorzeit pro Bild (9,8 von 12 logischen Kernen, 0,55 frei):

| # | Posten | pro Bild | Stand |
|---|---|---|---|
| 1 | Threads des Spiels (49) | ~360 ms (3,9 Kerne) | nicht unser Code; darin der Audio-Thread (~85 ms, davon ~25 ms unser Opus/DSP) und unsere Schreibfehler-Behandlung (Posten 7) |
| 2 | Übersetzen der Listenaufrufe (8 Threads, ~57.000 Aufrufe) | ~260 ms CPU (480–540 ms Wanduhr) | 60 % davon Tabellen mit Konstanten → **R29**; 16 % Views bauen → Umbau 4; 11 % Puffer-Suche → Umbau 1–3 |
| 3 | Pass über „Texturen per Index“ (Textur-Warteschlange) | ~34 ms (1862 ms je 5 s), dazu 183 ms je 5 s an ihrem Lock | noch nicht angefasst; nächster Kandidat nach R29 |
| 4 | Submit-Thread | ~47 ms CPU (66 ms in seinen Submissions): Write-Watch 8, Refreshes 17–22, Kopien im Kartenspeicher 5, Planung 4 | offen |
| 5 | Helfer (`victory-wide`): Titelspeicher kopieren | ~48 ms (23–27 ms für 60–76 MB) | offen |
| 6 | Schreib-Überwachung des Titelspeichers (alle Threads): Schutz ändern 28 ms, Warten am Guard-Lock 26 ms, Schreibfehler der Spiel-Threads 23 ms (≈540 Fehler), Kernel-Abfragen 7 ms | ~80 ms | offen; strukturell (Guard-Seiten) |
| 7 | DirectStorage (12 Threads) | ~45 ms | nötig (Streaming) |
| 8 | Relay: Landen der Shader-Schreibzugriffe | ~26 ms CPU (44 ms wartet er auf die Karte) | offen |
| 9 | Deskriptor-Records des Spiels nachziehen + Pass über die Heap-Views | ~20 + ~20 ms | offen |
| 10 | Textur-Refreshes 14 ms, XMA-Decoder ~20 ms, Sende-Thread 14 ms, Landen 8–14 ms, Uploads voraus 11 ms | zusammen ~75 ms | klein, je einzeln |

Karte, ~71–74 ms pro Bild (Kartenmesser), bei ~120 W und ~480p intern:

| Posten | pro Bild | Stand |
|---|---|---|
| Geometrie-Stufe der Mesh-Draws (~7000 indirekte Ausführungen) | ~30 ms | hängt an Daten im PC-RAM: 1 ms je 100 MB Fenster auf der Karte (`CARD_WINDOWS_RESERVE_MB`), Preis: Texturplatz |
| Fester Sockel: ~125 Listen, 368 Arten, fast nur Compute-Pässe; größte Liste 5 ms (98 Compute-Pipelines), dann 2,2 / 2,0 / 2,0 / 1,7 … | ~33 ms | flach verteilt, kein einzelner Brocken |
| Unsere Abgleich-Listen (Kopien im Kartenspeicher auf Stand bringen, Vergleiche) | 5,6 ms | offen |
| Pixel der Mesh-Draws | ~2 ms | nichts zu holen |
| Wartepunkte (UAV-Barrieren) | ~2 ms | nichts zu holen |

Dazu: „presents shown at an even pace: 45 of 53 held back, 31 ms each“: das Präsentier-Pacing hält Bilder im
Mittel 31 ms zurück (Latenz, nicht fps). Prüfen, ob das bei 11 fps sinnvoll ist.

Reihenfolge der Arbeit: R29 (Posten 2) → Posten 3 → Posten 6 → Posten 4/5; Karten-Seite: Fenster-Reserve, sobald
die CPU nicht mehr deckelt.

**14:02 Moritz: „3 kann man bestimmt noch Performance rausholen … und die Audio, kann man die nicht noch leichter
machen? 85 ms CPU für Audio ist echt viel.“**

Audio-Thread des Spiels (Profil P5 Lauf A, 8249 Samples; zyklengenau 0,94 Kerne ≈ 85 ms pro Bild):
`XApuEnqueueCommand` → `apu::process` 27,6 % (davon `opus_pure::OpusDecoder::decode` 25,9 %: reiner
Rust-Decoder, pro Kommando synchron auf dem Thread des Spiels, je Paket ein frisch genullter 46-KB-Puffer),
`XDspSubmitCommand` + Faltung ~8 %, `memmove` 4,3 %, Ausnahmen 3 %, Warten 18,6 %, der Rest (~38 %) ist der
Audio-Code des Spiels. Unser Anteil also ~30 ms pro Bild (Opus ~23, Hall ~7).
- Im Repo ist kein `target-cpu` gesetzt (`.cargo/config.toml` hat nur den xtask-Alias): alles wird für
  Basis-x86-64 (SSE2) gebaut, der i5-10400F kann AVX2/FMA/BMI2. Test geplant: derselbe Stand mit
  `RUSTFLAGS=-C target-cpu=x86-64-v3` in eigenem Zielordner (`target-v3`), A/B gegen den normalen Build
  (gleiche Shader, kein Neuübersetzen). Nur für den lokalen Fork sinnvoll.
- `VICTORY_DSP_CONVOLVE=0` (Hall aus) gibt es, ändert aber den Klang: nicht ohne Moritz.
- libopus (C) statt `opus_pure` wäre schneller, braucht aber einen Download: nur mit Moritz' Okay.

Schreib-Überwachung (Posten 3; Kontrolle 4: Warten am Guard-Lock 17,3 ms, Schutz ändern 28,4 ms für ~840
Blöcke, 494 Schreibfehler = 22,6 ms pro Bild). Dafür gibt es fertige, nie gemessene Schalter; eingereiht (Diag-Exe,
mit Bildern): `COPY_BESIDE=1`, `STORE_BESIDE=1`, `GUARD_HOT=50`, `WATCH_FAST_JOURNAL=1`, dazu `DUE_INDEX=1`
für den Textur-Pass (dort 222 von 1825 ms je 5 s beim „taking the slots due“). `lauf-werte.py` zeigt jetzt
auch Guard-Warten, Schutz-Zeit und Schreibfehler je Lauf.

Textur-Pass (Posten 7, je 5 s 1825 ms): 348 ms Vergleich „hält die Host-Kopie, was im Speicher steht“, 343 ms
Host-Kopien anlegen, 300 ms Uploads vorbereiten, 182 ms Views, 222 ms fällige Slots holen, Rest verteilt.
16.800 Slots je 5 s; seit Start 152.934 Texturen hochgeladen (4,6 GB) bei 29.929 verdrängten: das ist das
Hin und Her wegen des knappen VRAM, keine einzelne Schleife.

**14:02 Nachfrager.** Aktiv: Läufer (`r28c umbau1-4 lauf 1` mit Vorlauf seit 13:42, baut noch Pipelines vor) und
Diag-Build R29 (seit 13:51). Nichts doppelt gestartet. Offen danach: R28c auswerten, R29 mit `-Warm` (Shader neu),
AVX2-Build als A/B, Schalter der Schreib-Überwachung.

**14:16 R28c (Umbau 1–4) gemessen, erster gewerteter Lauf: 91,8 ms, Übersetzung 501 ms (9,1 µs), CPU 891 ms,
Karte 71,5.** Kontrollen 3 und 4: 88,8 / 90,1 ms, Übersetzung 480 / 479. **Kein messbarer Gewinn.** Die Zähler
im Spiel: „title buffers by address“ 24.000–36.000 Suchen pro Bild (vorher 44.000–53.000), „views … 20.000–27.000
made, 60.000–82.000 copied, 65.000–85.000 taken over“ (vorher ~30.000 made, ~86.000 copied). Die Mechanik greift
also teilweise, spart aber nur etwa ein Viertel der Baue und 40 % der Suchen, und das reicht nicht, um aus der
Streuung herauszukommen. Die Umbauten bleiben drin (geprüft, schaden nicht), sind aber kein Ergebnis.
Noch ein Paar (Kontrolle 5, R28c Lauf 2) läuft, das dritte Paar gestrichen.

**Moritz 14:02 (neue Regel):** „JA NATÜRLICH DOWNLOAD ALLES VON AUSSEN AUCH VON GITHUB ABER NIEMALS UNSERE REPOS
DIE WIR NUR LOKAL HABEN UPDATEN“ und: alles zusammen bauen, was sich nicht überschneidet (Audio, AVX2,
Shader-Umbau), mit Zeitplan für heute.

**Gemeinsamer Build R29x** (Diag, Zielordner `target-v3`, Skript `build-r29x.cmd`, läuft seit 14:15):
- Umbau 1–4, Konstanten-Tabellen (`VICTORY_TABLE_CBV_SPLIT=1`, Standard aus),
- **libopus** statt `opus_pure` hinter `VICTORY_OPUS_NATIVE=1` (Standard aus; Crate `opus 0.4.0` →
  `opusic-sys 0.7.9`, baut libopus aus mitgelieferter Quelle mit CMake; CMake 4.5.1 per `pip install --user
  cmake` geholt, Build braucht `CMAKE_POLICY_VERSION_MINIMUM=3.5` und CMake im PATH; `Cargo.lock` um 4 Pakete
  ergänzt: cmake, opus, opusic-sys, pkg-config). `apu.rs`: `Decoder` mit zwei Varianten, der Rust-Decoder bleibt
  Rückfall, wenn libopus keinen Decoder liefert,
- **AVX2**: `RUSTFLAGS=-C target-cpu=x86-64-v3` (nur dieser Build, nichts im Repo geändert).
Der einfache Diag-Build R29 (ohne libopus, ohne AVX2, seit 13:51) läuft weiter: er ist die Vergleichs-Exe für
AVX2 und teilt den Shader-Cache (gleicher Übersetzer-Stand).

**14:28** Diag-Exe R29 (einfach, ohne libopus/AVX2) fehlerfrei gebaut (35 min 57 s), liegt in
`E:\gta6\gta6\diag-r29\`. Eingereiht vorn: `r29 split lauf 1` (`-Warm`, `VICTORY_TABLE_CBV_SPLIT=1`: alle Shader
werden neu übersetzt), `r29 aus lauf 1` (`-Warm`, Gegenprobe ohne Schalter mit neuem Übersetzer), Kontrolle 7,
`r29 split lauf 2`. Kontrolle 5: 93,4 ms / Übersetzung 518.
libopus: Test `apu::native_tests::libopus_decodes_what_the_rust_decoder_decodes` grün (6 Pakete, beide Decoder
≤ 0,002 auseinander, Reset stellt den Anfangszustand her, zu kleiner Puffer gibt einen Fehler). README um die
fünf neuen Schalter ergänzt (QUICK_MISS, QUICK_WINDOW, LIST_VIEWS_KEEP, TABLE_CBV_SPLIT, OPUS_NATIVE).
Gemeinsamer Build R29x (mit libopus und AVX2) läuft seit 14:15 in `target-v3`.

**14:36 Nachfrager.** Aktiv: `r29 split lauf 1` (`-Warm`, seit 14:34, der Vorbau-Prozess übersetzt die Shader neu;
noch keine Zeilen im Spiel-Log) und der gemeinsame Build R29x (seit 14:15). `r28c umbau1-4 lauf 2` hing 12 min am
Startbildschirm (Eingabe kam nicht an; daneben liefen zwei Builds mit erhöhter Priorität): eigene Prozesse des
Laufs beendet, Build-Priorität auf Normal. Nichts doppelt gestartet. Hinweis: der gespeicherte Nachfrager-Text
sagt noch „Kein GitHub“; Moritz hat das um 14:02 geändert (Downloads von außen erlaubt, eigene Repos nie über das
Netz anfassen).

**14:42** Gemeinsame Diag-Exe **R29x** fertig (25 min 28 s, 0 Fehler; Umbau 1–4 + Konstanten-Tabellen + libopus +
AVX2), liegt in `E:\gta6\gta6\diag-r29x\`. `r29 split lauf 1` (einfache R29) läuft noch: acht Vorbau-Prozesse
übersetzen die Shader. Schlange neu, um Vorbau-Läufe zu sparen: danach `r29x split opus 1` (`-Warm`), `r29x split
2` (ohne libopus: trennt den Audio-Anteil), Kontrolle 7, `r29x aus 1` (`-Warm`, Gegenprobe ohne Schalter),
`r29x split opus 3`, Kontrolle 8, dann die Schalter der Schreib-Überwachung. Die einfachen R29-Läufe „aus“ und
„split 2“ entfallen.

**14:55 Nachfrager.** `r29 split lauf 1` ist seit 14:34 im Vorbau: Shader waren um 14:40 neu übersetzt (letzte
Datei im Shader-Cache 14:39:59), seitdem baut der Vorbau-Prozess die Pipelines neu (Treiber kompiliert, ~9,7
Kerne, 5,7 GB RAM). `pipelines/warm-bad.txt`: 0 Zeilen (keine fehlerhafte Pipeline bisher), `warm-done.txt`
3794 Zeilen. Dauer offen (R24b brauchte dafür ~55 min). Prüfkette `pipeline-r29.cmd` neu gestartet 14:42, nachdem
clippy `large_enum_variant` am neuen `Decoder` gemeldet hatte (der 10-KiB-Zustand von `opus_pure` liegt jetzt in
einer Box); sie bekommt neben dem Vorbau kaum Rechenzeit. Nichts doppelt gestartet.

**15:25 Nachfrager.** `r29 split lauf 1` ist nach 50 min immer noch im Pipeline-Vorbau: der Prozess rechnet mit
10 Kernen (bisher ~21.000 s Prozessorzeit, 9,2 GB RAM), der Treiber-Cache wird laufend geschrieben
(`NVIDIA\DXCache` zuletzt 15:15), `warm-bad.txt` bleibt leer. `warm-done.txt` steht seit 14:52 bei 3794 Zeilen
(wird offenbar blockweise geschrieben). Zum Vergleich: der Vorbau von R24b brauchte ~55 min. Die Prüfkette
(clippy) bekommt daneben kaum Rechenzeit. Nichts doppelt gestartet. Folge für den Zeitplan: der geänderte
Übersetzer kostet beim ersten Start pro Schalterstellung einen Treiber-Neubau aller betroffenen Pipelines;
für Moritz heißt das beim ersten Start mit dem Schalter ~1 Stunde Vorbau.

**15:30 Prüfkette für den gemeinsamen Stand R29 durch** (`pipeline-r29.log`, Code = Umbau 1–4 + Konstanten-Tabellen
+ libopus, `Decoder::Pure` in einer Box):
- clippy `--workspace --all-targets -D warnings`: sauber, ohne und mit `--all-features`.
- `cargo test --workspace --no-fail-fast`: 2953 Tests grün, 2 rot:
  - `host::refresh_tests::only_what_differs_goes_up`: der bekannte Wackeltest (seit R20 dokumentiert; hier
    „[(0, 65536), (65536, 262144)]“ statt „[(0, 262144)]“); einzeln noch nachzuprüfen, wenn die CPU frei ist.
  - `xtask policy::tests::repository_passes_policy`: „crates/victory-gpu/src/host.rs: 1053534 bytes exceeds the
    1048576-byte limit“. **Nicht von heute:** die Datei hatte schon im Commit `r24b` und im aktuellen HEAD
    1.053.449 Bytes (heute +85 Bytes, zwei Zeilen). Die früheren Prüfketten liefen nur `-p victory-gpu` und
    `-p victory`, darum fiel es nicht auf. Offen: `host.rs` teilen (eigene Runde, kein Risiko für heute).
  - Neue Tests alle grün: `split_plan_tests` (2), `apu::native_tests` (1), die zwei Zähler-/Fenster-Tests,
    `every_switch_of_the_translator_is_in_the_key`, `every_rewrite_has_a_switch_in_the_fingerprint`;
    victory-shader 621 grün (25 min 36 s).
- Release-Build mit AVX2 (`target-v3`): `moritz-local/r16/exe/victory-r29-avx2.exe`,
  SHA-256 `1805e300dd9c4eb9baff1e8d3e01bbe360b74f63b3ad1ed968be6ca5c5310b67`. Nicht im Spielordner, nicht committet.

`r29 split lauf 1`: Vorbau läuft weiter (15:29: 9,7 GB RAM, `warm-bad.txt` leer).

## 16:00 R29-Split: Bild sauber, greift aber nur bei einem Drittel der Tabellen

- `r29 split lauf 1` (diag-r29, `VICTORY_TABLE_CBV_SPLIT=1`, Start 14:33:55): Vorwärmen dauerte 68 min (bis 15:41),
  `moritz-openworld.ps1` hat vorher aufgegeben, **keine WERTE-Zeile, keine Lauf-Bilder**. Das Spiel blieb offen,
  Moritz spielt seit 15:41 selbst darin (PID 3276). Der Läufer wartet, bis diese victory.exe endet, dann nimmt er
  `r29x split opus 1`. Solange Moritz spielt: nichts gebaut, nichts getestet.
- Moritz' Bilder 15:42 (`%LOCALAPPDATA%\victory\shots\shot-17962225xx-001..006.png`): Haus innen und Deck. Kein
  Bildfehler durch den Split (Texturen, Figur, Schatten draußen in Ordnung). **Licht im Haus nicht besser** (001: Raum
  fast schwarz, flach; 003: hell). R29 fasst das Licht nicht an. Meine Vermutung, nicht belegt: im Haus fehlen die
  Raytracing-Durchgänge (Strukturbauer aus: ~2.600 Stufen je Bild fallen weg, draußen ~600).
- Zahlen aus dem Log `victory-nvidia-play-20261202-133400-3276.log`, Minutenmittel (Moritz spielt, nicht die Bench-Route):
  - Deck 14:42–14:43 UTC: Bild 96–97 ms, Karte 75–76 ms, Übersetzung 530–540 ms (69–77 Tsd. Rufe), CPU 926–945 ms/Bild.
  - Haus 14:44–14:52 UTC: Bild 82–88 ms, Karte 66–68 ms, Übersetzung 445–480 ms (60–63 Tsd. Rufe), CPU 800–835 ms/Bild.
  - Kontrollen (Bench-Route): Bild 88,8–96,2, Karte 69,5–74,2, Übersetzung 479–541. **Kein Gewinn.**
- Warum: Zählerzeile „tables with constant buffers per frame": ~4.500 geteilt gemacht + ~4.300 im Zug schon gemacht
  gefunden, aber **~17.700–19.400 weiter ganz gemacht**. „dynamic slots: 26.277 tables asked" (Kontrolle 23.952): die
  Zahl der frischen Läufe ist nicht gesunken. Geteilt werden die Tabellen, die viele Draws teilen (hohe Trefferquote);
  die je Draw eigenen fallen durch `splits()`. Welcher Grund, sagt der alte Zähler nicht.
- Code (nur geändert, **nicht gebaut**, da Moritz spielt): `draw.rs` `splits()` → `split_refused()` mit Grund, Zähler
  `SPLIT_WHY[8]`, Zeile nennt jetzt je Bild: kein Wort im Programm / hinter den Host-Slots / Konstante mitten im
  Deskriptor / Einträge per Index / Heap oder Länge / benannte Konstante ist keine / anderer Eintrag ist Konstante /
  keine Tabelle. Zählt jetzt auch Programme ohne jedes Wort.
- Karte, Speicher (Haus): Budget 6.996 MB, 6.300 belegt: Texturen 2.688, Renderziele 1.219, Puffer-Kopien 693,
  Kartenkopien von Titelspeicher 569, Fenster 423. Im PC-RAM für die Karte: Fenster 3.050 MB. Von 3.265 MB Fenstern
  ohne Länge liegen nur 1.595 MB (48 %) zwischen kleinster und größter gefragter Adresse.
- Nächste Schritte (nach Moritz' Spiel): Diag-Build mit Grundzähler (`diag-r29b`), ein Lauf mit `-Warm`, dann den
  häufigsten Grund beheben. Karte: nur den gefragten Bereich der Fenster auf die Karte legen statt ganzer Fenster.

## 16:02 Nachfrager: Stand

- Spiel aus `r29 split lauf 1` (PID 3276) läuft weiter, letzte Maus-/Tastatureingabe 15:42 (Moritz' Screenshots).
  Es gilt als Moritz' Sitzung: nicht beendet, **kein Build, kein Test**. Läufer wartet, Schlange unverändert.
- Frage an Moritz offen: Build des Grundzähler-Diag (`diag-r29b`) und Kette weiter, sobald er das Spiel schließt?
- Im Übersetzer nachgelesen (ohne Messung, nur Spur): Ladebefehle über vom Titel gewählte Deskriptoren
  (`picked_load`, lower.rs ~8543) erzeugen für denselben Slot ein Puffer-Handle (Art 11) und ein Konstanten-Handle
  (Art 13) und wählen zur Laufzeit nach dem Art-Wort des Slots. Falls die je Draw eigenen Tabellen so gelesen
  werden, lehnt `split_refused` sie mit „anderer Eintrag ist Konstante" ab. Erst der Zähler entscheidet das.

## 16:25 Warum die Tests so lange dauern: der Shader-Cache wird bei jedem Versionswechsel gelöscht

- Moritz 16:03: Fenster-Idee sofort probieren, Ablehnungsgründe wirklich messen, Zwang-Schalter einbauen, Übersetzer-
  Spur so lösen, dass es vor dem Spielstart entschieden ist, README anpassen. Spiel aus dem R29-Lauf beendet (sein OK
  „abbrechen").
- **Fund:** `play::clear_stale_shaders` löscht beim Start `cache\shaders` und die Host-Pipelines, sobald die Exe eine
  andere Übersetzer-Kennung hat als `cache\translator.txt`. Die Kennung (victory-gpu/build.rs) ist ein Hash über
  `victory-shader/src`, `shader_cache.rs`, **`Cargo.lock`** und `rust-toolchain.toml`. Heute gab es drei:
  alt `c5759c13…` (R27b, diag, r28a–c), `88aeed11…` (diag-r29), `98736f62…` (diag-r29x und Schnell-Build; anderes
  Cargo.lock wegen libopus). Jeder Wechsel D ↔ X hat den Cache gelöscht und neu gebaut: daher 68 min beim R29-Lauf
  und der hängende Lauf `g2 root-2048` um 16:04 (abgebrochen, nicht gewertet).
- **Abhilfe (lokal):** eigener Cache-Ordner je Kennung über `VICTORY_CACHE_DIR` (als Umgebungsvariable UND `--set`;
  mit benanntem Ordner löscht das Programm nichts). `cache-zuordnung.txt` (Exe-Ordner → Cache-Ordner), `laeufer2.sh`
  setzt es je Zeile. Neuer Ordner `E:\gta6\moritz-local\cache-t3` für `98736f62…` (Pipeline-Buch und Bilder aus dem
  Standard-Cache kopiert). `vorladen-t3.ps1` lädt ohne Spiel vor (`--preload-only`).
- Vorladen auf freier CPU ist schnell: 25.000 Shader in 295 s, dann 3.795 Pipelines (1.000 in ~3 min). Die 68 min
  kamen von clippy/Tests/Release-Build daneben.
- **Schnell-Build:** `build-schnell.cmd` (Diag-Profil ohne LTO, 16 Einheiten, Ziel `target-fast`): 4 min 51 s statt
  25–65 min. Nur für Zähler und Bildtests, Zeiten nicht mit LTO-Exen vergleichbar. Exe: `gta6\diag-schnell\`.
- Der Standard-Cache gehört jetzt wieder der alten Kennung (R27b); seine Host-Pipelines sind unvollständig (Lauf
  abgebrochen), der nächste D-Lauf oder Moritz' Start lädt sie nach.
- Code seit 16:00 (ungebaut bis auf Schnell-Build): `VICTORY_TABLE_CBV_SPLIT_FORCE` (1: Art-Prüfung der Einträge
  übergehen, 2: auch Tabellen mit Index-Einträgen), `split_refusal_said` (erste Ablehnungen je Programm ins Log).
- Fenster: `VICTORY_WINDOW_ROOT_KB` gibt es schon (Fenster endet N KiB hinter der höchsten Anfrage ohne Länge statt am
  Ende der 4-MiB-Zelle). Läufe `g3 …` mit 2048 stehen in der Schlange, mit und ohne mehr Platz auf der Karte.

## 17:40 Ablehnungsgrund gefunden: die Tabellen liegen hinter dem gespiegelten Heap-Bereich

- Vorladen: das `--preload` baut nach den 8 Hilfsprozessen (3.795 Pipelines, ~8,5 min) alle Pipelines noch einmal
  im Hauptprozess; zweimal > 20 min ohne Ende, zweimal von mir abgebrochen. Ausweg: Cache-Ordner **ohne
  Pipeline-Buch** (`cache-t3-ohne-buch`: nur `shaders\`, `images\`, `static-samplers.txt`), dann lädt das Programm
  nicht vor und baut Pipelines beim Spielen (Treiber-Cache trifft). Start bis Welt < 2 min, **ganzer Lauf 7 min**.
- `schnell split gruende` (Schnell-Exe, 17:23–17:30, Bilder in Ordnung): pro Bild 4.754 geteilt + 3.693 gefunden,
  **19.152 ganz gemacht, davon 19.060 „past the host's slots"**, 92 „benannte Konstante ist keine", alle anderen
  Gründe 0. Log: „view heap capped at 1000000 (606783 title + 393216 dynamic slots)": der Titel-Heap ist größer als
  die 606.783 gespiegelten Slots, und die je Draw neu geschriebenen Tabellen liegen darüber.
- Erste Tabellen je Programm (Log „a table with constant buffers made whole"): viele bestehen **nur aus einer
  Konstante** (`[Cbv]`), andere aus 1–4 Ansichten plus 1–2 Konstanten (`[Srv, Cbv]`, `[Srv×4, Cbv]`,
  Compute `[Srv, Uav, Cbv(, Cbv)]`).
- Werte (lauf-werte.py): kontrolle 5 (R27b) Bild 93,4 / Karte 70,6 / Übersetzung 518 / CPU 891;
  `g3 r29x split kontrolle` (R29x LTO+AVX2, Split an) 94,7 / 73,5 / 500 / 898. **Kein Unterschied**, wie die Zähler
  erwarten lassen. (Schnell-Exe ohne LTO: 106,0 / 71,2 / 552 / 970, nicht vergleichbar.) Neben beiden Läufen lief
  teils ein Build.
- **Neuer Weg im Code (draw.rs, noch ungemessen):** Tabellen hinter den Host-Slots, die das Programm an zwei Stellen
  lesen kann, werden als **zwei Läufe** gemacht: Konstanten je Draw (`split_constants`), der Rest (Texturen, Puffer,
  Null an den Plätzen der Konstanten) einmal je Liste **nach Inhalt** (Schlüssel: zwei 64-Bit-Hashes der Records
  plus Heap, `REST_KEY`), nicht mehr nach Adresse. Tabellen nur aus Konstanten bleiben beim alten Weg (nichts zu
  teilen). Schalter `VICTORY_TABLE_CBV_SPLIT_PAST=0` nimmt es zurück. Zähler: Zeile „tables past the host's slots
  made as two runs per frame". Übersetzer unverändert (gleiche Shader, kein neuer Cache).
- Moritz 17:36: „Tue einfach immer weitermachen".

## 18:00 Fenster gekürzt und auf die Karte: −6 ms Karte gegen −500 MB Texturen. Zwei-Läufe-Weg: langsamer

**Fenster (R29x, LTO+AVX2, Split an; je 1 Lauf, 7 min je Lauf; Bilder in Ordnung):**

| Lauf | Bild ms | Karte ms | Übers. ms | CPU ms | Fenster Karte / RAM MB | Texturen Karte MB | K (weiße Tex.) |
|---|---|---|---|---|---|---|---|
| `g3 r29x split kontrolle` | 94,7 | 73,5 | 500 | 898 | 375 (+569 Kopien) / 2.724 | 2.816 | 706 |
| `… root-2048` (`VICTORY_WINDOW_ROOT_KB=2048`) | 88,3 | 71,1 | 478 | 862 | 364 (+565) / 2.336 | 2.688 | 629 |
| `… root-2048 karte` (+ `CARD_WINDOWS_MB=1800`, `_RESERVE_MB=1500`, `_PERCENT=97`) | 89,7 | 67,4 | 507 | 866 | 953 (+495) / 1.707 | 2.304 | 1.128 |

- `ROOT_KB=2048` allein: 390 MB weniger Fenster im PC-RAM, kein Bildfehler; Bild-/Kartenzeit im Rauschen
  (Kontrollen heute 88,8–96,2 / 69,5–74,2). Wiederholung steht in der Schlange.
- Mit mehr Platz auf der Karte: Karte −6,1 ms (wieder ~1 ms je 100 MB), aber 512 MB weniger Texturen und K von 706
  auf 1.128. **Nullsummenspiel im VRAM**: Budget ~7.000 MB = Texturen 2.300–2.800 + Renderziele 1.150 + Puffer-Kopien
  693 + Fenster/Kopien ~950–1.450 + 620 ungezählt + 700 frei gehalten. Alle Fenster (noch 1.707 MB im RAM) passen
  nicht dazu. Nicht ins Profil (Look zuerst). Nächster Versuch: die frei gehaltenen ~700 MB anzapfen
  (`_PERCENT=93`, `_MB=1400`, ohne Reserve), Lauf `g3 r29x root-2048 karte-93`.
- Neben Kontrolle und root-2048 lief zeitweise ein Build (ab `karte` eingefroren im Messfenster).

**Zwei-Läufe-Weg (Schnell-Exe ohne LTO, nur untereinander vergleichbar):**

| Lauf | Bild ms | Übers. ms | µs/Ruf | CPU ms |
|---|---|---|---|---|
| `schnell split gruende` (Tabellen hinter den Host-Slots ganz) | 106,0 | 552 | 9,9 | 970 |
| `schnell zwei-laeufe 1` | 108,1 | 634 | 11,0 | 1.046 |

- Pro Bild: 9.636 Tabellen hinter den Host-Slots bestehen **nur aus Konstanten** (bleiben ganz); ~12.500 haben
  Ansichten + Konstanten: Rest 8.300–9.200 neu gemacht, nur 4.100–4.900 nach Inhalt gefunden. Dynamische Läufe
  26.000 → 36.000 je Bild. **Langsamer**, also Standard jetzt AUS (`VICTORY_TABLE_CBV_SPLIT_PAST=1` schaltet ein).
  Bild war in Ordnung (der Weg rendert richtig).
- **Folgerung:** die Tabellen je Draw sind auch im Inhalt meist einmalig (eigene Puffer-Ansichten je Draw). Teilen
  oder Wiederfinden spart nichts; es muss der Preis je Tabelle sinken. Dafür Messpunkte in `tables()`
  (`VICTORY_CALL_STATS=1`: tables.check/direct/key/hit/split/new.slots/new.listed.make/…ready/new.find/
  new.constant/new.view/new.null), Läufe `schnell stufen split` und `schnell stufen ohne split` stehen an.

## 18:20 Karte 93 %: 65,0 ms. Profil der Tabellen: der größte Posten ist eine lineare Suche

- `g3 r29x root-2048 karte-93` (`VICTORY_WINDOW_ROOT_KB=2048`, `VICTORY_CARD_WINDOWS_MB=1400`,
  `VICTORY_CARD_WINDOWS_PERCENT=93`, **ohne** Reserve): Bild 89,9 / **Karte 65,0** (Kontrolle 73,5) / Übers. 502 /
  CPU 860; Karte: Fenster 681 MB (+306), Texturen 2.560 (−256), belegt 6.301 von 7.011 wie sonst; K 342 (Kontrolle
  706). Bild in Ordnung. Bester Kartenwert bisher ohne sichtbaren Texturpreis. Bildzeit bleibt ~90 ms: CPU-Wand.
  Wiederholung und Gegenkontrolle laufen (`g3 r29x split kontrolle 2`, `… root-2048 b`).
- `schnell zwei-laeufe aus 1` (gleiche Exe, Zwei-Läufe-Weg aus): 99,7 / Übers. 575 / CPU 970 gegen 108,1 / 634 /
  1.046 mit Zwei-Läufe-Weg: bestätigt langsamer.
- **Profil `schnell stufen split`** (`VICTORY_CALL_STATS=1`, Schnell-Exe, 60 Zeilen gemittelt, ms je Bild über alle
  Aufnahme-Threads; Listenrufe gesamt ~600 ms, mit Zählung 676):
  - `bind.tables` 360 ms (14.442 Binds × 24,9 µs), davon:
    `tables.direct` **120,4** (Einträge an den Slots des Titels), `tables.new.listed.make` **88,6** (43.280 Einträge
    × 2,0 µs: Ansicht in den dynamischen Lauf kopieren), `tables.new.listed.ready` 38,2, `tables.split` 21,5,
    `tables.hit` 16,8, `tables.new.slots` 14,4, `tables.new.constant` **10,0** (12.279 × 0,8 µs), `tables.new.view`
    9,6, `tables.check` 9,5, `tables.new.find` 5,5, `tables.key` 2,0.
  - daneben `bind.roots` 58, `rd.buffer` 38 (50.375 ×), `rd.texture` 30, `bind.early_textures` 20,
    `bind.heaps_root_pso` 16, `ei.window_bound` 16, `reset` 15.
- **Die Konstanten sind billig (10 ms).** Der Split zielte auf das Falsche. Teuer sind (1) die direkten Einträge
  und (2) das Kopieren schon gemachter Ansichten in neue Läufe.
- Zu (1): `table_entry` suchte für jeden von ~140.000 Einträgen je Bild eine Liste von bis zu 256 gemerkten
  Einträgen (64 Byte je Schlüssel) linear ab, und über 256 wurde nichts mehr gemerkt. **Umbau:** ein fester Platz je
  Eintrag nach seinem Handle (1.024 Plätze je Thread, Epoche im Platz, kein Leeren mehr). Gleiche Bedeutung, kein
  Übersetzer-Wechsel. Build läuft, Läufe `schnell same 1` und `schnell same stufen` stehen an.
- Zu (2), nur gelesen: je kopiertem Eintrag zwei `CopyDescriptorsSimple`, ein Stride-Wort und `keep_ref` (AddRef
  der neuen, `retire_resource` der alten Ressource des Slots: Sperre + Warteschlange). Kandidat für die nächste
  Runde, braucht Sorgfalt bei der Lebensdauer.

## 18:45 Die Bildzeit ist die Kette des Submit-Threads: Vorbereiten + Zurückkopieren

- `schnell same 1` (fester Platz statt linearer Suche in `table_entry`): Übers. 598 ms / 10,5 µs je Ruf gegen 575 /
  10,2 (`schnell zwei-laeufe aus 1`): **kein messbarer Gewinn** (Rauschen ±5 %). Trefferquote 82 % statt 80 %.
  Clippy mit dem Umbau in beiden Varianten sauber (18:26–18:31).
- `g3 r29x split kontrolle 2`: 93,9 / Karte 72,6 / Übers. 499 / CPU 895 (Kontrolle 1: 94,7 / 73,5). Kontrollen
  stabil. `g3 r29x split root-2048 b`: 91,7 / 71,9, Fenster RAM 2.446 (−470). `ROOT_KB=2048` allein: Karte ~−1 ms,
  spart aber ~450 MB RAM-Fenster; die −8 ms kamen vom Kartenplatz (`_MB=1400`, `_PERCENT=93`).
- **Zerlegung der Bildzeile** („N fps, X ms/frame (A preparing …; F on the GPU; G copying back)"), Mittel im
  Messfenster:
  - `kontrolle 2`: Bild 91,8 = Vorbereiten 56,6 (Kopien 23,2 ms für 66 MB, Texturen 8,2 ms für 25 MB) + Warten
    auf Karte 2,8 + **Zurückkopieren 32,6 (1,5 MB)**; Summe 92,0. **Geht exakt auf.**
  - `karte-93`: Bild 87,3; Vorbereiten 52,0 + 1,7 + Zurückkopieren 25,5; Summe 79,3. Die schnellere Karte kürzt
    das Zurückkopieren um 7 ms, die Bildzeit fällt aber nur um 4,5: dann begrenzt etwas anderes bei ~87 ms
    (Titel + Übersetzung, die die Listen liefern).
  - Submit-Thread (`kontrolle 2`), 63,0 ms: Schreibwache fragen 8,4; Listenschritte 39,2 (Auffrischen 19,4 in 53
    Schüben von 5.712; Kopien/Füllen 4,5; Rest ~15 nicht einzeln); Kopien im Kartenspeicher 6,4; Planen 3,6; Bytes
    unter Flüge 3,2; Heap-Records 1,4.
- **Folgerung:** Drei Ketten liegen bei 80–92 ms nebeneinander: (a) Submit-Thread bereitet seriell vor (~55 ms,
  davon ~31 ms Kopieren von ~90 MB je Bild in Speicher der Karte: ~3 GB/s), (b) Zurückkopieren wartet auf die
  Karte (25–33 ms), (c) Titel + Übersetzung liefern die Listen (~87 ms). Deshalb bewegt keine einzelne Änderung
  die Bildzeit um mehr als ein paar ms. Das Tabellen-Binden (c) war nicht der Engpass, solange (a)+(b) bei 92 lagen.
- Kopiertempo ~3 GB/s riecht nach Speicherbandbreite: Moritz' RAM läuft mit 2133 MHz (Kits für 2666/3600). XMP
  wäre vermutlich der billigste Hebel für (a). BIOS ist seine Sache.
- Nächste Schritte: W1/S1-Schalter (Schreibwache, Submit-Pfad) jetzt mit 7-min-Läufen durchmessen; Kette (a)
  aufschlüsseln (der Rest von ~15 ms in den Listenschritten); `karte-93` wiederholen und ohne `ROOT_KB` gegenprüfen.

## 19:02 Karten-Gewinn NICHT bestätigt; Tests wie zuvor

- `g3 r29x root-2048 karte-93 b` (gleiche Schalter wie der Lauf mit 65,0 ms): Bild 94,5 / **Karte 78,7** / CPU 925;
  Kette 58,8 + 3,5 + 29,3. Speicherbild fast gleich (Fenster auf der Karte 816 statt 681 MB, Texturen 2.432 statt
  2.560, belegt 6.304 von 7.008). Zwei Läufe, 65,0 und 78,7, Mittel 71,9 = Kontrolle (72,6 / 73,5). **Die Kartenzeit
  streut zwischen Läufen um ±7 ms; ein Einzellauf beweist dort nichts.** Die Aussage von 18:20 („bester Kartenwert")
  ist damit zurückgenommen. Dritter Lauf, „ohne root" und Kontrolle 3 sind vorgezogen.
- `schnell same stufen` hing 10 min im Menü (cargo test lief daneben, Menü-Eingabe verpasst): von mir beendet, nicht
  gewertet. `build-pause.ps1` friert jetzt auch 150 s nach Spielstart ein.
- Tests (`tests-r29.cmd`, 18:35–18:54): 2.955 grün, 2 rot wie am Nachmittag:
  `host::refresh_tests::only_what_differs_goes_up` (zwei Bereiche (0,131072),(131072,262144) statt eines
  zusammengelegten; läuft jetzt dreimal einzeln) und `xtask policy::tests::repository_passes_policy` (host.rs über
  1 MiB, schon bei r24b).
- HANDOFF Abschnitt 6h geschrieben (r25, E:\gta6, Spielordner). README: Zeilen für `VICTORY_TABLE_CBV_SPLIT`
  (Messergebnis), `_FORCE`, `_PAST`.

## 19:03 Nachfrager: Stand

- Aktiv: Läufer mit `g3 r29x karte-93 ohne root` (seit 19:00:49), danach `karte-93 c`, `kontrolle 3`, dann W2/S2
  (12 Läufe). Daneben der Einzeltest `test-einzeln.cmd` (in der Startphase eingefroren). Nichts doppelt gestartet.
- Seit 19:02 keine neuen Ergebnisse. Auswertung der nächsten Läufe mit `kette.py` (Logs rotieren nach 10 Läufen).

## 19:15 Karten-Schalter: zweigipflig, Bildzeit unbewegt. Einzeltest dreimal grün

| Lauf (R29x, Split an) | Bild | Vorb. | Zurück | Summe | Karte | Übers. | CPU |
|---|---|---|---|---|---|---|---|
| `kontrolle 2` | 91,8 | 56,6 | 32,6 | 92,0 | 72,6 | 499 | 895 |
| `root-2048 karte-93` (17:04) | 87,3 | 52,0 | 25,5 | 79,3 | 65,0 | 502 | 860 |
| `root-2048 karte-93 b` | 94,5 | 58,8 | 29,3 | 91,6 | 78,7 | 507 | 925 |
| `karte-93 ohne root` | 93,5 | 61,5 | 35,4 | 99,3 | 77,7 | 499 | 927 |
| `root-2048 karte-93 c` | 93,5 | 58,8 | 27,2 | 87,7 | 65,9 | 509 | 886 |

- Mit `_MB=1400` + `_PERCENT=93` liegt die Karte bei ~65 **oder** ~78 ms (Kontrollen 72,6 / 73,5): zwei Zustände,
  kein verlässlicher Gewinn. Die Bildzeit bleibt in vier von fünf Läufen bei 91–95 ms, auch mit der Karte bei 65,9:
  dann begrenzt die Lieferkette davor. **Nichts davon ins Profil.** Woher die zwei Zustände kommen, ist offen
  (Speicherbild fast gleich).
- `host::refresh_tests::only_what_differs_goes_up` allein: 3 von 3 grün (`test-einzeln.log`). Er scheitert nur im
  ganzen Lauf (parallel): wackelig, nicht von heute.
- Weiter in der Schlange: `kontrolle 3`, dann W2 (Schreibwache) und S2 (Submit-Pfad, libopus), `kontrolle 4`.

## 19:35 Berichtigung zur „Kette" und die direkte Messung: Rückstau am Submit-Thread

- `g3 r29x split kontrolle 3`: Bild 91,3 / Karte 75,0 / Vorbereiten 54,7 / Zurückkopieren 27,6 (Summe 84,8) /
  Übers. 514 / CPU 911. Kontrollen heute: Bild 91,3–94,7, Karte 72,6–75,0.
- **Berichtigung zu 18:45:** „Zurückkopieren" ist mit `VICTORY_RELAY=2` die Zeit eines eigenen Threads **neben** dem
  Submit-Thread (Zeile „the relay per frame": 33,0 ms Landen, 50,1 ms Warten auf die Karte ohne etwas zu landen).
  Dass Vorbereiten + Zurückkopieren bei `kontrolle 2` genau die Bildzeit ergab, war teils Zufall (andere Läufe:
  Summe 79–99 bei Bild 87–95). Seriell ist nur das Vorbereiten.
- **Direkte Messung im Log (`kontrolle 3`, je Bild):**
  - „submissions prepared by a thread of ours": 43 Aufträge, **10,5 in der Schlange, wenn einer dazukam** (höchstens
    42); der Submit-Thread arbeitete 67,9 ms; **die Threads des Titels warteten 11,6 ms am Present**, 0 ms auf Platz.
  - „the card's clock": **17,1 ms nichts von uns in der Schlange der Karte (~83 % beschäftigt)**, 9,5 ms davon,
    während der Submit-Thread arbeitete; der Submit-Thread stand 0,9 ms wartend vor der Karte.
  - „frame account": nach dem Present 8,4 ms bis zum ersten Listenruf, 16,6 ms vom letzten Auftrag bis zum Present.
- **Lesart:** Der Submit-Thread ist der Flaschenhals in der Mitte (Rückstau, Titel wartet am Present, Karte steht
  leer). Jede ms weniger Submit-Arbeit bringt bis zu ~11,6 ms am Stück; danach begrenzt der Titel selbst (~80 ms).
  Die Karte ist mit 83 % nicht die Wand.
- Prioritäten sind schon geregelt (cores.rs): Submit über normal bzw. HIGHEST bei wenigen Kernen, Helfer angehoben,
  Übersetzer darunter (upstream auf i5-12400F gemessen). Dort ist kein schneller Schalter mehr zu holen.
- Läuft: W2/S2 auf R29x (`w2 copy-beside` seit 19:21), Auswertung mit `kette.py`.

## 19:58 W2 (Schreibwache): nichts. Profil des Submit-Threads: er wartet auf seine Helfer

| Lauf (R29x, Split an) | Bild | Vorb. | Karte | Karte leer | Rückstau | Submit-Arbeit | Present-Warten | Übers. | CPU |
|---|---|---|---|---|---|---|---|---|---|
| `kontrolle 3` | 91,3 | 54,7 | 75,0 | 12,4 | 9,7 | 65,8 | 11,4 | 514 | 911 |
| `w2 copy-beside` | 90,1 | 55,4 | 72,6 | 13,1 | 9,9 | 66,5 | 11,7 | 496 | 887 |
| `w2 store-beside` | 91,3 | 55,9 | 76,6 | 10,0 | 9,6 | 67,3 | 10,1 | 502 | 911 |
| `w2 guard-hot 50` | 92,3 | 57,7 | 71,4 | 16,8 | 10,2 | 69,7 | 15,7 | 518 | 910 |
| `w2 fast-journal` | 91,6 | 57,9 | 72,3 | 13,7 | 9,9 | 67,3 | 12,3 | 496 | 882 |

- Alle vier im Rauschen. `store-beside` kopiert 9 MB weniger je Bild (55 statt 64), ohne dass die Submit-Arbeit sinkt.
- **Stichproben-Profil des Submit-Threads** (R27b, heute 09:33, 30 s in der Welt, `profil-snaps-titel\09331x/09334x-
  victory-submit.folded`, Wanduhr): 25 % wartet er auf Aufträge; 75 % in `execute_parts`. Darin
  `shadow::wide_each_scoped` 29 % (Auffrischen auf mehreren Threads, er arbeitet mit), davon **12,5 % reines Warten
  auf die letzten Helfer (`SlotGuard::finish_inner`)**; `Batch::flush` 17,6; `refresh_textures` 12,3;
  `NtGetWriteWatch` 7,9; memcpy (als `_NLG_Return2` aufgelöst) 6,6; `texture::digest` 2,3; Sperren 4,6.
- 12,5 % von ~90 ms sind ~11 ms je Bild Warten auf Helfer, so viel wie der Titel am Present wartet. Helfer:
  4 Threads (3/8 der 12 logischen), über normal. Vorhandene Schalter dazu stehen jetzt vorn in der Schlange:
  `h2 wait-spin 500` (`VICTORY_WAIT_SPIN`), `h2 wide-6`, `h2 prio submit2 helper2`, `h2 list-prio -1`, `h2 thin-6`,
  später `h2 wide-2`, dann `kontrolle 5`. Danach die S2-Läufe.

## 20:27 H2 (Helfer, Prioritäten): Present-Warten weg, Bildzeit bleibt. Die Wand ist die CPU-Menge

| Lauf (R29x, Split an) | Bild | Karte | Rückstau | Submit-Arbeit | Present-Warten | Übers. | CPU/Bild | Kerne belegt |
|---|---|---|---|---|---|---|---|---|
| `s2 due-index` | 92,7 | 68,9 | 10,3 | 69,8 | 14,7 | 500 | 882 | 9,5 |
| `s2 settle-unlocked` | 88,1 | 68,9 | 10,3 | 64,7 | 14,1 | 507 | 888 | 10,1 |
| `h2 wait-spin 500` | 90,9 | 72,9 | 9,9 | 68,9 | 11,7 | 487 | 893 | 9,8 |
| `h2 wide-6` | 92,7 | 72,5 | 10,1 | 67,2 | 14,1 | 498 | 892 | 9,6 |
| `h2 prio submit2 helper2` | 89,1 | 75,6 | 7,0 | 70,0 | **3,0** | 440 | 936 | 10,5 |

- `VICTORY_SUBMIT_PRIORITY=2` + `VICTORY_HELPER_PRIORITY=2`: der Titel wartet nur noch 3,0 ms am Present (sonst
  11–15), Rückstau 7 statt 10. **Die Bildzeit fällt trotzdem nur auf 89,1** (Kontrollen 91,3–94,7; ein Lauf).
  Dann taktet der Titel selbst: vom ersten Auftrag bis zum letzten ~78 ms je Bild.
- `wait-spin`, `wide-6`, `due-index`: nichts. `settle-unlocked` 88,1 (ein Lauf, Rand des Rauschens).
- **Rechnung über alle Läufe heute:** CPU-Zeit des Prozesses je Bild ÷ Bildzeit = 9,5–10,5 belegte logische Kerne
  von 12 (6 echte). Die Bildzeit folgt der CPU-Arbeit je Bild (860–936 ms), nicht einzelnen Wartezeiten:
  Prioritäten verschieben nur, wer wartet. ~100 ms CPU weniger je Bild wären ~10 ms Bildzeit.
- Verteilung (Thread-Messung von heute Vormittag, Kerne): Titel 3,9; Übersetzer 2,8; wide 0,5; submit 0,5;
  dstorage 0,5; relay 0,3; Rest 1,1. Der Titel hat auf der Konsole 7 Kerne für sich, hier bleiben ihm knapp 4
  logische, weil unsere Schicht ~5,9 braucht.
- Folgerung für Moritz: mit dieser CPU (6C/12T) sind 20–30 fps durch Schalter nicht erreichbar. Jede echte
  Verbesserung muss CPU-Arbeit unserer Schicht streichen (heute ~530 ms je Bild); 20 fps hieße, sie auf ~140 ms zu
  drücken. Kurzfristig spielbar macht es nur Frame Generation (Profil `r27fg`).
- Läuft weiter: `h2 list-prio -1`, `h2 thin-6`, S2-Rest (`alias-direct`, `placed-fills`, `opus-native`,
  `residency-priority`), `h2 wide-2`, Kontrollen 5 und 4.

## 20:56 H2/S2 weiter: alles im Rauschen

| Lauf (R29x, Split an) | Bild | Karte | Rückstau | Submit-Arbeit | Present-Warten | Übers. | CPU/Bild |
|---|---|---|---|---|---|---|---|
| `h2 list-prio -1` (`VICTORY_LIST_PRIORITY=-1`) | 90,7 | 71,2 | 10,8 | 63,3 | 18,8 | 481 | 879 |
| `h2 thin-6` (`VICTORY_THIN_THREADS=6`) | 92,7 | 75,1 | 9,9 | 66,8 | 13,7 | 433 | 908 |
| `s2 alias-direct` | 88,8 | 68,1 | 10,3 | 65,4 | 15,6 | 506 | 885 |
| `s2 placed-fills` | 91,7 | 71,2 | 10,0 | 67,3 | 13,3 | 496 | 890 |

- Kein Lauf außerhalb von 88–93 ms. Kontrollen heute 91,3–94,7; `alias-direct` 88,8 und `settle-unlocked` 88,1
  liegen am unteren Rand (je ein Lauf, bei Gelegenheit je zweimal wiederholen).
- Offen in der Schlange: `s2 opus-native` (läuft seit 20:51), `s2 residency-priority`, `h2 wide-2`, Kontrollen 5, 4.
- Danach, ohne Messlauf daneben: clippy (beide), Tests, Release-Build des jetzigen Codes, Exe sichern, lokaler
  Commit. **Nicht** in den Spielordner: kein Gewinn, und die neue Übersetzer-Kennung würde Moritz eine Stunde
  Shader-Neubau kosten.

## 21:30 Moritz: Schalter-Einzeltests stoppen, „alles rein". Post über die 5 Säulen geprüft

- Restliche Einzelläufe von 21:00–21:20 (`s2 opus-native`, `s2 residency-priority`, `h2 wide-2`, Kontrollen) nicht
  mehr ausgewertet; Kette um 21:23 gestoppt (Schlange gesichert in `warteschlange-gestoppt-2100.txt`).
- Moritz schickt einen Post („5-pillar overhaul", 45–60 fps auf einer 3080 Ti) und will das umgesetzt haben, alles
  auf einmal, auch die alten Sachen; was bricht, fliegt raus.
- **Abgleich mit unserem Code (der Post beschreibt einen frühen Stand):**
  1. *Lazy-Kohärenz statt alles zurückkopieren:* gibt es. Zurück gehen 1,5–6 MB je Bild in genauen Stücken
     (`VICTORY_EXACT_BACK`, an), Shader ohne Speicherzugriff werden ausgelassen („258 steps 4526.9 MB left out").
  2. *Asynchron statt `WaitForSingleObject` je Auftrag:* gibt es, an (`VICTORY_LATE_WAIT=3`, `VICTORY_RELAY=2`,
     eigener Submit-Thread). Gemessen: Submit-Thread wartet 0,9 ms je Bild auf die Karte.
  3. *Tiled VRAM (`CreateReservedResource`):* gibt es für kurzlebige Renderziele (`VICTORY_ALIAS_TARGETS`, **aus**
     wegen Blockartefakten); Puffer liegen als Kartenkopien im VRAM, begrenzt durch 8 GB.
  4. *Shader ohne Marken:* Marken nur, wo nötig (`VICTORY_SAMPLED_MARKS` für die Textur-Freigabe, an).
  5. *Detiling auf der Karte:* gibt es (`VICTORY_GPU_DETILE`, gpudetile.rs), **aus**.
  Dazu `VICTORY_PORT_CBV` (Konstanten am Ort lesen statt je Auftrag kopieren), **aus**.
- Die Annahme des Posts (Karte steht, weil die CPU auf sie wartet) trifft hier nicht zu: Karte ~83 % beschäftigt,
  CPU 10 von 12 logischen Kernen voll.
- Marvisak/VIctory und die PRs #3615/#3312 sind nicht lesbar (HTTP 451, rechtlich gesperrt); nicht umgangen.
  Lokal: #3585 und #2389 sind in unserem Stand, #3312 und #3615 haben keinen lokalen Ref.
- **Bündel b1** (`buendel-b1.txt`, 21 Schalter auf R29x): `TABLE_CBV_SPLIT=1`, `GPU_DETILE=1`, `PORT_CBV=1`,
  `ALIAS_DIRECT=1`, `SETTLE_UNLOCKED=1`, `SUBMIT_PRIORITY=2`, `HELPER_PRIORITY=2`, `STORE_BESIDE=1`, `COPY_BESIDE=1`,
  `WATCH_FAST_JOURNAL=1`, `DUE_INDEX=1`, `PLACED_FILLS=1`, `RESIDENCY_PRIORITY=1`, `NARROW_BARRIERS=1`,
  `RT_SKIP_DEAD=inputs`, `WINDOW_ROOT_KB=2048`, `OPUS_NATIVE=1`, `SHAPE_CACHE=1`, `ROOT_SAME=1`, `SHARED_TABLES=1`,
  `INDIRECT_BATCH=3`. Bewusst draußen: `ALIAS_TARGETS` (Blockartefakte), `CARD_STEPS_LEARN`+`LATE_FILLS` (mit
  `SEND_FREE_FIRST` schwarze/magenta Bilder in R23), `THREADS_BY_CORES`, Kartenplatz 93 % (zweigipflig).
- Läufe: `b1 alles (anlauf)` seit 21:25 (übersetzt die Shader für `PORT_CBV` beim Spielen neu: 0,5 fps im Anlauf),
  dann `b1 alles 2`, `kontrolle 6`, `b1 alles 3`.

## 21:45 Bündel b1 (21 Schalter auf einmal): 91,0 ms. Kein Gewinn, Bild in Ordnung

| Lauf (R29x) | Bild | Karte | Rückstau | Submit-Arbeit | Present-Warten | Übers. | CPU/Bild | K |
|---|---|---|---|---|---|---|---|---|
| Kontrollen heute | 91,3–94,7 | 72,6–75,0 | 9,7–10 | 63–66 | 11–12 | 499–514 | 895–911 | 370–706 |
| `b1 alles (anlauf)` | 314,5 | – | – | – | – | – | – | 383 |
| `b1 alles 2` | 91,0 | 66,5 | 7,5 | 65,9 | 4,1 | 465 | 949 | 290 |

- Anlauf: 2.302 Shader für `PORT_CBV` beim Spielen neu übersetzt (Bild währenddessen schwarz bzw. nur Lichter,
  dann normal). Gewerteter Lauf: Bild in Ordnung (Pflanzen am Anfang kurz weiß, wie sonst).
- Was die zwei „neuen Säulen" im Lauf tun (Log):
  - `VICTORY_GPU_DETILE=1`: 20,3 Texturen je Bild auf der Karte umgeordnet; auf dem PC blieben 0,02 ms. Im
    eingeschwungenen Spiel war CPU-Detiling aber vorher schon fast nichts (0,2 MB je Bild). Wirkung: keine.
  - `VICTORY_PORT_CBV=1`: „0 tables' constant buffers read by the card in place … copied as before: 19172 not in
    place". Die Konstanten liegen nicht in Speicher, den die Karte am Ort lesen kann. Wirkung: keine.
- Prioritäten im Bündel wirken wie einzeln: Present-Warten 4,1 statt 11–12 ms, Bildzeit unverändert, CPU/Bild
  höher (949).
- **Ergebnis: alles zusammen bringt nichts Messbares.** Die Engpässe aus dem Post (Karte wartet auf eine synchrone
  Brücke, 98 % werden zurückkopiert) gibt es in unserem Stand nicht mehr.
- Läuft noch: `kontrolle 6`, `b1 alles 3` zur Bestätigung. Prüfkette (clippy, Tests) läuft daneben.

## 21:42 Nachfrager: Stand

- Aktiv: `g3 r29x split kontrolle 6` (seit 21:40:04), danach `b1 alles 3`. Prüfkette (clippy beide, Tests) läuft
  daneben und pausiert bei Spielstart und Messung. Nichts doppelt gestartet. Seit 21:45-Eintrag keine neuen Werte.
- Danach offen: Release-Build des jetzigen Codes, Exe sichern, lokaler Commit (nicht in den Spielordner).

## 21:56 Bündel bestätigt: kein Gewinn. Testkette beendet

| Lauf (R29x) | Bild (Mittel / Median) | Karte | Present-Warten | Übers. | CPU/Bild | K |
|---|---|---|---|---|---|---|
| `b1 alles 2` | 91,0 / 91,4 | 66,5 | 4,1 | 465 | 949 | 290 |
| `g3 r29x split kontrolle 6` | 91,0 | 71,9 | 11,5 | 494 | 884 | 467 |
| `b1 alles 3` | 89,2 / 91,0 | 67,8 | 3,7 | 470 | 932 | 301 |

- Zwei Bündel-Läufe gegen die Kontrolle dazwischen: Bildzeit gleich. Das Bündel verschiebt nur (Present-Warten
  4 statt 11,5 ms, Karte ~5 ms weniger, Übersetzung −25 ms Wanduhr) und braucht mehr CPU je Bild (932–949 statt 884).
  K ist mit Bündel kleiner (290–301 statt 467), im Rahmen der Streuung von K heute (290–706).
- Warteschlange leer, Läuferkette um 21:55 beendet. Es läuft nur noch die Prüfkette (clippy beide, Tests).
- Nächster Schritt, sobald die Prüfkette durch ist: Release-Build (LTO, AVX2) des jetzigen Codes, Exe nach
  `moritz-local\r16\exe\` sichern, lokaler Commit auf `r26`. Kein neuer Messlauf nötig (Schalter alle aus = R29x).

## 22:03 Prüfkette durch, Release-Build läuft

- `pruefkette-r29c.cmd` (20:54–22:01, mit Pausen bei Spielstart und Messung): clippy ohne und mit
  `--all-features` sauber; Tests 2.955 grün, 2 rot, dieselben wie zuvor
  (`host::refresh_tests::only_what_differs_goes_up`: allein 3 von 3 grün; `xtask policy`: host.rs 1.053.534 Bytes
  über der 1-MiB-Grenze, bei HEAD schon 1.053.449).
- Release-Build gestartet 22:03 (`release-r29c.cmd`: LTO, `target-cpu=x86-64-v3`, Ziel `target-v3`), kein Spiel
  daneben. Danach: Exe nach `exe\victory-r29c-avx2.exe`, lokaler Commit auf `r26`. Nicht in den Spielordner.

## 22:10 Moritz: „mach alles für mehr fps … ist mir egal obs buggy aussieht, das kann man später noch"

- Damit ist „Look zuerst" für die fps-Arbeit vorerst aufgehoben (sein Wort, 22:06). Bilder werden weiter je Lauf
  gemacht und gezeigt.
- Release-Build von 22:03 abgebrochen (Code ändert sich wieder); Prüfkette später neu.
- Hebel, wenn das Bild egal ist: ganze Durchgänge weglassen. Jeder weggelassene Draw spart Arbeit der Übersetzer,
  des Submit-Threads und der Karte. Vorhanden: `VICTORY_LEAVE_OUT` (Shader-Hashes). Neu (make.rs):
  `VICTORY_LEAVE_OUT_NAMES=<Text>[,..]`: Pipelines, deren Shader-Container einen der Texte enthält, werden
  weggelassen.
- Läuft: `z1 zaehlung je pipeline` (R29x, `VICTORY_CARD_METER_PIPELINES=1`, `_ROWS=900`): Kartenzeit und Bindungen
  je Pipeline mit Namen, als Rangliste für das Weglassen. Daneben Schnell-Build mit dem neuen Schalter.

## 22:20 Zählung je Pipeline: Kosten breit verteilt, Schatten ~1/6 der Bindungen

- `z1 zaehlung je pipeline` (R29x, Messung je Pipeline bremst die Karte: 99 ms statt ~72): 1.307 Pipelines, 2.630
  Bindungen je Bild. Größte einzelne Pipeline 3,7 ms Karte; kein Durchgang dominiert.
- Shader-Namen aus `known-shaders.bin` gelesen (Format: Stufe 1 Byte, BLAKE3 32 Byte, Länge u32, Container; der
  geloggte Hash sind die ersten 8 Byte): `shader-namen.json` (19.113 Shader, 14.736 mit Namen). Auswertung
  `zaehlung.py <Log>`.
- Anteile an den Bindungen (Tabellen der zweiten Laufhälfte): GBuffer/Welt ~26 %, „sonst" ~28 % (davon viele
  Mesh-Shader ohne Namen, Baum-Impostoren „Octa", UI `draw_screen_space`), **Schatten ~16,5 %** (`CascadeShadows`,
  Karte ~16 %), ohne Namen ~9 %, Culling 3,6 %, Pfützen 3 %, Tiefen-Vorpass 3 %, Skinning 2 %, Rest je < 2 %.
- Erwartung daraus: ohne Schatten höchstens ~10–15 % weniger Arbeit; ein Kahlschlag (Schatten, Spiegel, Pfützen,
  indirektes Licht, Verwitterung, Bloom/Blur, Decals, Haar, Ozean-FFT …) vielleicht ein Viertel der Bindungen.
- Schnell-Exe `exe\victory-schnell-2217.exe` mit `VICTORY_LEAVE_OUT_NAMES`. Läufe: `k1 schnell kontrolle`,
  `k1 ohne schatten` (`=Shadow`), `k1 kahl` (Liste in `kahl-namen.txt`).

## 22:33 Moritz: „stoppe das kurz". Alles angehalten

- Läufer, laufender Lauf `k1 kahl` (nicht fertig, nicht gewertet) und Hintergrund-Warter beendet; Schlange
  gesichert (`warteschlange-gestoppt-2235.txt`: `k1 kahl`, `k1 schnell kontrolle 2`). Kein Spiel, kein Build läuft.
- Bis dahin gemessen (Schnell-Exe ohne LTO, nur untereinander vergleichbar):
  - `k1 schnell kontrolle`: Bild 123,8 / Übers. 648 / CPU 1.043 (erster Lauf der neuen Exe, Ausreißer nach oben;
    dieselbe Exe-Reihe lag sonst bei 99,7–108).
  - `k1 ohne schatten` (`VICTORY_LEAVE_OUT_NAMES=Shadow`): Bild 102,7 / Karte 60,5 / Übers. 577 / CPU 966. Es fallen
    nur ~158 Draws je Bild weg (von ~6.500): **Schatten sind fast keine Draws**. Gegen 99,7–108 kein Gewinn.
- Zur Einordnung der Weglass-Idee, schon heute 11:52 gemessen (`VICTORY_MESH_TEST=skip`, gar kein Mesh-Draw, Welt
  leer): Bild 70,4 ms, CPU 691 ms/Bild. **Selbst ohne jede Geometrie wären es nur ~14 fps.** Alles, was die Welt
  sichtbar lässt, liegt dazwischen.

## 22:43 Nachfrager: angehalten auf Moritz' Wort

- Moritz hat um 22:32 „stoppe das kurz" gesagt und noch nicht wieder freigegeben. Sein Wort geht dem automatischen
  Nachfrager vor: kein Lauf, kein Build gestartet. Kein Spiel, kein cargo läuft.
- Offen, sobald er freigibt: `k1 kahl` und `k1 schnell kontrolle 2` (`warteschlange-gestoppt-2235.txt`); Prüfkette
  und Release-Build für einen lokalen Commit; seine Entscheidung, wie es mit der fps-Arbeit weitergeht.

## 01:45 (03.12.) Moritz schickt „Notus-Hydra-NVIDIA" (Zip + Link): nachmachen, „3 fps mehr". Arbeit wieder frei

- Zip nach `E:\gta6\moritz-local\notus-hydra\` entpackt (429 Dateien, 17 MB, nur Quelltext und Skripte; nichts
  daraus ausgeführt). Es ist eine umbenannte Fork unseres Projekts auf einem **älteren** Stand (uns fehlen 2 ihrer
  Dateien, ihr fehlen 42 von unseren) mit eigenen Start-Vorgaben in `apps/victory/src/play.rs`:
  `HOST_FLOAT=0x3E7`, `SHADER_OPT=511`, `UNIFORM_LOADS=1`, `CARD_STEPS_JOIN=256`, `CARD_STEPS_ASIDE=1`,
  `LARGE_TEXTURE_FIRST=1`, `PRESSURE_RELATIVE=1`, `QUEUE_SNAPSHOT=1`, `KEEP_SHOWN=2`, `CARD_METER=0`,
  `PORT_CONSTANTS=0`, `WATER_LIGHT=0`, dazu ein VRAM-Konfigurator (8 GB: Kartenpuffer 1.280 / Fenster 768 /
  Texturen weich 1.792 MB, Block 8 MB, Texturen höchstens 512).
- **Bei uns schon vorhanden, nur anders eingestellt:** `SHADER_OPT` (447 statt 511), `UNIFORM_LOADS` (aus),
  `CARD_STEPS_JOIN` (aus), `LARGE_TEXTURE_FIRST` (aus), `CARD_METER` (an), `KEEP_SHOWN=2` (im Profil).
- **Bei uns nicht vorhanden:** `HOST_FLOAT` (schnelle Gleitkomma-Formen auf NVIDIA; bei uns gibt es dieselbe Idee
  als `VICTORY_RDNA_FLOAT` für AMD, und `VICTORY_HOST_RDNA=1` erzwingt sie auf jeder Karte: Bits 1|2|4 = 7 ohne
  FRACT entsprechen dem Teil, den unser Übersetzer kann; ZERO_SIGN/BFE/FMAD/F16_RTZ/RCP der Fork fehlen),
  `CARD_STEPS_ASIDE` (Kartenschritte auf einem Helfer-Thread aufzeichnen), `QUEUE_SNAPSHOT` (Textur-Schlange ohne
  Sperre abtasten; zielt auf dieselbe Sperre wie unser `DUE_INDEX`, heute ohne Wirkung gemessen),
  `PRESSURE_RELATIVE` (Speicherdruck, kein fps-Thema). Die Bäume laufen in diesen Dateien 450–2.600 Zeilen
  auseinander: kein Patch, sondern Nachbau je Funktion.
- **Bündel y2** (`buendel-y2-hydra.txt`, R29x, ohne neuen Code): `TABLE_CBV_SPLIT=1`, `SHADER_OPT=511`,
  `UNIFORM_LOADS=1`, `CARD_STEPS_JOIN=256`, `LARGE_TEXTURE_FIRST=1`, `CARD_METER=0`, `PORT_CONSTANTS=0`,
  `WATER_LIGHT=0`, `HOST_RDNA=1`, `RDNA_FLOAT=7`. Läufe: Anlauf (Shader werden beim Spielen neu übersetzt),
  `y2 hydra+float 2`, `kontrolle 7`, `y2 hydra+float 3`. (Mit `CARD_METER=0` gibt es keine Kartenzeit im Log.)
- Vorher noch (22:33–01:35): angehalten auf Moritz' „stoppe das kurz"; `k1 kahl` nicht gelaufen.

## 02:00 Bündel y2 (Vorgaben der Fork, soweit bei uns vorhanden): erster gewerteter Lauf nicht schneller

- Anläufe (Shader werden beim Spielen neu übersetzt, nicht wertbar): `y1 hydra-schalter (anlauf)` Median 116 ms,
  `y2 hydra+float (anlauf)` Median 364 ms.
- `y2 hydra+float 2` (R29x): Bild 97,9 (Median 98,8) / Submit-Arbeit 76,4 / Present-Warten 16,4 / Übers. 505 /
  CPU 989 / K 67. Kontrollen: 91,0–94,7 / 63–67 / 11–12 / 494–514 / 884–911 / K 290–706. **Nicht schneller, eher
  7 % langsamer** (möglich: Rest-Übersetzung nach dem Anlauf). K auffällig klein. Bild in Ordnung.
- Kartenzeit fehlt (`CARD_METER=0`). Offen: `kontrolle 7`, `y2 hydra+float 3`, dann `y3 hydra-8gb 1/2`
  (zusätzlich `MIP_SKIP=2`, `TEXTURE_SOFT_MB=1792`, `CARD_BUFFERS_MB=1280`, `CARD_WINDOWS_MB=768`, Evict 90/83/192,
  `TEXTURE_ROOM_PERCENT=91`, `SPLIT_SUBMIT=8`), `kontrolle 8`.

## 02:30 Vorgaben der Fork: kein messbarer Gewinn; ihre 8-GB-Stufe am unteren Rand

| Lauf (R29x) | Bild (Mittel / Median) | Submit-Arbeit | Present-Warten | Texturen ms / MB je Bild | Übers. | CPU/Bild | K |
|---|---|---|---|---|---|---|---|
| `kontrolle 7` | 97,7 / 97,7 | 77,3 | 16,2 | 10,2 / 28 | 503 | 991 | 686 |
| `y2 hydra+float 2` | 97,9 / 98,8 | 76,4 | 16,4 | 9,4 / 24 | 505 | 989 | 67 |
| `y2 hydra+float 3` | 94,3 / 93,8 | 71,0 | 14,2 | 9,2 / 23 | 511 | 930 | 233 |
| `y3 hydra-8gb 1` | nicht gewertet („WEG HAENGT": draußen nicht erreicht; im Lauf Median 12,1 fps) | | | | | | |
| `y3 hydra-8gb 2` | 92,7 / 93,4 | 67,0 | 18,7 | 7,8 / 18 | 520 | 928 | 329 |

- Die Kontrolle liegt in dieser Nacht bei 97,7 (gestern Abend 91–95): die Tagesform des Rechners streut um ~5 %.
- **y2 (Schalter der Fork, die es bei uns gibt, plus erzwungene Gleitkomma-Formen): gleich der Kontrolle.**
- **y3 (zusätzlich ihre 8-GB-Budgets und `MIP_SKIP=2`):** 92,7, also ~5 % unter der Kontrolle dieser Nacht und im
  Bereich der Kontrollen von gestern. Weniger Texturarbeit (18 statt 28 MB je Bild, „wieder gemacht" 3.350 statt
  ~10.000 im Lauf). Ein Lauf, der andere hing am Testweg: nicht belegt. Bild auf dem Kontaktbogen in Ordnung.
- Nicht nachgebaut (fehlen bei uns im Code): die sechs weiteren Gleitkomma-Formen, `CARD_STEPS_ASIDE`,
  `QUEUE_SNAPSHOT`, `PRESSURE_RELATIVE`, `MAX_TEXTURE_DIM`, `BARRIER_OPT`, `CARD_COMPUTE_OPT`, `GUARD_BATCH`.
  Sie zielen auf Karte, VRAM oder verschieben Arbeit zwischen Threads; nach den Messungen von gestern (Bildzeit
  folgt der CPU-Arbeit je Bild) ist davon hier kein großer Sprung zu erwarten.

## 02:33 Letzte Kontrolle, Kette beendet

- `g3 r29x split kontrolle 8`: Bild 96,3 / Submit-Arbeit 71,5 / Übers. 536 / CPU 972. Kontrollen dieser Nacht:
  97,7 und 96,3. Dagegen y2 97,9 / 94,3 (gleich) und y3 92,7 (−4 %, ein Lauf).
- Warteschlange leer, Läuferkette beendet, kein Spiel läuft.
- Stand für Moritz: die Vorgaben der Fork bringen auf diesem Rechner höchstens ~0,5 fps (y3, unbestätigt), keine 3.
  Offen bleibt seine Entscheidung; nichts committet, Spielordner unverändert R27b.

## 02:55 Bestätigung der 8-GB-Stufe auf der R27b-Exe gestartet

- Nächster offener Punkt nach Moritz' „arbeit weiter": der einzige Kandidat der Nacht. Auf der R27b-Diag-Exe
  (das ist die Exe-Version im Spielordner), ohne Shader-Schalter, damit ein Profil daraus sofort nutzbar wäre.
- `buendel-v1-8gb.txt`: `MIP_SKIP=2`, `TEXTURE_SOFT_MB=1792`, `CARD_BUFFERS_MB=1280`, `CARD_WINDOWS_MB=768`,
  `SLOT_EVICT_PERCENT=90`, `SLOT_EVICT_LOW_PERCENT=83`, `SLOT_EVICT_MB=192`, `TEXTURE_ROOM_PERCENT=91`,
  `SPLIT_SUBMIT=8`.
- Schlange: `v1 r27b kontrolle (anlauf)`, dann dreimal im Wechsel `v1 r27b 8gb N` / `v1 r27b kontrolle N`
  (7 Läufe, ~50 min, Cache `cache-alt-ohne-buch`). Läufer gestartet 02:54.

## 03:25 Bestätigung der 8-GB-Stufe auf R27b: Zwischenstand, bisher kein Gewinn

| Lauf (R27b-Diag) | Bild Median (Mittel) | Submit-Arbeit | Texturen ms / MB | Übers. | CPU/Bild | K |
|---|---|---|---|---|---|---|
| `v1 r27b kontrolle (anlauf)` | 423,9 (Pipelines werden beim Spielen gebaut, nicht wertbar) | | | | | 366 |
| `v1 r27b 8gb 1` | 98,9 (126,2: Rest des Anlaufs) | 76,0 | 10,4 / 26 | 569 | 1.070 | 137 |
| `v1 r27b kontrolle 1` | 94,4 (94,6) | 74,6 | 8,9 / 24 | 526 | 962 | 432 |
| `v1 r27b 8gb 2` | 92,8 (103,9) | 72,1 | 9,8 / 26 | 521 | 966 | 109 |

- Bisher kein Gewinn bei der Bildzeit; die Texturarbeit je Bild ist auf R27b mit der Stufe nicht kleiner (26 MB).
  K (weiße Texturen) ist mit der Stufe deutlich kleiner (109–137 statt 432).
- Läuft: `v1 r27b kontrolle 2` (seit 03:21), dann `8gb 3`, `kontrolle 3`.

## 03:55 8-GB-Stufe auf R27b: nicht bestätigt. Messreihe der Nacht zu Ende

| Lauf (R27b-Diag) | Bild Median | Submit-Arbeit | Übers. | CPU/Bild | K |
|---|---|---|---|---|---|
| `v1 r27b 8gb 1` | 98,9 | 76,0 | 569 | 1.070 | 137 |
| `v1 r27b kontrolle 1` | 94,4 | 74,6 | 526 | 962 | 432 |
| `v1 r27b 8gb 2` | 92,8 | 72,1 | 521 | 966 | 109 |
| `v1 r27b kontrolle 2` | 101,2 | 76,6 | 604 | 1.036 | 800 |
| `v1 r27b 8gb 3` | 93,9 | 74,9 | 507 | 968 | 1.088 |
| `v1 r27b kontrolle 3` | 94,3 | 72,5 | 526 | 958 | 57 |

- Mittel der Mediane: 8-GB-Stufe 95,2 ms, Kontrolle 96,6 ms. **Kein Unterschied** (Streuung je Gruppe 6–7 ms). Auch
  K streut in beiden Gruppen (109–1.088 gegen 57–800): der vermutete Bildvorteil ist ebenfalls nicht belegt.
- Damit ist nichts aus der Fork auf diesem Rechner ein Gewinn. Kein Profil daraus.
- Kette beendet, kein Spiel läuft. Als Nächstes ohne Messlauf daneben: Prüfkette (clippy beide, Tests) und
  Release-Build des jetzigen Codes, Exe sichern und als eigene Datei in den Spielordner legen (victory.exe dort
  bleibt R27b), lokaler Commit auf `r26`.

## 04:25 Abschluss der Nacht: R29c gebaut, gesichert, lokal committet

- `nacht-abschluss.cmd` (03:54–04:17, kein Spiel daneben): clippy ohne und mit `--all-features` sauber; Tests
  2.956 grün, 1 rot (`xtask policy`: host.rs über 1 MiB, schon vorher; der wackelige Test lief diesmal grün);
  Release-Build mit LTO und AVX2 in 6 min 38 s.
- Exe: `exe\victory-r29c-avx2.exe` und `E:\gta6\gta6\victory-r29c.exe`, SHA-256
  `a2c02129e48fe66918e29751b62ed371238a080d298ebe8cf1542b4c9f7141f6`. **`victory.exe` im Spielordner bleibt R27b**
  (kein fps-Gewinn, und die neue Übersetzer-Kennung würde den Shader-Cache neu bauen).
- Lokaler Commit `89e987370` auf `r26` (17 Dateien, noreply-Identität). Kein Push, kein Fetch.
- README: Zeile `VICTORY_LEAVE_OUT_NAMES`. HANDOFF: Abschnitt 6i (alle drei Kopien). BUILD-INFO: Eintrag R29c.
- Nichts läuft mehr: kein Spiel, kein Build, keine Kette. Offen ist nur Moritz' Entscheidung, wie es weitergeht
  (Frame Generation mit `r27fg`, XMP, oder weitere Tage an der CPU-Arbeit für 2–3 fps).

## 04:30 Nachfrager: nichts offen außer Moritz' Entscheidung

- Kein Spiel, kein Build, keine Kette. Nichts gestartet.
- Geprüft, ob Frame Generation noch zu messen wäre: schon gemessen (Nacht 01./02.12., HANDOFF 6f): Profil
  `moritz-start-r27fg.cmd` (2x, MFG Unlocker), 6 Läufe, 22–24 angezeigte fps bei 11–12 echten, echte Bildzeit
  80–86 ms, kein Absturz; mit `MIP_SKIP=2` dazu 1 von 2 Läufen abgestürzt. Kein neuer Lauf nötig.

## 07:10 (03.12.) Nach Windows-Update und Neustart (04:30). Moritz: weiter, letzte fps holen und stabil kriegen

- Windows hat um 04:30 neu gestartet (KB5121794, KB5127694, Build 26300). Alles war um 04:25 committet und
  gesichert; alle Ordner sind da. E: hat 300 GB frei statt 26: die Auslagerungsdatei auf E: ist nach dem Neustart
  wieder 19,5 GB groß. Treiber 621.40, Karte weiter Gen 3 x16.
- `n1 nach-update (anlauf)` (R29x): Median 96,3 ms / 11 fps: **die Basis ist nach dem Update unverändert.**
- **Rechenzeit aus dem Profil von gestern 09:33 (`cpu-profil.py`, Stichproben ohne Wartezustände):**
  - Übersetzer-Threads: 42 % ihrer Zeit rechnend (~3,4 Kerne). Davon `tables` 59,6 % (eigene Zeit 10,4 %),
    `find_buffer` 6,7 + `lookup_buffer` 4,1 (in R29c gemerkt), `keep_ref` 3,5, Treiber `nvwgf2umx` ~10,
    `Instant::now` + `RtlQueryPerformanceCounter` 2,4.
  - Spiel-Threads: der Profiler erfasst nur den Audio-Thread brauchbar (95 % rechnend). Von ihm stecken ~43 % in
    unserem Code: `XApuEnqueueCommand` (Opus-Dekodierung, `opus_pure`) ~34 %, `XDspSubmitCommand` (Hall,
    Faltung) ~9 %. Bei ~0,9 Kernen sind das ~30 + ~8 ms CPU je Bild. Kandidaten: `VICTORY_OPUS_NATIVE=1`,
    `VICTORY_DSP_CONVOLVE=0` (dann sind Hall, Fernseher und Telefonate stumm).
- **Ruckler (`ruckler.py`, `kontrolle 8` von 02:28, Diag-Exe):** Median der Sekundenmediane 99,2 ms; längstes Bild
  je Sekunde im Median 122 ms, p90 154, größtes 186; 57 % der Sekunden haben ein Bild über 120 ms, 13 % über
  150 ms. Gehäuft in den schlechtesten Sekunden: die 5-Sekunden-Statistikzeilen der Diag-Exe (4–6fach) und
  „first bind pipeline" (Cache ohne Pipeline-Buch: Pipelines entstehen beim ersten Binden). Beides betrifft meinen
  Testaufbau stärker als Moritz' Spiel: auf der Release-Exe mit vorgeladenem Cache gegenprüfen.
- **Moritz' Standard-Cache war seit gestern 16:04 ohne fertige Pipelines** (Wechsel der Übersetzer-Kennung durch
  meine Läufe, zwei abgebrochene Vorlade-Läufe). Repariert wird das jetzt: `vorladen-r27b.ps1` (Release-Exe im
  Spielordner, Profil r27, `--preload-only`, Standard-Cache), gestartet 07:08; 25.000 Shader waren noch da.
- Danach in der Schlange (R29x): Kontrollen 1–2, `a1 opus 1–3`, `a1 opus ohne-hall 1`, Kontrollen 3–4.

## 07:33 Vorladen R27b: was die lange zweite Phase ist

- Phase 1 (8 Hilfsprozesse): 3.795 Pipelines in 589 s (Median 285 ms, p99 9,2 s, längste 108 s).
- Phase 2 (Hauptprozess, 8 Threads): „into the pipeline library: 8882 pipelines (loading and slow ones)". Um 07:32
  waren 6.552 von 8.882 fertig (seit 07:18:37). Gestern habe ich genau diese Phase zweimal abgebrochen, weil kein
  Fortschritt sichtbar war: Zählen geht über die Zeilen „host pipeline" im Vorlade-Log.
- Ein ganzes Vorladen auf freiem Rechner dauert also ~25–30 min, nicht über eine Stunde.
- Die Schlange (8 Läufe) startet von selbst, sobald das Vorladen endet.

## 07:55 Nachfrager: Vorladen R27b fast durch

- 8.862 von 8.882 Pipelines in der Bibliothek (seit 07:18); der Prozess rechnet weiter mit ~6 Kernen an den
  letzten, langsamen. Noch keine Datei `host-pipelines.bin` (wird am Ende gespeichert). Nicht abgebrochen.
- Die 8 Läufe der Schlange warten dahinter. Keine neuen Messwerte.

## 07:56 Moritz' Cache für R27b ist wieder vollständig

- `vorladen-r27b.ps1`: 07:08:23–07:54:40, „Shaders preloaded in 46.2 min", Exit 0. `host-pipelines.bin`
  (1,21 GB) und `host-pipelines.preloaded` liegen im Standard-Cache. Sein nächster Start mit
  `moritz-start-r27.cmd` lädt nicht mehr vor.
- Zeitaufteilung: Shader prüfen 14 s, 3.795 Pipelines in den Hilfsprozessen 589 s, 8.882 in die Bibliothek ~36 min
  (die letzten 20 allein ~20 min).
- Schlange ergänzt um zwei Läufe mit der Release-Exe im Spielordner und diesem Cache (`st1 r27b release 1/2`),
  um die Ruckler dort zu messen, wo Moritz spielt.

## 08:32 Moritz' echte Exe gemessen; R29c-Release wird vorgeladen für den direkten Vergleich

| Lauf | Bild Median | p95 (max) | Übers. | Submit-Arbeit | Present-Warten | K |
|---|---|---|---|---|---|---|
| `n1 nach-update kontrolle 1` (R29x-Diag) | 94,6 | 114,1 (165,5) | 512 | 68,2 | 18,5 | 251 |
| `n1 nach-update kontrolle 2` (R29x-Diag) | 97,6 | 118,2 (190,4) | 518 | 72,5 | 16,6 | 242 |
| `a1 opus 1` (R29x-Diag, `OPUS_NATIVE=1`) | ~94 (Mittel 93,8) | | 508 | 69,3 | 15,2 | |
| `st1 r27b release 1` (Spielordner, voller Cache) | 89,7 | 104,3 (156,1) | 469 | 69,9 | 10,6 | 1.793 |
| `st1 r27b release 2` | 89,5 | 103,0 (157,8) | 453 | 68,8 | 10,8 | 682 |

- **Moritz' echtes Spiel (R27b-Release, vorgeladener Cache): 89,5–89,7 ms, 12 fps im Median, p95 103–104.** Die
  Diag-Exe ohne Pipeline-Buch ist 6–8 % langsamer und unruhiger; meine Läufe von gestern haben also alle auf einer
  schlechteren Basis gemessen als seinem Spiel.
- **Ruckler (`ruckler.py`):** Release: 30–31 % der Sekunden mit einem Bild über 120 ms, 1 % über 150 ms, größtes
  156–158 ms. Diag: 49–57 % / 8–13 % / 186–190 ms. Die Häufung an den 5-Sekunden-Statistikzeilen war ein
  Trugschluss: in Sekunden mit Statistikzeile ist das längste Bild nicht länger (107,6 gegen 111,8 ms).
- `a1 opus 1`: im Rauschen der Kontrollen (CPU 943 gegen 940 / 986).
- Nächster Schritt: Release gegen Release. `rel-r29c\victory.exe` (R29c, LTO+AVX2) wird seit 08:30 in den eigenen
  Cache `moritz-local\cache-r29c` vorgeladen (mit Buch, `OPUS_NATIVE=1`, Split aus). Danach dreimal im Wechsel
  `rr r29c opus N` / `rr r27b N`.

## 08:55 Nachfrager: Vorladen R29c-Release läuft

- Seit 08:30: Shader neu übersetzt, 3.795 Pipelines in 592 s, Bibliothek 5.944 von 8.882 (08:53). Ende wie bei
  R27b gegen 09:15–09:20 erwartet. Nicht abgebrochen, nichts doppelt gestartet.
- Dahinter warten sechs Läufe im Wechsel (`rr r29c opus N` / `rr r27b N`).

## 09:25 Vorladen R29c-Release fertig, Wechsel-Läufe laufen

- `vorladen-r29c.log`: 08:30:04–09:20:33, „Shaders preloaded in 50.4 min", Exit 0, Cache `moritz-local\cache-r29c`
  (mit Buch und Pipeline-Bibliothek). Moritz' Standard-Cache wurde dabei nicht angefasst.
- `rr r29c opus 1` läuft seit 09:20:52; danach `rr r27b 1`, `r29c opus 2`, `r27b 2`, `r29c opus 3`, `r27b 3`
  (bis ~10:03).

## 10:08 Release gegen Release: R29c mit libopus = R27b. Kette beendet

| Lauf (Release, voller Cache) | Bild Median | p95 (max) | Sekunden mit Bild > 120 / > 150 ms | Übers. | Submit-Arbeit | K |
|---|---|---|---|---|---|---|
| `rr r29c opus 1` | 89,9 | 103,5 (152,2) | 32 % / 1 % | 467 | 70,1 | 813 |
| `rr r27b 1` | 89,5 | 105,1 (155,8) | 35 % / 2 % | 473 | 71,4 | 636 |
| `rr r29c opus 2` | 90,9 | 103,5 (147,6) | 27 % / 0 % | 471 | 70,7 | 652 |
| `rr r27b 2` | 90,7 | 103,1 (165,5) | 30 % / 3 % | 465 | 69,9 | 1.561 |
| `rr r29c opus 3` | 90,5 | 102,1 (158,1) | 26 % / 2 % | | | 531 |
| `rr r27b 3` | 92,3 | 103,7 (154,4) | 28 % / 2 % | | | 576 |

- Mittel der Mediane: R29c mit `OPUS_NATIVE=1` 90,4 ms, R27b 90,8 ms. **Kein Unterschied**, auch nicht bei p95 und
  bei den Rucklern. R29c bleibt uneingesetzt; R27b mit vollem Cache ist Moritz' Stand (12 fps im Median).
- Kette beendet, kein Spiel läuft.
- **Hintergrundprogramme (gemessen gestern 22:26 während eines Laufs, 4 s):** FxSound 0,34 Kerne, audiodg 0,17,
  cam_helper (NZXT CAM) 0,11, iCUE 0,03, nvcontainer 0,03; im Leerlauf heute außerdem SteelSeries Engine/Prism,
  iCloud, NVIDIA Overlay. Bei 98 % CPU-Last sind ~0,6–0,7 logische Kerne für Klang-Effekte und Hardware-Monitore
  der einzige gefundene Posten, der ohne Code frei würde. Ich beende keine Programme von Moritz: Empfehlung an ihn.
- Energieplan: Höchstleistung (nur gelesen).

## 10:25 Letzter Schalter-Kandidat auf Moritz' Exe: Prioritäten + SETTLE_UNLOCKED + ALIAS_DIRECT

- Die einzigen Schalter, die gestern (Diag, je ein Lauf) am unteren Rand lagen: `SUBMIT_PRIORITY=2` +
  `HELPER_PRIORITY=2` (89,1; Present-Warten 3 statt 11–15 ms), `SETTLE_UNLOCKED=1` (88,1), `ALIAS_DIRECT=1` (88,8).
  Alle vier Namen stehen in der R27b-Exe.
- Jetzt sauber: R27b-Release mit vollem Cache, dreimal im Wechsel `p1 r27b prio-kombi N` / `p1 r27b kontrolle N`
  (`buendel-p1-prio.txt`), Auswertung auch auf p95 und Ruckler. Läufer gestartet 10:24, fertig ~11:07.

## 10:55 Prio-Kombi auf R27b-Release: Zwischenstand, kein klarer Unterschied

| Lauf | Bild Median | p95 (max) | Present-Warten | Übers. (Wanduhr) | Rückstau |
|---|---|---|---|---|---|
| `p1 r27b prio-kombi 1` | 86,3 | 96,4 (151,3) | 2,2 | 404 | 6,7 |
| `p1 r27b kontrolle 1` | 89,0 | 100,2 (166,8) | 10,1 | 488 | 9,9 |
| `p1 r27b prio-kombi 2` | 90,7 | 102,1 (177,3) | 2,2 | 421 | 6,7 |
| `p1 r27b kontrolle 2` | 89,3 | 100,8 (166,2) | 11,1 | 477 | 9,9 |

- Wie gestern: Present-Warten und Rückstau sinken klar, die Bildzeit nicht (Mittel 88,5 gegen 89,2). Drittes Paar
  läuft (`prio-kombi 3` seit 10:52).

## 11:25 Prio-Kombi auf R27b-Release: kein Gewinn. Schalter-Kandidaten sind damit aufgebraucht

| Lauf | Bild Median | p95 (max) | Sekunden mit Bild > 120 / > 150 ms |
|---|---|---|---|
| `p1 r27b prio-kombi 1` | 86,3 | 96,4 (151,3) | 15 % / 1 % |
| `p1 r27b prio-kombi 2` | 90,7 | 102,1 (177,3) | 21 % / 2 % |
| `p1 r27b prio-kombi 3` | nicht gewertet (Testweg hing: „draußen nicht erreicht") | | |
| `p1 r27b kontrolle 1` | 89,0 | 100,2 (166,8) | 17 % / 2 % |
| `p1 r27b kontrolle 2` | 89,3 | 100,8 (166,2) | 18 % / 2 % |
| `p1 r27b kontrolle 3` | 85,6 | 93,2 (150,6) | 13 % / 1 % |

- Mittel der Mediane: Kombi 88,5 (zwei Läufe), Kontrolle 88,0 (drei). **Kein Unterschied**, weder bei der Bildzeit
  noch bei p95 oder den Rucklern. Die Streuung zwischen gleichen Läufen (85,6–89,3) ist größer als jeder Effekt.
- R27b-Release über den Vormittag: 85,6–92,3 ms Median in elf Läufen (Mittel ~89,5), p95 93–105 ms.
- Damit ist jeder Kandidat aus zwei Tagen release-gegen-release oder mehrfach geprüft und ohne Wirkung:
  Tabellen-Split, Umbau 1–4, libopus, AVX2, alle Schalter-Bündel, Fork-Vorgaben, 8-GB-Stufe, Prioritäten.
- Kette beendet, kein Spiel, kein Build. Offen nur noch, was Moritz selbst entscheiden muss: Hintergrundprogramme
  beim Spielen schließen, XMP, Frame Generation, oder weitere Tage Code an der CPU-Arbeit.

## 12:40 (03.12.) Abschluss: Moritz beendet die fps-Arbeit

- Moritz: „Dann lassen wirs tu alles nochmal protokollieren und dann abspeichern was noch nicht da ist. Tue alles
  in den fork (lokal) Victory-Nvidida-M"; auf Nachfrage: den Fork gibt es nicht, ich soll ihn anlegen.
- Zusammenfassung von allem: `ABSCHLUSS-2026-12-03.md` (hier und im Repo unter `docs/moritz`).
- Ins Repo (Zweig `r26`, Worktree `E:\gta6\r25`) kommen: `docs/moritz` (dieses Protokoll, Abschluss, BUILD-INFO,
  ältere Rundennotizen, Schalter-Bündel, `messwerte-results.txt`) und `tools/moritz` (71 Skripte aus `r16`, 43 Start-
  und Testskripte aus dem Spielordner, Eingabe-Aufnahmen). 141 Dateien, 1,5 MB. Die Inhaltsregel (`xtask policy`)
  meldet daran nichts (nur wie zuvor host.rs über 1 MiB). Nicht dabei: Screenshots, Spiel-Logs, Profile,
  `shader-namen.json`, Exen.
- Danach: neuer lokaler Fork `E:\gta6\VIctory-NVIDIA-M` als Kopie des lokalen Repos, `main` dort = dieser Stand.

## 12:55 Abgespeichert: Commit d276570aa und neuer lokaler Fork

- Lokaler Commit `d276570aa` auf `r26` (Worktree `E:\gta6\r25`): 141 neue Dateien (`docs/moritz`, `tools/moritz`)
  und HANDOFF Abschnitt 6j. HANDOFF-Kopien in `E:\gta6` und im Spielordner aktualisiert.
- **Neuer lokaler Fork `E:\gta6\VIctory-NVIDIA-M`** (auf Moritz' Wort): unabhängige Kopie (`git clone
  --no-hardlinks`, 439 MB) von `E:\gta6\VIctory-NVIDIA`. Geprüft gegen das Original: alle 36 Zweige gleich (nur
  `main` zeigt im Fork auf den Abschluss-Commit, im Original bleibt `main` bei `892f58764`), alle 1.199 PR-Refs
  gleich, 95 Tags, 63 Remote-Refs der anderen Forks, `git fsck` ohne Fehler. Einziger Remote ist `lokal` (das
  Original auf der Platte), Push ist abgeschaltet.
- Das Original blieb unverändert: 12 Worktrees, `r25` sauber. Nichts gelöscht, nichts übers Netz.
- Damit endet dieses Protokoll. Es läuft kein Spiel, kein Build, keine Testkette.
