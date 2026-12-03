#!/bin/bash
# R23: welcher Schalter macht die Grafikfehler? Je 1 Lauf mit Screenshots.
cd /e/gta6/gta6
run() { # $1 = Ordnername, $2 = Set (leer = Basis)
  powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:\gta6\moritz-local\r16\shots-during.ps1','-Out','E:\gta6\moritz-local\shots\r23-$1','-Count','10','-Every','12'"
  sleep 2
  if [ -n "$2" ]; then powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Runs 1 -Tag "r23 bild $1" -Set "$2" 2>&1 | grep -E "OW |Fertig"
  else powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Runs 1 -Tag "r23 bild $1" 2>&1 | grep -E "OW |Fertig"; fi
  sleep 5
}
run basis ""
run sendfree "VICTORY_SEND_FREE_FIRST=1"
run cardlearn "VICTORY_CARD_STEPS_LEARN=1"
run latefills "VICTORY_LATE_FILLS=1"
echo BILDER FERTIG
