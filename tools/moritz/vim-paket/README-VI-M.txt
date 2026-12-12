VI-M 50.2 - lokaler Fork (larp + VIctory-NVIDIA-M). Nur lokal, nirgends hochladen.

Starten:   series-s.cmd  (wie bisher bei larp, Series-S-Modus)   oder   series-x.cmd
           Der erste Start fragt in einem Fenster, wo das Spiel liegt (der Ordner mit
           game_scarlett_master.exe). Spaeter aendern: spielordner.cmd.
Menue:     F1 (F10 geht auch). Controller: View+Menu, beim DualShock Share+Options.
Werte:     F9 zeigt Bildzeit und VRAM.
Log:       logs\play-DATUM_UHRZEIT-series-s.log, fuer jeden Lauf eine eigene Datei.

VI-M 50.2 (12.12.): Schutz gegen den Absturz aus 50.1 (12.12. 04:35, im NVIDIA-Treiber).
  - Start: VI-M-50.2-starten.cmd. Der erste Start bereitet die Pipelines neu vor (etwa 20 Minuten).
  - Der Treiber uebersetzt im Spiel keine Shader mehr im Hintergrund nach. Wieder an:
    set VIM_LARP_D3D12_BACKGROUND=on im Starter.
  - Kann ein paar fps kosten. Zum Vergleich: VI-M-50.1-starten.cmd.

VI-M 50.1 (12.12.): larp komplett auf dem neuesten Stand, 1680x1050 immer.
  - Start: VI-M-50.1-starten.cmd. Raytracing ist an.
  - Das Spiel rechnet immer genau 1680x1050 (dein Monitor). Andere Groesse:
    set VIM_LARP_RESOLUTION=1920x1080 im Starter.
  - Menues und HUD passen ganz ins Bild, links und rechts fehlt nichts mehr.
  - Weniger CPU-Arbeit beim Aufnehmen und beim Fahren, Schutz gegen Abstuerze aus 49.
  - Deutsch: im Spiel einmal Settings > Interface > Language > Deutsch.
  - Zurueck: VI-M-49-starten.cmd (rechnet 1920x1080).

VI-M 49 Test (12.12. nachts): Schutz gegen Abstuerze. VI-M-49-starten.cmd, Raytracing an.

VI-M 48 (12.12. nachts): larp neu + Teile aus vodka, DarlingLucia, Delusion, Revive.
  - Spiel auf Deutsch (Menues, Untertitel). Zurueck: set VIM_LARP_GAME_LANGUAGE=system im Starter.
  - Mausrad zoomt durch das Zielfernrohr (Scharfschuetzengewehr, beim Zielen).
  - Schnelle Mausschwenks gehen bei Rucklern nicht mehr verloren. Bunte Wasserraender weg.
  - larp-Shader-Fixes: der erste Start baut die Shader neu (~1 Stunde).
  - Start: VI-M-48-starten.cmd.
  - VI-M-48exp1-starten.cmd: + zwei CPU-Experimente (Thread-Prioritaeten, Lesen ohne Sperre).
  - VI-M-48exp2-starten.cmd: rechnet genau 1680x1050 (dein Monitor) + Fix fuer schnelle Drehungen.

