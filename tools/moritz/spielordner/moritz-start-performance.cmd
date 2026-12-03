@echo off
rem Doppelklick-Start: moritz-start-performance.ps1 ohne ExecutionPolicy-Sperre.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0moritz-start-performance.ps1" %*
echo.
if errorlevel 1 pause
