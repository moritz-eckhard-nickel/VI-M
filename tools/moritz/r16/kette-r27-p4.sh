#!/bin/bash
# Tag 2026-12-02, P4: Profil der LISTEN-UEBERSETZER (victory-list) im Spielfenster, mit Schnappschuessen der grossen
# Datei (-Alle); wartet auf das Ende von P3. Frage: was kostet die Uebersetzung pro Bild im Spiel (nicht im Menue)?
cd /e/gta6/gta6
until grep -q "KETTE FERTIG" /e/gta6/moritz-local/r16/kette-r27-p3.log 2>/dev/null; do sleep 20; done
sleep 15
export MORITZ_VICTORY='E:/gta6/gta6/diag/victory.exe'
owc() { powershell -NoProfile -ExecutionPolicy Bypass -Command "& ./moritz-openworld.ps1 -Profile r27 $1" 2>&1 | grep -E "OW |Fertig|NICHT GEWERTET|ABSTURZ|WEG HAENGT|laeuft schon" ; }
echo "KETTE START $(date '+%H:%M:%S') mit $MORITZ_VICTORY"
powershell -NoProfile -Command "Start-Process powershell -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','E:/gta6/moritz-local/r16/profil-snaps.ps1','-Out','E:/gta6/moritz-local/r16/profil-snaps-liste','-Every','30','-Count','22','-Alle'"
owc "-Runs 1 -Tag 'r27b diag profil liste' -Set 'VICTORY_PROFILE=1','VICTORY_PROFILE_THREADS=victory-list,victory-submit'"
mkdir -p /e/gta6/moritz-local/r16/profil-r27b-liste
cp "$LOCALAPPDATA"/victory/logs/profile-top.txt /e/gta6/moritz-local/r16/profil-r27b-liste/ 2>/dev/null
echo "KETTE FERTIG $(date '+%H:%M:%S')"
