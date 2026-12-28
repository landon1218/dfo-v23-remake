# Standalone DFO V23 Remake Server.
# Listens on 0.0.0.0:7050 by default so local (127.0.0.1) and remote players can join.
# Usage:
#   .\server.ps1
#   .\server.ps1 -Port 7050
#   .\server.ps1 -Listen 0.0.0.0:7050 -Database dfo.sqlite
param(
    [int]$Port = 7050,
    [string]$Listen = '',
    [string]$Database = 'dfo.sqlite'
)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
Set-Location -LiteralPath $root
$files = 'client\game'
$serverExe = "$root\bin\dfo-server.exe"
# Named in full and with -LiteralPath, as PowerShell reads [ ] in a folder's name as a pattern.
foreach ($needed in "$root\$files\Script.pvf", $serverExe) {
    if (-not (Test-Path -LiteralPath $needed)) {
        Write-Host "Missing $needed. Run setup.bat or build.ps1 first." -ForegroundColor Red
        exit 1
    }
}
if (-not $Listen) { $Listen = "0.0.0.0:$Port" }
& $serverExe --client $files --content content --database $Database --listen $Listen
exit $LASTEXITCODE
