@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0moritz-autotest.ps1" %*
pause
