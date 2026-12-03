#!/bin/bash
# Nacht 2026-12-02, N8: Wie viel bringen Geometrie-Fenster im VRAM wirklich? Je 2 Laeufe, Profil r27 (Exe R27b).
#  a) VICTORY_CARD_WINDOWS_MB=0: gar keine Fenster auf der Karte (Standard hier: 649 MB). Nur dieser eine Hebel.
#  b) VICTORY_TEXTURE_SOFT_MB=2200 (Standard 3000): unbenutzte Texturen frueher loslassen, schafft Platz.
#  c) b + VICTORY_CARD_WINDOWS_MB=1280: den Platz den Fenstern geben (sanfter als die Reserve aus R26).
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Runs 2 -Tag 'r27b fenster 0' -Set 'VICTORY_CARD_WINDOWS_MB=0'
echo "--- $(date '+%H:%M:%S') soft2200"
ow -Runs 2 -Tag 'r27b soft 2200' -Set 'VICTORY_TEXTURE_SOFT_MB=2200'
echo "--- $(date '+%H:%M:%S') soft2200+fenster1280"
ow -Runs 2 -Tag 'r27b soft 2200 fenster 1280' -Set 'VICTORY_TEXTURE_SOFT_MB=2200','VICTORY_CARD_WINDOWS_MB=1280'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
