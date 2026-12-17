@echo off
rem Run this once before playing. You can also drop your DFO V23 folder on it.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup.ps1" %*
set RESULT=%ERRORLEVEL%
if not defined NOPAUSE pause
exit /b %RESULT%
