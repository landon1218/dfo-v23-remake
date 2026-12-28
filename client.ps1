# Launches only the DFO V23 Remake client.
# Defaults to 127.0.0.1 on the login screen; pass -Server HOST[:PORT] to prefill another IP.
param([string]$Server = '')
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
Set-Location -LiteralPath $root
$files = 'client\game'
$godot = "$root\tools\godot\Godot_v4.7.2-stable_win64.exe"
# Named in full and with -LiteralPath, as PowerShell reads [ ] in a folder's name as a pattern.
foreach ($needed in "$root\$files\Script.pvf", $godot, "$root\client\bin\dfo_client.dll") {
    if (-not (Test-Path -LiteralPath $needed)) {
        Write-Host "Missing $needed. Run setup.bat or build.ps1 first." -ForegroundColor Red
        exit 1
    }
}
if (-not (Test-Path -LiteralPath "$root\client\.godot")) {
    & $godot --headless --path client --import | Out-Null
}
$gArgs = @('--path', 'client')
if ($Server) {
    $gArgs += @('--', '--server', $Server)
}
& $godot @gArgs
exit $LASTEXITCODE
