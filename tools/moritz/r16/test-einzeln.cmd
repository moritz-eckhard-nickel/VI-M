@echo off
rem test-einzeln.cmd (lokal): den wackeligen Test host::refresh_tests::only_what_differs_goes_up dreimal allein.
set PATH=C:\Users\wcpbr\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\Python\Python313\site-packages\cmake\data\bin;%PATH%
set CMAKE_POLICY_VERSION_MINIMUM=3.5
cd /d E:\gta6\r25
for %%i in (1 2 3) do (
  echo === EINZELN %%i %TIME%
  cargo test -p victory-gpu --lib --locked --target-dir E:/gta6/moritz-local/target-check -- host::refresh_tests::only_what_differs_goes_up --exact
)
echo === EINZELN ENDE
