#!/bin/bash
# Nacht 2026-12-02, N11: Frame Generation 2x, 4 weitere Laeufe (Profil r27, Exe R27b): Absturzrate und Streuung.
# In N10 stuerzte 1 von 2 Laeufen mit FG 2x + MIP_SKIP=2 ab (das Spiel selbst, Ursache unbekannt).
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Runs 4 -Tag 'r27b fg2 serie' -Set 'VICTORY_MENU_FRAMEGEN=2'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
