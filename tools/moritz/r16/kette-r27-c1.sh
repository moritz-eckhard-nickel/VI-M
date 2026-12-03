#!/bin/bash
# Tag 2026-12-02, C1: Thread-Aufteilung fuer 6 Kerne / 12 Threads (i5-10400F). Wartet, bis die Profil-Kette P2
# fertig ist. Exe R27b (victory.exe), Profil r27, im Wechsel mit der Kontrolle, je 3 Laeufe.
#  a) VICTORY_THREADS_BY_CORES=1: Pools nach physischen Kernen, ein Kern fuer den Submit-Thread, Submit "highest",
#     Uebersetzer hoechstens normal (cores.rs; fuer genau diese CPU-Klasse gebaut, Standard aus).
#  b) dazu VICTORY_THIN_THREADS=auto (statt der 8 aus dem Profil).
cd /e/gta6/gta6
until grep -q "KETTE FERTIG" /e/gta6/moritz-local/r16/kette-r27-p2.log 2>/dev/null; do sleep 20; done
sleep 15
unset MORITZ_VICTORY
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
for i in 1 2 3; do
  echo "--- $(date '+%H:%M:%S') runde $i"
  ow -Runs 1 -Tag "c1 kontrolle $i"
  ow -Runs 1 -Tag "c1 by-cores $i" -Set 'VICTORY_THREADS_BY_CORES=1'
  owc "-Runs 1 -Tag 'c1 by-cores thin-auto $i' -Set 'VICTORY_THREADS_BY_CORES=1','VICTORY_THIN_THREADS=auto'"
done
echo "KETTE FERTIG $(date '+%H:%M:%S')"
