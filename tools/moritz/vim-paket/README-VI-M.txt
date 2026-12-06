VI-M - lokaler Fork (larp + VIctory-NVIDIA-M). Nur lokal, nirgends hochladen.

Starten:   series-s.cmd  (wie bisher bei larp, Series-S-Modus)   oder   series-x.cmd
           Der erste Start fragt in einem Fenster, wo das Spiel liegt (der Ordner mit
           game_scarlett_master.exe). Spaeter aendern: spielordner.cmd.
Menue:     F1 (F10 geht auch). Controller: View+Menu, beim DualShock Share+Options.
Werte:     F9 zeigt Bildzeit und VRAM.
Log:       logs\play-DATUM_UHRZEIT-series-s.log, fuer jeden Lauf eine eigene Datei.
           Es wird keine geloescht.

Erster Start dauert lange (einmalig):
  - alle Shader werden neu uebersetzt (wegen der Schatten-Korrektur),
  - danach fuellt das Menue-Warten einmal den Shader-Cache des NVIDIA-Treibers.
  Einfach im Menue stehen lassen, bis es weitergeht. Ab dem zweiten Start ist es kurz.
  Nach einem Treiber-Update passiert der zweite Teil noch einmal.

Empfohlen: NVIDIA Systemsteuerung > 3D-Einstellungen > Shader-Cache-Groesse = Unbegrenzt.

Was anders ist als in larp v1.1.8:
  - Schatten/Sonnenlicht: die blockigen Kacheln sind korrigiert (Schatten-Shader fuer NVIDIA).
  - Ruckler: Pipelines aus frueheren Laeufen werden im Menue geladen und behalten,
    ebenso die beim Laden der Welt. Ruckelt es trotzdem, steht in logs\play.log
    zu jedem langen Bild eine Zeile "hitch: ..." mit dem Grund.
  - Texturen: auf Karten bis 8 GB eine Stufe niedriger (Menue F1 > Texturdetail aendert das).
  - Menue ist schwarz, F1 oeffnet es.
  - PS4-Symbole auch dann, wenn der Controller erst nach dem Start angeht.

Wenn es noch ruckelt: bin\launch.ps1 oeffnen, dort stehen vier Schalter zum Ausprobieren
(jeweils das # am Zeilenanfang entfernen), immer nur einen auf einmal.

Der larp-Ordner (larp-v1.1.8-windows-nvidia-FULL) bleibt unveraendert und laeuft weiter.
