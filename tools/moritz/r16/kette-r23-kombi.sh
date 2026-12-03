#!/bin/bash
# R23-Zusammenstellung: Profil jetzt mit SEND_FREE_FIRST + CARD_STEPS_LEARN + LATE_FILLS.
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 "$@" 2>&1 | grep -E "OW |WEG|Fertig" ; }
ow -Runs 3 -Tag 'r23 kombi'
ow -Runs 3 -Tag 'r23 kombi' -Set 'VICTORY_FRAME_PACE=auto;VICTORY_PACE_AT_PRESENT=1'
echo KOMBI FERTIG
