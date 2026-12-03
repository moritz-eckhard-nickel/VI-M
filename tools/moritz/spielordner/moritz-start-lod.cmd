@echo off
rem LOKAL: LOD-Build (Marvisak #3817), nie pushen.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0moritz-start-lod.ps1" %*
echo.
if errorlevel 1 pause
