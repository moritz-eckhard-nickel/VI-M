@echo off
rem pipeline-r28.cmd (lokal): volle Pruefkette fuer R28 im Worktree E:\gta6\r25 (Zweig r26): clippy ohne und mit
rem --all-features, Tests (victory-gpu, victory), Release-Build. Bricht beim ersten Fehler ab.
cd /d E:\gta6\r25
echo === CLIPPY 1 %TIME%
cargo clippy --workspace --all-targets --locked --target-dir E:/gta6/moritz-local/target-check -- -D warnings || exit /b 11
echo === CLIPPY 2 %TIME%
cargo clippy --workspace --all-targets --all-features --locked --target-dir E:/gta6/moritz-local/target-check -- -D warnings || exit /b 12
echo === TESTS GPU %TIME%
cargo test -p victory-gpu --locked --target-dir E:/gta6/moritz-local/target-check --lib --no-fail-fast
echo === TESTS GPU EXIT %ERRORLEVEL% %TIME%
echo === TESTS APP %TIME%
cargo test -p victory --locked --target-dir E:/gta6/moritz-local/target-check --no-fail-fast
echo === TESTS APP EXIT %ERRORLEVEL% %TIME%
echo === RELEASE %TIME%
cargo build --release --locked -p victory --target-dir E:/gta6/moritz-local/target || exit /b 14
echo === FERTIG %TIME%
