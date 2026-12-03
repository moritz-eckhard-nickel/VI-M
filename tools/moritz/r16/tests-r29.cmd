@echo off
rem tests-r29.cmd (lokal): alle Tests des Workspace (Worktree E:\gta6\r25). Braucht CMake fuer libopus.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
cd /d E:\gta6\r25
echo === TESTS %TIME%
cargo test --workspace --locked --target-dir E:/gta6/moritz-local/target-check --no-fail-fast
echo === TESTS EXIT %ERRORLEVEL% %TIME%
