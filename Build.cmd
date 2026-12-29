@echo off
setlocal
cd /d "%~dp0"
if not exist studio-ui\index.html (
  pushd studio-ui
  call npm ci || goto fail
  call npm run build || goto fail
  call npm test || goto fail
  popd
)
if not exist studio-ui\index.html goto fail
cargo test --locked || goto fail
cargo build --locked --release || goto fail
copy /Y "target\release\XXII-ARGB.exe" ".\XXII-ARGB.exe" || goto fail
echo XXII-ARGB.exe is ready.
pause
exit /b 0
:fail
echo Build failed. Check the first error above. The bundled interface needs no npm.
pause
exit /b 1
