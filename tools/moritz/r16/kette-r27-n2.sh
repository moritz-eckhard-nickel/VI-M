#!/bin/bash
# Nacht 2026-12-02, N2 + N3: R27-Basis (1 Vorlauf + 2 Laeufe), dann A/B auf derselben Exe, je 2 Laeufe.
# Ausgabe: /e/gta6/moritz-local/r16/kette-r27-n2.log ; Ergebnisse zusaetzlich in gta6/inputs/results.txt.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r27 "$@" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S')"
ow -Warm -Runs 2 -Tag 'r27 basis'
echo "--- $(date '+%H:%M:%S') rt0"
ow -Runs 2 -Tag 'r27 rt-skip aus' -Set 'VICTORY_RT_SKIP_DEAD=0'
echo "--- $(date '+%H:%M:%S') rtsafe"
ow -Runs 2 -Tag 'r27 rt-skip safe' -Set 'VICTORY_RT_SKIP_DEAD=safe'
echo "--- $(date '+%H:%M:%S') advisor0"
ow -Runs 2 -Tag 'r27 advisor aus' -Set 'VICTORY_ADVISOR=0'
echo "KETTE FERTIG $(date '+%H:%M:%S')"
