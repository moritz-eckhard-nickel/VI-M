@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0moritz-input.ps1" %*
pause
