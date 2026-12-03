#!/bin/bash
# Tag 2026-12-02, G1: die KARTEN-Seite. Frage: haengt die Kartenzeit pro Bild (~72 ms, Kartenmesser der Diag-Exe)
# am Bus? Gemessen wird NICHT die Bildzeit (die deckelt gerade die CPU), sondern Kartenzeit pro Bild (Logzeile
# "the card's time per frame by kind of list") und Bus-Durchsatz (dmon rxpci). Wartet auf das Ende von P5.
#  a) Kontrolle  b) alle Fenster im PC-RAM  c) heisse Fenster spaet auf die Karte + 1024 MB Reserve
#  d) Diagnose: MIP_SKIP=2 und 3000 MB fuer Fenster (Platz schaffen, nur zum Messen, kein Profil fuer Moritz)
cd /e/gta6/gta6
until grep -q "KETTE FERTIG" /e/gta6/moritz-local/r16/kette-r27-p5.log 2>/dev/null; do sleep 20; done
sleep 20
export MORITZ_VICTORY='E:/gta6/gta6/diag/victory.exe'
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S') mit $MORITZ_VICTORY"
echo "--- $(date '+%H:%M:%S') a"; owc "-Runs 1 -Tag 'g1 a kontrolle diag'"
echo "--- $(date '+%H:%M:%S') b"; owc "-Runs 1 -Tag 'g1 b fenster 0 diag' -Set 'VICTORY_CARD_WINDOWS_MB=0'"
echo "--- $(date '+%H:%M:%S') c"; owc "-Runs 1 -Tag 'g1 c heisse fenster diag' -Set 'VICTORY_WINDOW_GROW=0','VICTORY_CARD_WINDOWS_LATE=1','VICTORY_CARD_WINDOWS_RESERVE_MB=1024'"
echo "--- $(date '+%H:%M:%S') d"; owc "-Runs 1 -Tag 'g1 d skip2 fenster 3000 diag' -Set 'VICTORY_MIP_SKIP=2','VICTORY_CARD_WINDOWS_MB=3000'"
echo "KETTE FERTIG $(date '+%H:%M:%S')"
