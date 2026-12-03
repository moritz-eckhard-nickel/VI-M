#!/bin/bash
# R22-A/B-Kette: Basis (mit Vorlauf), dann je ein Schalter, 3 Laeufe.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 "$@" 2>&1 | grep -E "OW |WEG|Fertig|Fehler|throw" ; }
ow -Warm -Runs 3 -Tag 'r22'
ow -Runs 3 -Tag 'r22' -Set 'VICTORY_FLUSH_FAST_NOOP=1'
ow -Runs 3 -Tag 'r22' -Set 'VICTORY_THIN_THREADS=4'
ow -Runs 3 -Tag 'r22' -Set 'VICTORY_CARD_AWAKE=1'
echo KETTE FERTIG
