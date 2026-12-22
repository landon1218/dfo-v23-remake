# Launches only the DFO V23 Remake client.
# Defaults to 127.0.0.1 on the login screen; pass -Server HOST[:PORT] to prefill another IP.
param([string]$Server = '')
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$files = 'client\game'
$godot = 'tools\godot\Godot_v4.7.2-stable_win64.exe'
foreach ($needed in "$files\Script.pvf", $godot, 'client\bin\dfo_client.dll') {
    if (-not (Test-Path $needed)) {
        Write-Host "Missing $needed. Run setup.bat or build.ps1 first." -ForegroundColor Red
        exit 1
    }
}
if (-not (Test-Path client\.godot)) {
    Start-Process $godot '--headless', '--path', 'client', '--import' -Wait
}
$gArgs = @('--path', 'client')
if ($Server) {
    $gArgs += @('--', '--server', $Server)
}
& $godot @gArgs
exit $LASTEXITCODE
