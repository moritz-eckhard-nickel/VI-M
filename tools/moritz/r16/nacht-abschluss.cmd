@echo off
rem nacht-abschluss.cmd (lokal): Pruefkette (clippy beide, Tests), danach Release-Build LTO+AVX2. Kein Spiel daneben.
call E:\gta6\moritz-local\r16\pruefkette-r29c.cmd
echo === PRUEFKETTE EXIT %ERRORLEVEL%
call E:\gta6\moritz-local\r16\release-r29c.cmd
echo === ABSCHLUSS ENDE %TIME%
