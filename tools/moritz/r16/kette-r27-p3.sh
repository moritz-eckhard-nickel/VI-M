#!/bin/bash
# Tag 2026-12-02, P3: Profil der TITEL-Threads (das Spiel selbst) mit der Diag-Exe; wartet auf das Ende von C1.
# Frage: worauf wartet der Render-/Hauptthread des Spiels pro Bild? (Submit-Thread 22 % untaetig, Helfer 88 %.)
cd /e/gta6/gta6
until grep -q "KETTE FERTIG" /e/gta6/moritz-local/r16/kette-r27-c1.log 2>/dev/null; do sleep 20; done
sleep 15
export MORITZ_VICTORY='E:/gta6/gta6/diag/victory.exe'
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S') mit $MORITZ_VICTORY"
powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:/gta6/moritz-local/r16/profil-snaps.ps1','-Out','E:/gta6/moritz-local/r16/profil-snaps-titel','-Every','30','-Count','22'"
owc "-Runs 1 -Tag 'r27b diag profil titel' -Set 'VICTORY_PROFILE=1','VICTORY_PROFILE_HZ=400','VICTORY_PROFILE_THREADS=title,victory-submit'"
mkdir -p /e/gta6/moritz-local/r16/profil-r27b-titel
cp "$LOCALAPPDATA"/victory/logs/profile-top.txt /e/gta6/moritz-local/r16/profil-r27b-titel/ 2>/dev/null
echo "KETTE FERTIG $(date '+%H:%M:%S')"
