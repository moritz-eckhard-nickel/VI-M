#!/bin/bash
# Nacht 2026-12-02, N12: Kommen mit Reserve + spaeter Platzierung die meistgelesenen Fenster in den VRAM, und
# sinkt dann die Bildzeit? (In Moritz' R26-Sitzung: 80 s Spiel, 0 Fenster auf der Karte.) 2 Laeufe, Profil r27.
cd /e/gta6/gta6
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
owc "-Runs 2 -Tag 'r27b reserve 1024 late' -Set 'VICTORY_CARD_WINDOWS_LATE=1','VICTORY_CARD_WINDOWS_RESERVE_MB=1024','VICTORY_CARD_WINDOWS_MB=1024','VICTORY_CARD_WINDOWS_PERCENT=90'"
echo "KETTE FERTIG $(date '+%H:%M:%S')"
