@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0installer\uninstall.ps1"
if %ERRORLEVEL% NEQ 0 pause
