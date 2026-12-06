VI-M 4 - lokaler Fork (larp + VIctory-NVIDIA-M). Nur lokal, nirgends hochladen.

Starten:   series-s.cmd  (wie bisher bei larp, Series-S-Modus)   oder   series-x.cmd
           Der erste Start fragt in einem Fenster, wo das Spiel liegt (der Ordner mit
           game_scarlett_master.exe). Spaeter aendern: spielordner.cmd.
Menue:     F1 (F10 geht auch). Controller: View+Menu, beim DualShock Share+Options.
Werte:     F9 zeigt Bildzeit und VRAM.
Log:       logs\play-DATUM_UHRZEIT-series-s.log, fuer jeden Lauf eine eigene Datei.

VI-M 4 behebt die schwarzen und fehlenden Flaechen von VI-M 3 und 3.1 (Boeden, Waende,
Figuren, Wasser) und ist wieder schneller. Neun der Aenderungen aus VI-M 3, die das
Zuordnen von Texturen zu Flaechen umgebaut hatten, sind wieder draussen. Welche der neun
der Fehler war, ist nicht einzeln bestimmt.

Der Start ist kurz (rund anderthalb Minuten): An den Shadern ist nichts geaendert, der
Vorrat von VI-M 3.1 gilt weiter.

Neu in VI-M 4:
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
