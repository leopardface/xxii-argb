@echo off
cd /d "%~dp0"
cargo test && cargo build --release && copy /Y "target\release\XXII-ARGB.exe" ".\XXII-ARGB.exe"
if errorlevel 1 echo Build failed. Check Rust x64 and the Windows linker.
pause
