#!/bin/bash
# R23-A/B-Kette: Basis (mit Vorlauf), dann je ein Schalter (bzw. ein abhaengiges Paar), 3 Laeufe.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 "$@" 2>&1 | grep -E "OW |WEG|Fertig" ; }
ow -Warm -Runs 3 -Tag 'r23'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_ASK_WIDE=1'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_SEND_FREE_FIRST=1'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_WIDE_THREADS=6'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_ASK_FIRST=1'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_CARD_STEPS_LEARN=1;VICTORY_LATE_FILLS=1'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_SWEEP_AHEAD=1'
echo KETTE FERTIG
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_PRESENT_ASIDE=1;VICTORY_PACE=auto'
ow -Runs 3 -Tag 'r23' -Set 'VICTORY_FRAME_PACE=auto;VICTORY_PACE_AT_PRESENT=1'
echo KETTE2 FERTIG
