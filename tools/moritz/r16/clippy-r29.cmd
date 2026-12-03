@echo off
rem clippy-r29.cmd (lokal): nur die zwei clippy-Laeufe der Pruefkette (ohne und mit --all-features), frueh, um
rem Fehler vor dem langen LTO-Build zu sehen. Braucht CMake fuer libopus.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
cd /d E:\gta6\r25
echo === CLIPPY 1 %TIME%
cargo clippy --workspace --all-targets --locked --target-dir E:/gta6/moritz-local/target-check -- -D warnings || exit /b 11
echo === CLIPPY 2 %TIME%
cargo clippy --workspace --all-targets --all-features --locked --target-dir E:/gta6/moritz-local/target-check -- -D warnings || exit /b 12
echo === CLIPPY FERTIG %TIME%
