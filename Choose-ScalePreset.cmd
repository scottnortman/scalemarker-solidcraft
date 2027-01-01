@echo off
powershell.exe -NoProfile -STA -File "%~dp0Choose-ScalePreset.ps1"
if errorlevel 1 pause
