@echo off
rem Runs the standalone DFO V23 Remake server (listens on 0.0.0.0:7050 by default).
rem Players connect with client.bat using 127.0.0.1 (local) or your LAN/WAN IP.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0server.ps1" %*
if errorlevel 1 pause
