#!/bin/bash
# Nacht 2026-12-02, N7: Kontrolle R27b (Profil r27, 1 Vorlauf + 2 Laeufe), dann zwei Einzel-Schalter, je 2 Laeufe:
# VICTORY_TEXSPK_PASS_MS=16 (mehr Zeit pro Bild fuer Textur-Uploads: Nachladen beim Fahren, K-Mass) und
# VICTORY_MAX_ANISO=4 (anisotrope Filterung begrenzen: GPU-Zeit).
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Warm -Runs 2 -Tag 'r27b kontrolle'
echo "--- $(date '+%H:%M:%S') texspk16"
ow -Runs 2 -Tag 'r27b texspk 16' -Set 'VICTORY_TEXSPK_PASS_MS=16'
echo "--- $(date '+%H:%M:%S') aniso4"
ow -Runs 2 -Tag 'r27b aniso 4' -Set 'VICTORY_MAX_ANISO=4'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
