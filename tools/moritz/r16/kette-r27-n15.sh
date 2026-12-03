#!/bin/bash
# Morgen 2026-12-02, N15: (1) das neue Profil r27fg einmal durch den Autobench (laeuft das Skript, greift FG?),
# (2) VICTORY_NARROW_BARRIERS=1 gegen Kontrolle, abwechselnd je 4 Laeufe, um ~2 ms zu belegen oder zu verwerfen.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Profile r27fg -Runs 1 -Tag 'r27fg profil'
for i in 1 2 3 4; do
  echo "--- $(date '+%H:%M:%S') paar $i"
  ow -Profile r27 -Runs 1 -Tag "r27b serie kontrolle $i"
  ow -Profile r27 -Runs 1 -Tag "r27b serie narrow $i" -Set 'VICTORY_NARROW_BARRIERS=1'
done
echo "KETTE FERTIG $(date '+%H:%M:%S')"
