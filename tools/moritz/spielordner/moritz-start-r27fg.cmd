@echo off
rem Doppelklick-Start: moritz-start-r27fg.ps1 ohne ExecutionPolicy-Sperre.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0moritz-start-r27fg.ps1" %*
echo.
if errorlevel 1 pause
