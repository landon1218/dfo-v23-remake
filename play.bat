@echo off
rem Starts a server on this computer and the game. To join a friend: play.bat -Server ADDRESS
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0play.ps1" %*
if errorlevel 1 pause
