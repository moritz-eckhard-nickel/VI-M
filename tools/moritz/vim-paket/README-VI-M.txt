VI-M 2 - lokaler Fork (larp v1.1.11 + VIctory-NVIDIA-M). Nur lokal, nirgends hochladen.

Starten:   series-s.cmd  (wie bisher bei larp, Series-S-Modus)   oder   series-x.cmd
           Der erste Start fragt in einem Fenster, wo das Spiel liegt (der Ordner mit
           game_scarlett_master.exe). Spaeter aendern: spielordner.cmd.
Menue:     F1 (F10 geht auch). Controller: View+Menu, beim DualShock Share+Options.
Werte:     F9 zeigt Bildzeit und VRAM.
Log:       logs\play-DATUM_UHRZEIT-series-s.log, fuer jeden Lauf eine eigene Datei.
           Es wird keine geloescht.

Der erste Start von VI-M 2 dauert wieder laenger (einmalig): der Unterbau ist jetzt
larp v1.1.11, dafuer werden Shader und Pipelines neu gebaut. Im Menue stehen lassen,
bis es weitergeht. Ab dem zweiten Start ist es kurz.

Empfohlen: NVIDIA Systemsteuerung > 3D-Einstellungen > Shader-Cache-Groesse = Unbegrenzt.

Neu in VI-M 2:
  - Haenger (die Sekunden-Standbilder, z. B. im Feuergefecht): Ein Objekt, dessen Shader
    noch gebaut wird, wird fuer diese Zeit weggelassen, statt dass das ganze Bild steht.
    Es kann also etwas kurz spaeter auftauchen. Gilt ab 90 s nach dem Laden.
    Der Shader-Bau fuer so ein Objekt hat ausserdem Vorrang vor allem anderen.
  - Ton: Knistern-Korrektur von larp (PR #1143), die schnellere Ton-Engine aus dem
    Victory-Fork (libopus) und Lade-Threads eine Stufe unter dem Spiel.
  - Texturen: Budget passt sich an die 8-GB-Karte an (ein Drittel des Kartenspeichers).
    Die alten Werte 2000/6144 aus dem Startmenue sind entfernt (Sicherung liegt daneben:
    data\7952987A\menu_style.ini.vim1). Bitte dort nichts mehr einstellen.
  - Schatten: weitere Korrektur am Schatten-Shader (PR #1198).
  - Bewegungsunschaerfe und Zwischenbilder sind aus (deine Einstellung bleibt so).
  - Alles aus larp v1.1.9 bis v1.1.11.

Aus VI-M 1 geblieben: schwarzes Menue auf F1, PS4-Symbole, Pipelines aus frueheren
Laeufen werden im Menue geladen, Texturen eine Stufe niedriger auf Karten bis 8 GB,
"hitch:"-Zeile im Log zu jedem langen Bild.

Zwischenbilder (Frame Generation): bei 15-16 Bildern Grundtempo zieht jede Technik
Schlieren, das liegt am Verfahren. Aus lassen, bis das Grundtempo ueber 30 liegt.

Wenn etwas schlechter ist als vorher: bin\launch.ps1 oeffnen. Oben steht zu jeder
Neuerung der Schalter, der sie abstellt.

Der larp-Ordner (larp-v1.1.8-windows-nvidia-FULL) bleibt unveraendert und laeuft weiter.
Spielstand und Einstellungen in data\ wurden nicht angefasst (ausser den zwei Budgets oben).
