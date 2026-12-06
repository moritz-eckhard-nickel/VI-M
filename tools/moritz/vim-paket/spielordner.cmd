@echo off
rem Asks for the game's folder again, then starts the game as a Series S.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1" -SeriesS -AskGame %*
pause
