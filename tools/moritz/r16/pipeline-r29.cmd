@echo off
rem pipeline-r29.cmd (lokal): volle Pruefkette fuer R29 (Worktree E:\gta6\r25, Zweig r26): clippy ohne und mit
rem --all-features, alle Tests des Workspace, Release-Build mit AVX2 (target-v3). Braucht CMake fuer libopus.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
cd /d E:\gta6\r25
echo === CLIPPY 1 %TIME%
cargo clippy --workspace --all-targets --locked --target-dir E:/gta6/moritz-local/target-check -- -D warnings || exit /b 11
echo === CLIPPY 2 %TIME%
cargo clippy --workspace --all-targets --all-features --locked --target-dir E:/gta6/moritz-local/target-check -- -D warnings || exit /b 12
echo === TESTS %TIME%
cargo test --workspace --locked --target-dir E:/gta6/moritz-local/target-check --no-fail-fast
echo === TESTS EXIT %ERRORLEVEL% %TIME%
echo === RELEASE AVX2 %TIME%
set RUSTFLAGS=-C target-cpu=x86-64-v3
cargo build --release --locked -p victory --target-dir E:/gta6/moritz-local/target-v3 || exit /b 14
echo === FERTIG %TIME%
