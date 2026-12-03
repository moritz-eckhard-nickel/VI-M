#!/bin/bash
# laeufer.sh (lokal, Tag 2026-12-02): arbeitet die Datei warteschlange.txt ab, eine Zeile = ein Open-World-Lauf.
#   D|<Argumente fuer moritz-openworld.ps1>   Lauf mit der Diag-Exe (E:/gta6/gta6/diag/victory.exe)
#   R|<Argumente>                             Lauf mit der Exe im Spielordner (E:/gta6/gta6/victory.exe)
#   X:<Pfad zur Exe>|<Argumente>              Lauf mit einer anderen Exe (der Prozess muss victory heissen)
#   ENDE                                      der Laeufer hoert auf
# Leere Schlange: er wartet. Vor jedem Lauf wartet er, bis kein victory.exe mehr laeuft (nie zwei Spiele zugleich).
# Ich haenge Zeilen an (echo ... >> warteschlange.txt) oder ordne um, waehrend er laeuft.
Q=/e/gta6/moritz-local/r16/warteschlange.txt
cd /e/gta6/gta6
[ -n "$1" ] && until grep -q "KETTE FERTIG" "$1" 2>/dev/null; do sleep 20; done
echo "LAEUFER START $(date '+%H:%M:%S')"
while true; do
  line=$(head -n 1 "$Q" 2>/dev/null | tr -d '\r')
  if [ -z "$line" ]; then sleep 20; continue; fi
  sed -i '1d' "$Q"
  [ "$line" = "ENDE" ] && break
  exe="${line%%|*}"; args="${line#*|}"
  case "$exe" in
    D) exe='E:/gta6/gta6/diag/victory.exe' ;;
    R) exe='E:/gta6/gta6/victory.exe' ;;
    X:*) exe="${exe#X:}" ;;
  esac
  while tasklist //FI "IMAGENAME eq victory.exe" 2>/dev/null | grep -qi victory.exe; do sleep 10; done
  sleep 15
  export MORITZ_VICTORY="$exe"
  echo "--- $(date '+%H:%M:%S') $exe | $args"
  powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $args" 2>&1 | grep -E "WERTE|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" | cut -c1-400
done
echo "LAEUFER ENDE $(date '+%H:%M:%S')"
