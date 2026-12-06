VI-M-Exp 1.1 - VERSUCHS-Fassung von VI-M 3.1. Nur lokal, nirgends hochladen.

Das hier ist VI-M 3.1 plus die Stuecke, die mehr Risiko tragen. Eigener Ordner, eigener
Cache, eigene Kopie von Spielstand und Einstellungen (Stand: als der Ordner angelegt
wurde). Was du hier spielst, steht NICHT im Spielstand von VI-M-spiel und umgekehrt.

Zusaetzlich zu VI-M 3:
  - Shader-Uebersetzer: larp-PRs #758, #759, #780, #781, #782, #1092, #1140 (zur Haelfte),
    dazu als Schalter #484 und #1221. Alle Shader werden anders erzeugt: der erste Start
    baut alles neu, und neue Bildfehler sind moeglich.
  - Aus zentros/larp-performance: Textur-Uebergaenge eines Aufrufs als eine Gruppe
    (weniger Leerlauf der Karte pro Bild), Kartenspeicher der Schicht begrenzt
    (LARP_SMALL_CARD=1), schon gespeicherte Pipelines werden im Menue uebersprungen,
    schnellere Adress-Suche.
  - Pipelines: larp-PRs #1109, #1219 (#1240 und #1265 sind seit v1.1.12 in larp selbst).

Nicht drin (noch): der grosse Umbau #424 / #1173 (89 Konfliktstellen), #1110, #772.

Bitte beim Testen auf Bildfehler achten und sagen, wo. Wenn etwas kaputt ist: VI-M-spiel
laeuft unveraendert weiter.

Exp 1.1 behebt das schwarze Fenster von Exp 1 (derselbe Fehler wie in VI-M 3, siehe unten).
Der erste Start baut hier ALLES neu (eigener Cache, anderer Uebersetzer): rechne mit
anderthalb bis zwei Stunden. Der Balken oben zeigt den Stand, schliessen ist erlaubt.

----- ab hier der Text von VI-M 3.1 -----

VI-M 3.1 - lokaler Fork (larp v1.1.12 + VIctory-NVIDIA-M). Nur lokal, nirgends hochladen.

Starten:   series-s.cmd  (wie bisher bei larp, Series-S-Modus)   oder   series-x.cmd
           Der erste Start fragt in einem Fenster, wo das Spiel liegt (der Ordner mit
           game_scarlett_master.exe). Spaeter aendern: spielordner.cmd.
Menue:     F1 (F10 geht auch). Controller: View+Menu, beim DualShock Share+Options.
Werte:     F9 zeigt Bildzeit und VRAM.
Log:       logs\play-DATUM_UHRZEIT-series-s.log, fuer jeden Lauf eine eigene Datei.
           Es wird keine geloescht.

VI-M 3.1 behebt das schwarze Fenster von VI-M 3: Eine der neuen Aenderungen (PR #1230)
hat auch die Liste uebersprungen, die das fertige Bild ins Fenster kopiert. Das Spiel lief,
aber Bild, Menue (F1), Werte (F9) und der Fortschrittsbalken blieben schwarz. #1230 ist
wieder draussen.

Der erste Start dauert lange (einmalig, zusammen rund eine bis anderthalb Stunden): der
Unterbau ist jetzt larp v1.1.12, dafuer werden alle Shader und Pipelines neu gebaut. Oben
in der Mitte steht dabei ein Balken mit dem Stand (gebaut / von). Er laeuft ungleichmaessig:
erst rund 20 Minuten sehr langsam (die schwersten Shader), dann geht ein grosser Teil in
einer Minute durch, dann wieder langsamer. Man kann zwischendurch schliessen, das Gebaute
bleibt gespeichert und der naechste Start macht dort weiter. Ab dann ist der Start kurz.

Empfohlen: NVIDIA Systemsteuerung > 3D-Einstellungen > Shader-Cache-Groesse = Unbegrenzt.

Neu in VI-M 3:
  - Unterbau larp v1.1.12 (Schatten-Korrektur fuer NVIDIA, VRAM/RAM-Stabilitaet,
    Steuerungs-Profile).
  - Texturbudget wieder 2000 MB und Kartenbudget 6144 MB wie in VI-M 1. Das sind
    deine eigenen Werte aus dem Startmenue; VI-M 2 hatte sie herausgenommen.
    Grund: Dein Lauf mit VI-M 2 hatte die Karte fast voll (6,4 bis 6,7 von 6,9 GB,
    bei VI-M 1 waren es 4,8 bis 5,5 GB). Die langen Bilder, die es noch gab, fielen
    in diese Zeit, und das Tempo war etwas niedriger. Zurueck auf die Automatik:
    in data\7952987A\menu_style.ini die Zeilen stream_budget und card_budget
    loeschen (der Stand von VI-M 2 liegt daneben als menu_style.ini.vim2).
  - Kartenspeicher: unbenutzte Texturstufen werden frueher zurueckgegeben (PR #1256),
    das Log nennt abgelehnte Textur-Anforderungen (PR #631).
  - Ton: Die Ton-Threads laufen in der Windows-Klasse "Pro Audio" und kommen so auch
    bei voller CPU dran (PR #654). Dazu PR #722.
  - Bildfehler: Treppen-Schatten bei Lampen auf NVIDIA (#1249), weisse Blitze unter
    Wasser (#349), dunkle Kacheln auf dem Wasser (#1090, #637), Fehler im
    Speicherabgleich (#392).
  - Weniger Arbeit pro Bild in der Schicht: 19 kleine PRs (u. a. #1169, #1161).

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
Spielstand und Einstellungen in data\ wurden nicht angefasst (ausser den zwei Budgets oben).
