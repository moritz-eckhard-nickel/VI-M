#!/bin/bash
# Tag 2026-12-02, P5 (ersetzt P3 und P4): zwei Profil-Laeufe mit der Diag-Exe, sobald kein Spiel mehr laeuft.
#  Lauf A: Threads des SPIELS + Submit-Thread, 200 Hz. Frage: wohin gehen die ~9 Kerne Prozessorzeit pro Bild?
#  Lauf B: unsere Threads (Listen-Uebersetzer, Helfer, Relay, Send), mit Schnappschuessen der grossen Datei.
# Schnappschuesse alle 30 s; das Messfenster nennt die Zeile WERTE in results.txt (UTC).
cd /e/gta6/gta6
while tasklist //FI "IMAGENAME eq victory.exe" 2>/dev/null | grep -qi victory.exe; do sleep 10; done
sleep 20
export MORITZ_VICTORY='E:/gta6/gta6/diag/victory.exe'
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
snaps() { powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:/gta6/moritz-local/r16/profil-snaps.ps1','-Out','E:/gta6/moritz-local/r16/$1','-Every','30','-Count','20','-Alle'" ; }
echo "KETTE START $(date '+%H:%M:%S') mit $MORITZ_VICTORY"
echo "--- $(date '+%H:%M:%S') Lauf A: Titel-Threads"
snaps profil-snaps-titel
owc "-Runs 1 -Tag 'r27b diag profil titel' -Set 'VICTORY_PROFILE=1','VICTORY_PROFILE_HZ=200','VICTORY_PROFILE_THREADS=title,victory-submit'"
mkdir -p /e/gta6/moritz-local/r16/profil-r27b-titel
cp "$LOCALAPPDATA"/victory/logs/profile-top.txt /e/gta6/moritz-local/r16/profil-r27b-titel/ 2>/dev/null
sleep 20
echo "--- $(date '+%H:%M:%S') Lauf B: unsere Threads"
snaps profil-snaps-liste
owc "-Runs 1 -Tag 'r27b diag profil liste' -Set 'VICTORY_PROFILE=1','VICTORY_PROFILE_THREADS=victory-list,victory-wide,victory-relay,victory-send,victory-submit'"
mkdir -p /e/gta6/moritz-local/r16/profil-r27b-liste
cp "$LOCALAPPDATA"/victory/logs/profile-top.txt /e/gta6/moritz-local/r16/profil-r27b-liste/ 2>/dev/null
echo "KETTE FERTIG $(date '+%H:%M:%S')"
