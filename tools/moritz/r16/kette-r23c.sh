#!/bin/bash
# R23c: 720p (Profil r23c) mit MIP_SKIP 1 / 2 / 0, dazu 540p mit MIP_SKIP 1; je 2 Laeufe (grosse Hebel).
cd /e/gta6/gta6
ow() { powershell -NoProfile -ExecutionPolicy Bypass -File moritz-openworld.ps1 -Profile r23c "$@" 2>&1 | grep -E "OW |Fertig" ; }
shots() { powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:/gta6/moritz-local/r16/shots-during.ps1','-Out','E:/gta6/moritz-local/shots/$1','-Count','10','-Every','12'"; }
shots r23c-skip1; ow -Runs 2 -Tag 'r23c 720p skip1'
shots r23c-skip2; ow -Runs 2 -Tag 'r23c 720p skip2' -Set 'VICTORY_MIP_SKIP=2'
ow -Runs 2 -Tag 'r23c 720p skip0' -Set 'VICTORY_MIP_SKIP=0'
ow -Runs 2 -Tag 'r23c 540p skip1' -Set 'VICTORY_MENU_S_RES=540'
echo KETTE FERTIG