VI-M 47 (11.12. spaet nachts): larp auf dem neuesten Stand + vodka.
  - 47 neue larp-Aenderungen, darunter 10 Shader-Fixes: der erste Start baut die Shader
    neu (~1 Stunde). Der Cache von 46.2 bleibt, zurueck geht ohne Neubau.
  - Von vodka: schnellere Deskriptor- und Speicher-Pfade (weniger CPU).
  - Der Ladecache bleibt (VI-M behaelt seinen Textur-Decoder).
  - Start: VI-M-47-starten.cmd. Zurueck: VI-M-46.2-starten.cmd.
  - VI-M-47exp1-starten.cmd: 47 + Join-Wake (weckt die Arbeiter-Threads des Spiels frueher,
    aus vodka #512). Nur lokal gebaut. Aus mit set VIM_LARP_JOIN_WAKE=0.

VI-M 46.2 (11.12. nachts): wie 46.1, nur ein Fix.
  - Q oder E halten steuert den Stick erst, wenn du die Maus deutlich ziehst.
    Vorher lief Jason beim Trinken (Q) zur Seite. Kein Shader-Neubau.
  - Start: VI-M-46.2-starten.cmd.

VI-M 46.1 (11.12. abends): wie VI-M 46, nur ein Fix.
  - Tastenbilder fuer den rechten Stick zeigen wieder die Maus statt J
    (z.B. Kofferraum knacken). Kein Shader-Neubau.
  - Start: VI-M-46.1-starten.cmd. Zurueck: VI-M-46-starten.cmd.

VI-M 46 (11.12. spaetnachmittags): ganz larp main eingebaut (Merge), VI-M ist wieder auf larp-Stand.
  - Alles, was larp seit dem 08.12. gemacht hat (660 Commits), dazu VI-Ms eigene Sachen:
    Q/E, Esc-Pause, 6 Worker, Maus-Thread, Trainer, Spielzeit.
  - Erster Start baut die Shader neu (etwa eine Stunde).
  - VI-M-46exp1-starten.cmd = Maus-Thread an.
  - Zurueck: VI-M-45-starten.cmd.

VI-M 45 (11.12. nachmittags): kleine larp-Fixes, sonst wie VI-M 44.
  - Etwas weniger CPU-Arbeit beim Durchsuchen des Spielspeichers (#3091).
  - Absicherungen gegen kaputte Daten (#4927, #3557, #2232).
  - VI-M-45exp1-starten.cmd = Maus-Thread an.
  - Kein fps-Unterschied im Autotest. Zurueck: VI-M-44-starten.cmd.

VI-M 44 (11.12. nachmittags): larp-Fixes, sonst wie VI-M 43.
  - Weniger Sperren bei den zusaetzlichen Aufnahme-Threads (CPU, #2697).
  - F10 zeigt deine Spielzeit (Sitzung und gesamt); die Summe steht in
    data\7952987A\playtime.txt (#3649). F9 nennt das VRAM-Ziel (#2220).
  - VI-M-44exp1-starten.cmd = Maus-Thread an.
  - Kein fps-Unterschied im Autotest. Zurueck: VI-M-43-starten.cmd.

VI-M 43 (11.12. mittags): kleine larp-Fixes, sonst wie VI-M 42.
  - Das Spielfenster ist beim Start schwarz statt weiss (#2783).
  - F10 > Steuerung: der Standard-Hinweis nennt die Taste deines Profils (#4215).
  - VI-M-43exp1-starten.cmd = Maus-Thread an.
  - Kein fps-Unterschied. Zurueck: VI-M-42-starten.cmd.

VI-M 42 (11.12. vormittags): 27 neue larp-Fixes, sonst wie VI-M 41.
  - Weniger kleine CPU-Arbeit (copystat, Marker, FSR), Frame-Generation gibt
    alte Eingaben frei, zwei fehlende Sampler: weniger Neukompilieren beim Start.
  - Raytracing robuster (Grenzpruefung, NaN-Ecken), Textur-Layouts geprueft.
  - VI-M-42exp1-starten.cmd = Maus-Thread an.
  - Kein fps-Unterschied. Zurueck: VI-M-41-starten.cmd.

VI-M 41 (11.12. morgens): zwei kleine Fixes aus larp, sonst wie VI-M 40.
  - Zahlen in LARP_-Schaltern mit Leerzeichen werden gelesen (#1274),
    Menuetexte fuer volumetrics_quality (#5840).
  - VI-M-41exp1-starten.cmd = Maus-Thread an.
  - Kein fps-Unterschied. Zurueck: VI-M-40-starten.cmd.

VI-M 40 (11.12. morgens): larps neues Release v1.3.1 ist drin.
  - F10: Sichtfeld (FOV), Vignette/Filmkorn/Linsenreflexe abschaltbar, Wetter-Fix (aus).
    Standard bleibt wie das Spiel, solange du nichts umstellst.
  - Maus/Tastatur: Tab + Q wechselt das Rad auch im Auto; Strg ist B in Kino-Kamera.
  - Alles von VI-M 39 bleibt (VI-M-40exp1-starten.cmd = Maus-Thread an).
  - Kein fps-Unterschied. Zurueck: VI-M-39-starten.cmd.

VI-M 39 (11.12. frueh): drei kleine Sicherheits-/Stabilitaets-Fixes aus larp.
  - Loader nimmt Spiel-DLLs nur aus dem Spielordner (#4359), Absturzbericht geht
    bei langem Pfad nicht mehr verloren (#2265), Warnung bei falschem LARP_LOG (#3303).
  - Alles von VI-M 38 bleibt (VI-M-39exp1-starten.cmd = Maus-Thread an).
  - Kein fps-Unterschied. Zurueck: VI-M-38-starten.cmd.

VI-M 38 (11.12. frueh): Tasten und Klicks gehen bei Rucklern nicht mehr verloren.
  - larp #3364: jeder kurze Druck (Taste, Mausknopf, Mausrad-Raste) kommt beim Spiel
    an, auch wenn ein Bild lange dauert; zwei schnelle Drucke bleiben zwei.
  - Maus-Thread-Schalter von VI-M 37 bleibt (VI-M-38exp1-starten.cmd = an).
  - Kein fps-Unterschied. Zurueck: VI-M-37-starten.cmd.

VI-M 37 (11.12. nachts): neuer Schalter fuer die Maus, sonst wie VI-M 36.
  - Eigener Maus-Thread (aus vodka): die Mausbewegung wird gezaehlt, wenn sie kommt,
    und wartet nicht mehr auf den vollen Spiel-Thread. Im Standard AUS.
  - VI-M-37exp1-starten.cmd: gleiche exe, Maus-Thread AN. Bitte fuehlen, ob die
    Kamera ruhiger/direkter folgt (und ob Karte, Menue, Q/E noch gehen).
  - Zurueck: VI-M-36-starten.cmd.

VI-M 36 (11.12. nachts): 10 weitere Fixes aus larp, alles von VI-M 35 bleibt.
  - #1025: weniger CPU-Arbeit beim Abgleich der Puffer mit dem Spielspeicher.
  - #4011: Barrieren halten ihre Texturen fest, bis die Liste fertig ist (Absturzschutz).
  - #3372: haengt die Grafikkarte, erkennt das Spiel das statt ewig zu warten.
  - kleine Zaehler- und Log-Fixes. Kein fps-Unterschied. Zurueck: VI-M-35-starten.cmd.

VI-M 35 (10.12. nachts): rund 40 Fixes aus larp, alles von VI-M 34 bleibt.
  - #4283: beim Pipeline-Bauen nimmt ein verspaeteter Thread dem neuen Bild keine
    Wartezeit mehr weg (gleichmaessigere Bilder, wenn Shader nachgeladen werden).
  - Steuerung/Menue: Tastatur-Fahren im Menue ohne Neustart umschalten (#1893),
    Eingabe nach F10 wieder frei (#3669), Karte ziehen bei schneller Maus (#2670).
  - FSR-Bibliotheken laden sicherer (#4257), viele kleine Absturz-Fixes.
  - Kein grosser fps-Sprung erwartet. Zurueck: VI-M-34-starten.cmd, VI-M-33-starten.cmd.

VI-M 34 (10.12. nachts): ein kleiner Fix und ein neuer Schalter, alles von VI-M 33 bleibt.
  - #5712: kleiner Fehler im Systemteil behoben.
  - #5706 (neu, aus): die Befehlslisten koennen auf einem eigenen Thread an die
    Grafikkarte gehen, damit der Spiel-Thread frueher weitermacht.
  - Kein fps-Unterschied im Standard. Zurueck: VI-M-33-starten.cmd, VI-M-32-starten.cmd.

Experiment (10.12. nachts), auf VI-M 34:
  - VI-M-34exp1-starten.cmd: VI-M 34 mit dem eigenen Abgabe-Thread an
    (LARP_SUBMIT_AHEAD=1). Gleiche exe, nur der Schalter. Bitte auf Ruckler achten.

VI-M 33 (10.12. abends): weniger CPU-Arbeit je Bild, erstes Stueck aus vodka.
  - larp #5646: der Abgleich mit dem Spielspeicher macht weniger Sperren und
    weniger Speicher-Zuteilungen.
  - aus vodka (von skuza-oss, mit Dank): gleiche Puffer noch einmal gesetzt = nichts
    neu aufnehmen; die Draw-Zaehler stoeren sich zwischen den Threads nicht mehr.
  - #5681, #5676: kleine Fehler behoben.
  - Kein grosser fps-Sprung erwartet. Zurueck: VI-M-32-starten.cmd, VI-M-31-starten.cmd.

Experiment (10.12. abends), auf VI-M 33:
  - VI-M-33exp1-starten.cmd: gleiche Pufferansichten in einer Liste wiederverwenden
    (aus vodka). Bitte auf Bildfehler achten (falsche oder flackernde Flaechen).

VI-M 32 (10.12. abends): drei kleine Fixes aus larp, alles von VI-M 31 bleibt.
  - #5635, #5648, #5663: kleine Fehler beim Laden und im Systemteil behoben.
  - Kein fps-Unterschied erwartet. Zurueck: VI-M-31-starten.cmd, VI-M-30-starten.cmd.

VI-M 31 (10.12. abends): neun Stuecke aus larp, alles von VI-M 30 bleibt.
  - #3345 + #5548: stuerzt das Spiel ab, steht mehr im Log, und der Absturz-Melder
    stuerzt nicht mehr selbst ab.
  - #5614: F10 zeigt, welche Startwerte gerade von aussen (Starter) gesetzt sind.
  - #5567, #5576, #5584, #5591, #5594, #5632: kleine Absturz- und Speicherfehler behoben.
  - Kein grosser fps-Sprung erwartet. Zurueck: VI-M-30-starten.cmd, VI-M-29-starten.cmd.

VI-M 30 (10.12. nachmittags): neun Stuecke aus larp, alles von VI-M 29 bleibt.
  - #5524: im Waffenrad beim Fahren gehen linke und rechte Maustaste weiter.
  - #5573: die Threads, die die Bilder aufnehmen, behalten ihren eigenen Vorrat an
    Befehlsspeichern (weniger Warten untereinander).
  - #5538, #5522, #5507, #5543, #5556, #5557, #5561: kleine Absturz- und Speicherfehler behoben.
  - Kein grosser fps-Sprung erwartet. Zurueck: VI-M-29-starten.cmd, VI-M-28-starten.cmd.

Experimente (10.12. nachmittags), zum Ausprobieren, alle auf VI-M 29:
  - VI-M-29exp1-starten.cmd: grosse Texturstufen entkachelt die Grafikkarte statt der CPU (#5479).
  - VI-M-29exp2-starten.cmd: Raytracing-Fehlerkorrektur (#5464) + Raytracing schneller (#5498).
  - VI-M-29exp2.1-starten.cmd: nur Raytracing schneller (#5498).

VI-M 29 (10.12. nachmittags): sieben Fehlerkorrekturen aus larp, alles von VI-M 28 bleibt.
  - #5470: Schatten-Kopien werden freigegeben, ohne dass andere Threads darauf warten muessen.
  - #5488, #5469, #5473, #5480, #5484, #5490: kleine Absturz- und Speicherfehler behoben
    (Grafikspeicher, Raytracing-Reihenfolge, Hintergrund-Aufgaben).
  - Kein grosser fps-Sprung erwartet. Zurueck: VI-M-28-starten.cmd, VI-M-27-starten.cmd.

VI-M 28 (10.12. mittags): zwei Fehlerkorrekturen aus larp, alles von VI-M 27 bleibt.
  - #5461: beim schnellen Nachladen (DirectStorage) haelt jeder Lesevorgang seine Datei fest,
    bis er fertig ist. Vorher haette das Spiel die Datei mitten im Lesen schliessen koennen
    (moeglicher Absturz).
  - #5466: eine Sperre im Grafikspeicher wird nicht mehr versehentlich aufgehoben.
  - Kein fps-Unterschied erwartet. Zurueck: VI-M-27-starten.cmd, VI-M-26-starten.cmd.

VI-M 27 (10.12. mittags): deine zwei Experimente sind jetzt fest drin, 6 Threads weiter Standard.
  - Aus Exp1: Q halten + Maus = linker Stick, E halten + Maus = rechter Stick (Kofferraum,
    Schloesser usw.), Q+E zusammen wie bisher (Kurzschliessen). Kurz tippen ohne Maus bleibt
    Deckung / Benutzen, im Auto bleiben Q und E Radio und Hupe. Die Symbole zeigen Q / E.
    Dazu liest larp die Tastatur aus den Fensternachrichten (larp #5382).
    Ausschalten: in einem Starter  set VIM_LARP_QE_STICKS=0
  - Aus Exp2: eine Textur, der noch Stufen fehlen, wird nicht gezeigt; die alte, vollstaendige
    bleibt stehen (larp #5405, gegen das schwarze Einblenden beim Drehen).
    Ausschalten: in einem Starter  set VIM_LARP_FILLED_LEVELS=0
  - Zurueck: VI-M-26-starten.cmd, VI-M-25-starten.cmd (die Exp-Starter gibt es weiter).

VI-M 26 (10.12.): ein Stueck aus larp (#5409), 6 Threads weiter Standard.
  - Zwei Stellen im Grafikteil warten nicht mehr auf eine gemeinsame Sperre (Bildaufbau-Hilfe fuer
    DLSS/FSR und das Fuellen von Puffern): etwas weniger Warten zwischen den Threads.
  - Kein grosser fps-Sprung erwartet. Zurueck: VI-M-25-starten.cmd, VI-M-24-starten.cmd.

VI-M 25 (10.12. vormittags): drei Dinge aus larp, 6 Threads weiter Standard.
  - #5399: beim Nachladen von Texturen werden Upload-Puffer nur einmal freigegeben und die
    betroffenen Plaetze in einem Durchgang gesucht (weniger Prozessorarbeit beim Streaming).
  - #5132: ungueltige Werte im Hall-Effekt werden zu Stille statt den Ton kaputt zu machen.
  - #5386: kleiner Fix beim Laden von exe/DLLs.
  - Zurueck: VI-M-24-starten.cmd, VI-M-23-starten.cmd.

VI-M 24 (10.12. morgens): fuenf kleine Fixes aus larp main, 6 Threads weiter Standard.
  - #5356: der DirectStorage-Zwischenspeicher hoert auf zu wachsen, bevor die Platte voll ist
    (laesst 10 GB frei).
  - #5312, #5313, #5355, #5321: kleine Korrekturen bei Schaltern und Pfaden.
  - Kein fps-Unterschied erwartet. Zurueck: VI-M-23-starten.cmd, VI-M-22-starten.cmd.

VI-M 23 (10.12. frueh): fuenf neue larp-PRs, 6 Threads weiter Standard.
  - #5349: der Controller-Thread sucht nur noch alle 8 ms nach neuen Geraeten statt jede
    Millisekunde (etwas weniger Prozessorlast; ein abgezogener Controller wird sofort bemerkt).
  - #5329: ein Shader (Partikel-Kugel) liest keine Muell-Adressen mehr (ein Shader wird neu gebaut).
  - #5305: 3D-Texturen mit Mip-Stufen werden an der richtigen Stelle gelesen (wie die Hardware).
  - #5323, #5283: kleine Korrekturen (Rundung, Schalter LARP_CARD_TIMES).
  - Zurueck: VI-M-22-starten.cmd, VI-M-21-starten.cmd.

VI-M 22 (10.12. frueh): zehn Fixes aus larp main, 6 Threads weiter Standard.
  - #5210/#5133: ein beim Speichern abgebrochener Spielstand verdraengt nicht mehr den letzten
    vollstaendigen (Schutz fuer deine Spielstaende bei Absturz waehrend des Speicherns).
  - #4355: der Shader-Zwischenspeicher schreibt Eintraege ganz auf die Platte, bevor er sie
    benutzt; leere (kaputte) Eintraege werden neu erzeugt statt ewig benutzt.
  - #5145: freigegebene Deskriptor-Plaetze werden geleert, bevor sie wiederverwendet werden.
  - Kleinere: #4659, #5173, #5195 (Laden der exe/DLLs), #5233 (Videos), #5128 (Netz), #4447 (Ton beim Beenden).
  - Nicht genommen: larp main komplett (39 Dateien mit Konflikten) und sechs Fixes mit Konflikten.
  - Zurueck: VI-M-21-starten.cmd, VI-M-20exp1-starten.cmd.

VI-M 21 (10.12. nachts): drei Dinge aus larp, 6 Threads weiter Standard.
  - larp main #4477: das Spiel wartet an einer Stelle nicht mehr in einer Dauerschleife auf
    die Grafikkarte, sondern schlaeft, bis sie fertig ist (ein Kern weniger belegt). Aus:
    LARP_OPT_FENCE_WAIT=0 (im Starter: set VIM_LARP_OPT_FENCE_WAIT=0).
  - #5119: Kopien von Buffer-Objekten kommen aus vorhandenen Grafik-Heaps statt je einer eigenen
    Speicherzuteilung (weniger Arbeit, wenn viel Neues geladen wird).
  - #5122: ein Korrektheits-Fix bei Kopien zwischen Buffern.
  - Zurueck: VI-M-20-starten.cmd (VI-M 20exp1).

VI-M 20exp1 (10.12. 0:40): 6 Threads fuer die Befehlslisten sind Standard.
  - Moritz: spielt sich viel besser als ohne, auch wenn die langsamsten Bilder laenger sind.
  - Gilt fuer jeden Start ueber launch.ps1 (auch die aelteren VI-M-Starter).
  - Ohne Threads: VI-M-20-ohne-threads-starten.cmd.
  - Starter koennen jede Einstellung als VIM_LARP_<NAME> mitgeben (launch.ps1 loescht LARP_ aus der Shell).

VI-M 20 (10.12. nachts): zwei weitere larp-PRs.
  - #4910: beim Zielen (Streaming-Schub) behaelt das Aenderungsprotokoll der Deskriptoren alle
    Aenderungen; vorher sah der Durchgang dann jeden der ~90.000 Slots an (etwa 0,1 s).
  - #4914: der Zwischenspeicher der Befehlslisten waechst in einer Zwischenstufe (1 MiB).
  - VI-M-20exp1-starten.cmd: dasselbe mit 6 Threads fuer die Befehlslisten (wie VI-M 19exp1).
  - Nicht gemessen; Moritz testet von Hand. Zurueck: VI-M-19-starten.cmd, VI-M-18-starten.cmd.

VI-M 19 (9.12. nachts): zwei neue larp-PRs.
  - #5104: fertige Befehlslisten werden auf einem Hilfsthread (larp-reaper) zurueckgesetzt, nicht
    mehr auf dem Thread, der die Bilder abschickt.
  - #4774: kleine Lesekopien (bis 1 KiB) gehen ueber einen schnelleren Weg.
  - Nicht gemessen; Moritz testet von Hand. Zurueck: VI-M-18-starten.cmd oder VI-M-17-starten.cmd.

VI-M 18 (9.12. abends): Kopien gehen frueher zur Karte.
  - Hochzuladende Daten gehen zur Karte, sobald ein halbes Megabyte wartet, nicht erst mit dem
    naechsten Bild (aus larp PR #4495). Gemessen (5 Paare): etwa 0,5 fps mehr als VI-M 17, das langsamste
    1 % gleich oder etwas besser. Aus: in launch.ps1 die Zeile mit LARP_EARLY_COPIES.
  - Strg+F5 erzwingt den Zu-Fuss-Modus (vorher F5 allein; das ist die Trainer-Taste und schaltete
    ihn mit, dann fuhr das Auto mit den Maustasten).
  - NVIDIAs Hintergrund-Compiler wird wieder gebremst wie in VI-M 17 (17.1 war beim Fahren schlechter).
  - Zurueck: VI-M-17-starten.cmd.

VI-M 17.1 (9.12. nachmittags, zurueckgezogen: beim Fahren 13-15 fps): weniger Ausreisser.
  - Das langsamste 1 % der Bilder etwa 5-6 ms kuerzer als in VI-M 17 (gemessen, 3 Laeufe je Seite),
    der Durchschnitt gleich.
  - Der Haenger-Messer aus VI-M 15.1 ist aus (er kostete selbst etwa 3 ms in den langsamsten Bildern).
    Wieder an fuer die Fehlersuche: in launch.ps1 die Zeile mit LARP_HITCH_CPU.
  - NVIDIAs Hintergrund-Compiler wird nicht mehr ausgebremst (LARP_D3D_BG = 'free' in launch.ps1).
  - Zurueck: VI-M-17-starten.cmd (alte Exe bin\larp.exe.vim17).

VI-M 17 (9.12. vormittags): weniger Arbeit pro Draw.
  - 13 neue larp-PRs der Nacht: Tabellen und Textur-Uebergaenge pro Befehlsliste billiger,
    Pipeline-Worker bauen denselben neuen Shader nicht mehr doppelt (beim Fahren in neue Gegenden),
    Texturen im Hintergrund auf 2 Threads entpackt.
  - Gemessen: langsamstes 1 % der Bilder etwa 1,8 ms kuerzer, Durchschnitt etwa 0,6 ms. Bilder gleich.
  - Shader sind schon gebaut. Alte Exe: bin\larp.exe.vim16, Start mit VI-M-16-starten.cmd.
  - Tipp: Process Lasso bremst das Spiel, wenn das Fenster nicht vorne ist. In Process Lasso
    rechts auf larp.exe -> ProBalance -> Ausschliessen.

VI-M 16 (9.12. frueh): gleichmaessigere Bilder.
  - Die Befehlslisten des Spiels werden wieder auf seinem eigenen Thread uebersetzt
    (LARP_DEFER_RECORD=0 in launch.ps1). Mit den 4 Workern aus VI-M 14 sprang die Bildzeit von
    Bild zu Bild (mal 15 ms, mal 80 ms). Gemessen: das langsamste 1 % der Bilder 84 -> 60 ms
    (1%-Lows etwa 12 -> 16,5 fps), im Durchschnitt etwa 0,5 fps weniger. Zurueck: in launch.ps1
    die Zeile mit LARP_DEFER_RECORD = 'worker' wieder einschalten.
  - Neu moeglich: options.ini frame_rate = 20 (auch 15, 25). Dann kommt jedes Bild nach 50 ms,
    sehr gleichmaessig; Einbrueche bleiben bei etwa 60 ms. Steht bei dir weiter auf 30.
  - larp main von gestern Abend (Archive ca. 4x schneller gelesen u. a.) und 17 CPU-PRs, gegen
    Haenger beim Fahren (Texturen neben dem Spiel-Thread entpackt) und weniger Arbeit je Draw.
  - Haenger-Zeilen im Log sagen jetzt, welche Threads waehrend eines langen Bildes rechneten.
  - Die Shader sind neu, aber schon gebaut (die Testlaeufe der Nacht nutzten deinen Cache).
  - Sicherung: VI-M 15 komplett in E:\gta6\VI-M-Stable-spiel (mit Cache und Spielstaenden),
    hier liegt die alte Exe als bin\larp.exe.vim15.

VI-M 15 (8.12. nachmittags): auf dem neuen larp-Stand.
  - larp main von heute frueh (191 Aenderungen) eingebaut, unsere Sachen bleiben drin.
    Von larp neu dabei u. a.: Scheinwerfer im Auto liegen auf X (vorher B, falsch),
    mehrere Tasten je Laufrichtung in controls.ini, sauberere Fence-Verwaltung,
    Italienisch als Sprache.
  - Unser NVIDIA-Fix fuer die Nutzerdaten der Shader (#2811) bleibt an: larp hatte die
    NVIDIA-Erkennung mit seinem Rueckbau von LARP_HOST_FLOAT mit entfernt.
  - LARP_HOST_FLOAT gibt es nicht mehr (larp hat es zurueckgenommen; bei uns brachte es nichts).
  - fps wie VI-M 14 (gemessen ohne Frame-Generation: 22,7 / 20,8 / 19,5, im Rauschen).
  - Gemessen und NICHT drin: 5 Shader-Uebersetzer-PRs (#3459, #3482, #3625, #3458, #3510):
    kein fps-Gewinn und schwarze Flecken auf Kleidung und Haut. Liegen im Zweig vim-15-shader.
  - Kein Shader-Neubau noetig (der Pipeline-Cache wird nur einmal neu geladen, ein paar Minuten).
  - Alter Stand: bin\larp.exe.vim14.

VI-M 14 (8.12. nachts): mehr fps ohne Frame-Generation.
  - Die Befehlslisten des Spiels werden auf 4 eigenen Threads uebersetzt, waehrend das Spiel
    weiterzeichnet (larp #2766, bei larp nur zum Ausprobieren). Gemessen ohne Frame-Generation in
    der offenen Welt: etwa 4 ms pro Bild weniger, ca. 21,5 -> 23,5 fps. Ausschalten in launch.ps1:
    die Zeile LARP_DEFER_RECORD mit # davor.
  - Neu zum Ausprobieren: LARP_RT=off (Raytracing aus, larp #676). Bei dir kein Gewinn gemessen.
  - Raytracing intern etwas sparsamer (larp #1444, #2335).
  - Gemessen und NICHT drin (kein Gewinn): 7 Shader-PRs (#2691, #1967, #2805, #2692, #1968,
    #1965, #2088), Wave32-Barrieren (#772), Mesh-Faltung, Async Compute, Karten-Budget aus,
    Grafik alles auf niedrig, sehr kleine Renderaufloesung. Die Bildzeit haengt an festen
    Kosten von ~34 ms plus ~2 ms je 1000 Draws.
  - Kein Shader-Neubau noetig.
  - Alter Stand: bin\larp.exe.vim13-1.

VI-M 13.1 (8.12. nachts): Ton.
  - Der Hall (Faltung) wird nicht mehr im Ton-Thread des Spiels gerechnet, sondern in eigenen
    Threads (larp #2791, nur dieser Teil). Gegen Knistern in Schiessereien. Hall ganz aus:
    LARP_DSP_REVERB=0 in launch.ps1.
  - Alter Stand: bin\larp.exe.vim13.

VI-M 13 (7./8.12. nachts): neuer larp-Stand und ausgewaehlte PRs.
  - ERSTER START: Shader werden neu gebaut (zuletzt ~15 Min). Spiel offen lassen.
  - Frame-Generation (FSR 2x): das eigene Auto zieht keine Schlieren mehr ueber die Strasse,
    sein Schatten flackert nicht, kein verschmierter Rand beim Kameradrehen (larp #2306/#2307,
    an von selbst; abschalten: LARP_FG_CAR_FIX=0, LARP_FG_EDGE_FIX=0).
  - NVIDIA: Autos, Schilder, Gesichter werden nicht mehr schwarz/grau oder blinken (#2811).
  - Reflex aus: 3 Bildpuffer, hoechstens 1 Bild Vorlauf, weniger Verzoegerung (#1962).
  - Grafikspeicher voll: ungenutzte Reserven werden freigegeben (#2712), beim Umstellen der
    Grafik werden alte Mip-Texturen geleert (#2784, nur dieser Teil).
  - CPU: weniger Arbeit beim Texturwechsel (#2694), Deskriptor-Woerter gepackt (#2776),
    Hall-Effekt mit AVX2 (#2264), XMA-Ton mit AVX (#2818), Slots aufgeraeumt (#2640).
  - Weggelassen: #2772 (baut die Maussteuerung um, deine Q/E/Esc-Sachen bleiben), #2007,
    #2586 (Schatten-Bloecke kamen damit frueher), #2791/#2819 (Ton), #2634 (zu tief).
  - Alter Stand: bin\larp.exe.vim12-2.

VI-M 12.2 (7.12. spaet): Knack-Hinweis und 720p hochgerechnet.
  - Auto knacken: der Hinweis zeigt jetzt Q und E statt D und Maus (die zwei Symbole
    "linker Stick nach rechts" und "rechter Stick nach links").
  - Bild: das Spiel rechnet intern in 1280x720, DLSS rechnet auf 1920x1080 hoch
    (upscaler = dlss, upscaler_mode = quality). Etwa +25 % fps gegenueber 1080 nativ.
    Alte Einstellungen: data\7952987A\settings.ini.vor-720-dlss.
  - Alter Stand: bin\larp.exe.vim12-1.
  - Nachtrag: intern 1472x832 (upscaler_mode = ultra quality), sieht besser aus als 720p und
    kostet kaum mehr. Frame-Generation 2x per FSR: DLSS-Frame-Generation gibt es erst ab
    RTX 40, die RTX 2080 kann sie nicht (deshalb war im Spiel nichts zu sehen). FSR 2x kostet
    etwas Verzoegerung bei der Kamera; fuehlt sie sich zu schwammig an: F1 > Frame-Generation aus.
    Alte Einstellungen: data\7952987A\settings.ini.vor-fg-2x.

VI-M 12.1 (7.12. abends): Auto knacken und Bild.
  - Auto knacken: auf dem Fahrersitz Q und E zusammen halten. Dann druecken beide Sticks nach
    innen (linker nach rechts, rechter nach links), die Maus hoch/runter bewegt beide hoch/runter.
  - Bild: 1920x1080, nativ gerechnet (DLSS nur als Kantenglaettung), Wassersimulation hoch
    (gegen die bunten Wasserraender). Alte Einstellungen: data\7952987A\settings.ini.vor-1080-nativ.
  - Alter Stand: bin\larp.exe.vim12.

VI-M 12 (7.12. nachmittags): mehr CPU frei, DLSS billiger, Wasser-Fixes.
  - ERSTER START: Shader werden neu gebaut (Wasser-Korrekturen im Uebersetzer), zuletzt ~15 Min.
    Spiel offen lassen.
  - DLSS: auf der RTX 2080 jetzt Preset E statt M (larp #2546). Deutlich weniger Rechenzeit auf
    der Karte, Bild etwas weicher. Zurueck zu M: in launch.ps1 LARP_DLSS_PRESET = 'M' setzen.
  - F10 > Leistung > "Weltdichte & Draw-Calls": Menschendichte, Verkehrsdichte, Sichtweiten-
    Skala, live (larp #2563). Weniger = weniger CPU-Arbeit.
  - Weniger CPU: mimalloc-Speicherverteiler (larp #2100), #2469, #2478, #2479, #2505.
  - Gebaute Shader bleiben bei F10-Neustart erhalten (#2514); Mip-Grenze greift immer (#2544).
  - Bunte Bloecke am Wasserrand: larp #1418 (neu), #2410/#2404, #637.
  - Alter Stand: bin\larp.exe.vim11-1.

VI-M 11.1 (7.12. nachmittags): Leertaste in den Hinweisen als Zeichen (Linie runter, rueber,
  hoch) statt "Space" (bin\symbole\space.svg). Alter Stand: bin\larp.exe.vim11.

VI-M 11 (7.12. abends): larp-Neuestes, mehr CPU-Arbeit weg, schaerfer, Steuerung, Symbole.
  - ERSTER START: Die Shader werden am Menue neu gebaut (larp hat den Uebersetzer geaendert),
    rund 40 Minuten. Spiel offen lassen.
  - Weniger CPU pro Bild: larp #2416, #2252, #2263, #2266, #2267, #2269, #2165, #2214, #2337,
    #2338, #2402 (Sperren, Suchen und Zuweisungen pro Zeichenbefehl gespart).
  - Ton: larps neuer Hall (#1824, halb so viel Rechnen), unser Ueberspringen stiller Quellen
    bleibt.
  - Schaerfe: Texturen in voller Stufe (vorher eine Stufe groeber, das machte Nahes unscharf)
    und mehr Platz fuer Texturen (options.ini stream_budget = 3072 statt 2406).
    Wenn das Spiel sekundenlang haengt: stream_budget = default, oder F1 > texture detail.
  - Steuerung (controls.ini):
      M = Karte.
      Waffenrad (Tab halten): E = naechster Reiter oben.
      Auto kurzschliessen: Q und E zusammen halten und die Maus hoch/runter bewegen, dann
      folgen beide Sticks der Maus. Ein Stick allein: Maus-Seitentasten.
      Waffe aufheben: die Taste, die der Hinweis im Spiel jetzt als Tastenbild zeigt.
  - Tasten-Symbole: Die Hinweise im Spiel zeigen jetzt deine Tasten statt PlayStation-Knoepfe,
    die Maustasten als Bild einer Maus. Die Maus-Bilder sind SVG-Dateien in bin\symbole
    (mit jedem Vektorprogramm aenderbar). PlayStation-Symbole zurueck: bin\launch.ps1.
  - Die alte Belegung liegt als controls.ini.vim10-1 daneben, das alte Programm als
    bin\larp.exe.vim10-1 (damit wird der Shader-Vorrat aber wieder umgebaut).

VI-M 10.1 (7.12.): Steuerung wie GTA V am PC (controls.ini, kein Shader-Neubau).
  - Zu Fuss: Shift rennen, Leertaste springen/klettern/Aktion, Strg ducken, F einsteigen,
    E benutzen, R oder mittlere Maus Nahkampf (ohne Waffe auch linke Maus), Q Deckung,
    Tab Waffenrad, C nach hinten schauen, V Kamera, Feststelltaste Spezialfaehigkeit,
    Pfeil hoch Handy, Esc/P Pause.
  - Im Auto: W Gas, S Bremse/Rueckwaerts, A/D lenken, Leertaste Handbremse, E Hupe,
    H Licht, Q Radio, F aussteigen, Shift/Strg lehnen.
  - Flugzeug: W/S Schub, A/D seitlich drehen, Ziffernblock 8/5 Nase, 4/6 rollen,
    Leertaste feuern, G Fahrwerk.
  - Maus raus: Esc (Pause) gibt die Maus frei, Esc noch mal oder Klick ins Bild holt sie
    zurueck. Ausserdem: F6 schaltet die Maus um, Alt+Tab geht immer.
  - Die alte Belegung von VI-M 10 liegt als controls.ini.vim10 daneben.

VI-M 10 (7.12.): larp v1.2.3 und bessere Maus-und-Tastatur-Steuerung.
  - ERSTER START: Die Shader werden am Menue neu gebaut, rund 50 Minuten (wie bei VI-M 8).
    Spiel dabei offen lassen; Schliessen behaelt, was fertig ist.
  - Steuerung: controls.ini in diesem Ordner (seit 10.1 wie GTA V, siehe oben). Die Kamera
    im Auto bleibt kurz, wo du sie hindrehst (F8 wechselt). Aendern: F10 > Steuerung oder
    die Datei mit dem Editor. F5 = im Notfall die Belegung zu Fuss erzwingen.
  - Haengende Maustasten und ein aus dem Fenster rutschender Mauszeiger werden repariert.
  - larp v1.2.3: rund 100 Aenderungen (weniger Arbeit pro Bild, Fehlerbehebungen).
Wenn VI-M 10 Aerger macht: bin\larp.exe.vim9 ist VI-M 9 (dann wird der Shader-Vorrat aber
wieder umgebaut). VI-M 4 Stable liegt unveraendert in E:\gta6\VI-M-4-Stable.

VI-M 9 (Nachtarbeit 7.12.): weniger CPU-Last, Shader unveraendert, KEIN Neubau am Menue.
  - Der NVIDIA-Treiber uebersetzt im Spiel Shader im Hintergrund nach und frass damit
    fast 2 Kerne. Diese Threads laufen jetzt nach dem Menue nur noch auf einem Kern mit
    niedrigster Prioritaet. Im Autotest rund 5 % weniger Bildzeit, Bild gleich.
    Abschalten: in bin\launch.ps1  $env:LARP_D3D_BG = 'free'
  - Schnellerer Bau des Programms (Fat-LTO), nochmal 3 bis 5 %.
  - Ganz aus waere die Treiber-Nacharbeit mit $env:LARP_D3D12_BACKGROUND = 'off'
    (bin\launch.ps1), das geht aber nur mit Windows-Entwicklermodus.
  - Tipp: Dein RAM laeuft mit 2133 statt 2667 MT/s (XMP im BIOS aus). Einschalten
    hilft der CPU; ist eine BIOS-Einstellung, deine Entscheidung.
Wenn VI-M 9 Aerger macht: bin\larp.exe.vim8 ist VI-M 8 (gleiche Shader, kein Neubau).

VI-M 8 hatte beim ersten Start einen Shader-Neubau (erledigt).

VI-M 8 ist VI-M 7 plus larp PR #1691: Neun Rechen-Shader (Schattenmasken, Licht aus
Sonden, gebuendelte Lichter, Wasser-Kacheln) werden fuer Karten mit 32er-Wellen (deine
RTX 2080) genau uebersetzt statt in zwei Haelften. Das zielt auf die eckigen Bloecke in
Schatten und Licht, die hin und her springen.

VI-M 7 ist VI-M 6 plus larps Stand von Mitternacht und 10 weitere PRs, ohne Aenderung an
den Shadern. Wenn VI-M 8 Aerger macht: bin\larp.exe.vim6 ist VI-M 6 (dafuer wird der
Shader-Vorrat wieder umgebaut), VI-M 4 liegt in E:\gta6\VI-M-4-Stable.

Neu in VI-M 7:
  - Weniger CPU-Arbeit: Hilfs-Threads ohne Sperre pro Auftrag (#1432), Ton-Dekoder
    schneller (#1585, nur der Dekoder), #1662, #1700, #1683.
  - Zum Probieren in bin\launch.ps1: LARP_WAIT_SPIN_US (#1629).
  - #1611 (zweite Kopie der Konstanten im Kartenspeicher) ist dabei, aber abgestellt:
    LARP_SCRATCH_ON_CARD=0 in bin\launch.ps1. Zum Probieren ein # davor.

VI-M 6 ist VI-M 5 plus die Shader-Korrekturen:
  - larps eigener, geprueft zusammengestellter Shader-Stapel fuer v1.2.0 (PR #1505,
    zwoelf Korrekturen am Uebersetzer: Schatten-Kacheln, Wasser-Kacheln, Raytracing,
    ganzzahlige Texturzugriffe).
  - #432: die gekachelten Sonnen- und Haarschatten werden auf Karten mit 32er-Wellen
    (deine RTX 2080) genau uebersetzt. Das zielt auf die eckigen Schattenbloecke.
  - #1418: Die Ersatz-Shader, aus denen die bunten/lila Kanten vor Wasser kommen,
    rechnen nicht mehr mit ungueltigen Zahlen weiter (larp Issue #577).
  - larp main vom 6.12. spaet: #1576, #1587 (weniger Arbeit pro Bild), DualSense (#1525).
Wenn die eckigen Schatten bleiben, larps eigener Ausweg fuer NVIDIA, in
data\7952987A\settings.ini:  directional_screen_space_shadow_quality = 0,
rt_directional_shadows = low,  shadow_soft_shadows = low.

VI-M 5 ist VI-M 4 plus larp main vom 6.12. abends und 14 weitere PRs. An den Shadern ist
nichts geaendert, der Start bleibt kurz. Wenn VI-M 5 Aerger macht: VI-M 4 liegt
unveraendert in E:\gta6\VI-M-4-Stable (dort series-s.cmd).

Neu in VI-M 5:
  - Weniger Arbeit pro Bild: #1557, #1537, #1419, #1541.
  - Dateien: Das Spiel liest jetzt ueber den Windows-Dateicache (#998). Abstellen:
    LARP_FILES_BUFFERED=0 in bin\launch.ps1.
  - Bild: 3D-Texturen werden ueber ihre Kopie gelesen (#997). Alter Weg:
    LARP_CAST_VOLUMES=1.
  - Speicher: #1534, #1513. Klein: #1552, #1538, #1522, #1493, #1234.

Bekannt (auch bei larp selbst, Issue #577):
  - Bunte Kloetzchen an Kanten vor Wasser, nachts. Probieren: F1-Menue, "Volumetric
    full resolution" auf on. Kostet Grafikkarte, nicht Prozessor.
  - Knistern im Ton, wenn der Prozessor voll ist. Probieren: in bin\launch.ps1 die
    Zeile  $env:LARP_DSP_REVERB = '0'  einschalten (Hall aus, aendert den Klang).

Aus VI-M 4:

VI-M 4 behebt die schwarzen und fehlenden Flaechen von VI-M 3 und 3.1 (Boeden, Waende,
Figuren, Wasser) und ist wieder schneller. Neun der Aenderungen aus VI-M 3, die das
Zuordnen von Texturen zu Flaechen umgebaut hatten, sind wieder draussen. Welche der neun
der Fehler war, ist nicht einzeln bestimmt.

Der Start ist kurz (rund anderthalb Minuten): An den Shadern ist nichts geaendert, der
Vorrat von VI-M 3.1 gilt weiter.

Neu in VI-M 4 (bleibt):
  - Intel-Umbau (PR #1386, #1439): Das Spiel benutzt Befehle, die nur der Prozessor der
    Konsole kennt. Auf deinem i5 wurden sie bisher bei jedem Aufruf einzeln abgefangen
    und nachgebildet. Jetzt werden sie beim Laden einmal in normalen Code umgeschrieben.
  - Unterbau: larp main vom 6.12. (rund 20 Aenderungen nach v1.1.12).
  - Weniger Arbeit pro Bild: #1447, #1459, #1437, #1485, #1444, #1477.
  - Kartenspeicher: Windows verdraengt die Bildpuffer zuletzt (#1450), dazu #1486,
    #1403, #1434, #1436.
  - Fehlerbehebungen: #1421 (nichts wird mehr freigegeben, waehrend die Karte es noch
    braucht), #959, #1416, #1440, #1354.
  - Keine eigenen Budgets mehr: Es gilt die Automatik wie in VI-M 2 (2406 MB auf deiner
    Karte). Die Budgets waren nicht der Grund fuer das kaputte Bild, aber sie halfen
    auch nicht. Die alten Dateien liegen in data\7952987A\ neben menu_style.ini.
    Die Karte hat noch Platz: wer mehr Texturen will, traegt in options.ini
    stream_budget = 3000 ein (nicht getestet).

Aus VI-M 3 geblieben: Unterbau larp v1.1.12 (Schatten-Korrektur fuer NVIDIA), Ton-Threads
in der Klasse "Pro Audio" (#654), unbenutzte Texturstufen frueher zurueck (#1256),
Bildfehler-Korrekturen (#1249, #349, #1090, #637, #392), kleinere PRs fuer weniger Arbeit
pro Bild (u. a. #1161).

Empfohlen: NVIDIA Systemsteuerung > 3D-Einstellungen > Shader-Cache-Groesse = Unbegrenzt.

Aus VI-M 2 geblieben: Ein Objekt, dessen Shader noch gebaut wird, wird fuer diese
Zeit weggelassen, statt dass das ganze Bild steht (in deinem Lauf mit VI-M 2: 270-mal,
meist 17 ms lang, 4-mal laenger als eine halbe Sekunde). libopus-Ton, Lade-Threads
eine Stufe unter dem Spiel.
Aus VI-M 1 geblieben: schwarzes Menue auf F1, PS4-Symbole, Pipelines aus frueheren
Laeufen werden im Menue geladen, Texturen eine Stufe niedriger auf Karten bis 8 GB,
"hitch:"-Zeile im Log zu jedem langen Bild.

Bewegungsunschaerfe und Zwischenbilder sind aus (deine Einstellung bleibt so).
Zwischenbilder (Frame Generation): bei 15-16 Bildern Grundtempo zieht jede Technik
Schlieren, das liegt am Verfahren. Aus lassen, bis das Grundtempo ueber 30 liegt.

Wenn etwas schlechter ist als vorher: bin\launch.ps1 oeffnen. Oben steht zu jeder
Neuerung der Schalter, der sie abstellt.

Der larp-Ordner (larp-v1.1.8-windows-nvidia-FULL) bleibt unveraendert und laeuft weiter.
Spielstand und Einstellungen in data\ wurden nicht angefasst (ausser den Budgets, siehe oben).
