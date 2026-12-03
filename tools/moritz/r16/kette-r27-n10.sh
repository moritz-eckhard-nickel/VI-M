#!/bin/bash
# Nacht 2026-12-02, N10: Wiederholung der zwei Kombi-Laeufe, die in N8/N9 UNGUELTIG waren: mit "powershell -File"
# kam -Set 'A=1','B=2' als EIN Text an, keiner der beiden Schalter galt. Hier mit -Command, dann ist es ein Array.
cd /e/gta6/gta6
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
owc "-Runs 2 -Tag 'r27b fg2 skip2 neu' -Set 'VICTORY_MENU_FRAMEGEN=2','VICTORY_MIP_SKIP=2'"
echo "--- $(date '+%H:%M:%S') soft2200+fenster1280 neu"
owc "-Runs 2 -Tag 'r27b soft 2200 fenster 1280 neu' -Set 'VICTORY_TEXTURE_SOFT_MB=2200','VICTORY_CARD_WINDOWS_MB=1280'"
echo "KETTE FERTIG $(date '+%H:%M:%S')"
