@echo off
rem pruefkette-r29c.cmd (lokal): clippy ohne und mit --all-features, alle Tests (Worktree E:\gta6\r25).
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
