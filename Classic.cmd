@echo off
cd /d "%~dp0"
if not exist XXII-ARGB.exe (echo Run Build.cmd first. & pause & exit /b 1)
start "" XXII-ARGB.exe --classic
