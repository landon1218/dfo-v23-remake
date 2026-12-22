@echo off
rem Launches the DFO V23 Remake Godot client (defaults to 127.0.0.1 on the Login screen).
rem Start the server separately with server.bat, or pass a remote IP: client.bat -Server 192.168.1.50
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0client.ps1" %*
if errorlevel 1 pause
