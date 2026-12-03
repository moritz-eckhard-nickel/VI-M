@echo off
rem Aufnahme ab dem aktuellen Prolog-Schnappschuss mit dem Performance-Profil.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0moritz-autotest.ps1" -Record -Save prolog-aktuell -Profile performance %*
pause
