#!/bin/bash
# laeufer2.sh (lokal, Tag 2026-12-02): wie laeufer.sh, dazu von JEDEM Lauf alle 10 s ein Bild des Spielfensters
# (Moritz: "alle like 10 sekunden ingame jeden testrun n screenshot") nach shots-laeufe/<Zeit>-<Tag>/NN.png und am
# Ende eine Uebersicht kontakt.jpg mit Helligkeitswerten (kontakt.py). Zeilenformat der Schlange wie in laeufer.sh:
#   D|<Argumente>   Diag-Exe      R|<Argumente>   Exe im Spielordner      X:<Pfad>|<Argumente>   andere Exe      ENDE
Q=/e/gta6/moritz-local/r16/warteschlange.txt
B=/e/gta6/moritz-local/r16
cd /e/gta6/gta6
echo "LAEUFER2 START $(date '+%H:%M:%S')"
while true; do
  line=$(head -n 1 "$Q" 2>/dev/null | tr -d '\r')
  if [ -z "$line" ]; then sleep 20; continue; fi
  while tasklist //FI "IMAGENAME eq victory.exe" 2>/dev/null | grep -qi victory.exe; do sleep 10; done
  line=$(head -n 1 "$Q" 2>/dev/null | tr -d '\r')
  [ -z "$line" ] && continue
  sed -i '1d' "$Q"
  [ "$line" = "ENDE" ] && break
  exe="${line%%|*}"; args="${line#*|}"
  case "$exe" in
    D) exe='E:/gta6/gta6/diag/victory.exe' ;;
    R) exe='E:/gta6/gta6/victory.exe' ;;
    X:*) exe="${exe#X:}" ;;
  esac
  # Eigener Cache-Ordner je Uebersetzer-Version (cache-zuordnung.txt: "<Exe-Ordnername> <Cache-Ordner>"): sonst
  # loescht jeder Wechsel zwischen alter und neuer Uebersetzer-Version den ganzen Shader-Cache (~1 h Neubau).
  unset VICTORY_CACHE_DIR
  ordner=$(basename "$(dirname "$exe")")
  cdir=$(awk -v o="$ordner" '$1 == o { print $2 }' "$B/cache-zuordnung.txt" 2>/dev/null | head -n 1)
  if [ -n "$cdir" ]; then
    export VICTORY_CACHE_DIR="$cdir"
    case "$args" in
      *"-Set "*) args="$args,'VICTORY_CACHE_DIR=$cdir'" ;;
      *) args="$args -Set 'VICTORY_CACHE_DIR=$cdir'" ;;
    esac
  fi
  sleep 15
  tag=$(echo "$args" | sed -n "s/.*-Tag '\([^']*\)'.*/\1/p" | tr ' ' '-' | tr -cd 'A-Za-z0-9_.-')
  dir="$B/shots-laeufe/$(date '+%H%M%S')-${tag:-lauf}"
  powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:/gta6/moritz-local/r16/shots-lauf.ps1','-Out','$(cygpath -m "$dir")','-Every','10','-Count','48','-WaitMin','4'"
  export MORITZ_VICTORY="$exe"
  echo "--- $(date '+%H:%M:%S') $exe | $args | Bilder: $dir"
  powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $args" 2>&1 | grep -E "WERTE|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" | cut -c1-400
  sleep 3
  python "$B/kontakt.py" "$dir" 2>&1 | tail -n 3
done
echo "LAEUFER2 ENDE $(date '+%H:%M:%S')"
