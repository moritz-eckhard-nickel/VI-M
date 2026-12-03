@echo off
rem build-schnell.cmd (lokal): schneller Diag-Build OHNE LTO (16 Einheiten) nur zum Zaehlen und fuer Bildtests,
rem eigener Zielordner target-fast. Zeiten dieser Exe sind NICHT mit den LTO-Exen vergleichbar.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
set CARGO_PROFILE_DIAG_LTO=off
set CARGO_PROFILE_DIAG_CODEGEN_UNITS=16
set CARGO_PROFILE_DIAG_DEBUG=0
cd /d E:\gta6\r25
cargo build --locked --profile diag -p victory --features diagnostics --target-dir E:/gta6/moritz-local/target-fast
echo BUILD-ENDE %ERRORLEVEL%
