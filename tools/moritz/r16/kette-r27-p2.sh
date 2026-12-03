#!/bin/bash
# Tag 2026-12-02, P2: Profil der Diagnose-Exe im Autobench. Die Exe liegt als E:/gta6/gta6/diag/victory.exe
# (der Prozess MUSS "victory" heissen, sonst finden moritz-input und cu.ps1 das Spielfenster nicht).
# Vorlauf + 1 Lauf, beide mit dem Sampling-Profiler.
# Ergebnis: %LOCALAPPDATA%/victory/logs/profile-top.txt und profile-*.folded (werden am Ende hierher kopiert).
cd /e/gta6/gta6
export MORITZ_VICTORY='E:/gta6/gta6/diag/victory.exe'
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S') mit $MORITZ_VICTORY"
owc "-Warm -Runs 1 -Tag 'r27b diag profil' -Set 'VICTORY_PROFILE=1','VICTORY_PROFILE_THREADS=victory-submit,victory-wide,victory-list,victory-relay,victory-send'"
mkdir -p /e/gta6/moritz-local/r16/profil-r27b
cp "$LOCALAPPDATA"/victory/logs/profile-top.txt "$LOCALAPPDATA"/victory/logs/profile-*.folded /e/gta6/moritz-local/r16/profil-r27b/ 2>/dev/null
echo "KETTE FERTIG $(date '+%H:%M:%S')"
