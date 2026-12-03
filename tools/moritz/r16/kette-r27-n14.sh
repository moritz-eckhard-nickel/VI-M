#!/bin/bash
# Nacht 2026-12-02, N14: zwei Schalter, die die Zahl kleiner Auftraege an die Karte senken sollen. Je 2 Laeufe.
#  a) VICTORY_JOIN_PARTS=8 (F1: JOIN PARTS; Submissions zusammen vorbereiten; in Moritz' Datei leer = aus)
#  b) VICTORY_NARROW_BARRIERS=1 (F1: NARROW GPU BARRIERS; in Moritz' Datei leer = aus)
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Runs 2 -Tag 'r27b join parts 8' -Set 'VICTORY_JOIN_PARTS=8'
echo "--- $(date '+%H:%M:%S') narrow"
ow -Runs 2 -Tag 'r27b narrow barriers' -Set 'VICTORY_NARROW_BARRIERS=1'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
