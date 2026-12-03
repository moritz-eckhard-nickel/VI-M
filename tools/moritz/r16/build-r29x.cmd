@echo off
rem build-r29x.cmd (lokal): gemeinsamer Diag-Build R29x = Umbau 1-4 + Konstanten-Tabellen (Schalter) + libopus
rem (Schalter) + AVX2 (target-cpu=x86-64-v3), in eigenem Zielordner target-v3. Braucht CMake (pip) fuer libopus.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
set RUSTFLAGS=-C target-cpu=x86-64-v3
cd /d E:\gta6\r25
cargo build --locked --profile diag -p victory --features diagnostics --target-dir E:/gta6/moritz-local/target-v3
