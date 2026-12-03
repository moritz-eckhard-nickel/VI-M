#!/bin/bash
# Nacht 2026-12-02, N13: VICTORY_CARD_WINDOWS_LATE tut nur etwas, wenn VICTORY_WINDOW_GROW=0 ist
# (shadow.rs card_late_windows: "late == 0 || !cards() || grow()" -> return; grow() ist ohne Schalter AN).
# a) VICTORY_WINDOW_GROW=0 allein (was kostet/bringt das?), b) dazu LATE + Reserve 1024 MB + Linie 90 %.
cd /e/gta6/gta6
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
owc "-Runs 2 -Tag 'r27b grow 0' -Set 'VICTORY_WINDOW_GROW=0'"
echo "--- $(date '+%H:%M:%S') grow0+late+reserve"
owc "-Runs 2 -Tag 'r27b grow 0 late reserve 1024' -Set 'VICTORY_WINDOW_GROW=0','VICTORY_CARD_WINDOWS_LATE=1','VICTORY_CARD_WINDOWS_RESERVE_MB=1024','VICTORY_CARD_WINDOWS_MB=1024','VICTORY_CARD_WINDOWS_PERCENT=90'"
echo "KETTE FERTIG $(date '+%H:%M:%S')"
