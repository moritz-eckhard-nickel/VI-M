#!/bin/bash
# Nacht 2026-12-02, N9: Frame Generation 2x als Weg zu 20+ angezeigten fps (Moritz' Ziel), Profil r27 (Exe R27b).
# Die RTX 2080 SUPER hat keine DLSS-FG; es laeuft ueber den MFG Unlocker (in victory-settings.txt an, FG-Typ dlss).
# FG braucht 1,5-2 GB VRAM: einmal mit den Profil-Texturen (MIP_SKIP=1), einmal mit MIP_SKIP=2 fuer den Platz.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Runs 2 -Tag 'r27b fg2' -Set 'VICTORY_MENU_FRAMEGEN=2'
echo "--- $(date '+%H:%M:%S') fg2+skip2"
ow -Runs 2 -Tag 'r27b fg2 skip2' -Set 'VICTORY_MENU_FRAMEGEN=2','VICTORY_MIP_SKIP=2'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
