#!/bin/bash
# Nacht 2026-12-02, N4/N5: Bilder der R27-Basis (ein Lauf), dann Profil r27f (die zwei TemporalResolve-Programme
# gefaltet statt ungefaltet; KEYED, der Vorlauf uebersetzt alle Shader neu, ~55 min) mit Bildern und 2 Laeufen.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
shots() { powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:/gta6/moritz-local/r16/shots-lauf.ps1','-Out','E:/gta6/moritz-local/shots/$1','-Count','$2','-Every','8','-WaitMin','$3'"; }
echo "KETTE START $(date '+%H:%M:%S')"
shots r27-basis 34 20; ow -Profile r27 -Runs 1 -Tag 'r27 basis bilder'
echo "--- $(date '+%H:%M:%S') r27f (Vorlauf mit Shader-Neubau)"
shots r27f-vorlauf 34 120; ow -Profile r27f -Warm -Runs 2 -Tag 'r27f temporal gefaltet'
echo "--- $(date '+%H:%M:%S') r27f bilder"
shots r27f-lauf 34 20; ow -Profile r27f -Runs 1 -Tag 'r27f bilder'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
