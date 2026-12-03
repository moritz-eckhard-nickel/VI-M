@echo off
rem release-r29c.cmd (lokal): Release-Build (LTO, AVX2 = x86-64-v3) des Stands R29c, Ziel target-v3.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
set RUSTFLAGS=-C target-cpu=x86-64-v3
cd /d E:\gta6\r25
echo === RELEASE AVX2 %TIME%
cargo build --release --locked -p victory --target-dir E:/gta6/moritz-local/target-v3
echo === RELEASE EXIT %ERRORLEVEL% %TIME%
