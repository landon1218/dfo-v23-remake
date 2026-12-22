# Start a local server (if one is not already running on port 7050) and the game client.
# For standalone hosting/multiplayer, use server.bat + client.bat (or -ServerOnly / -Server HOST).
param([switch]$ServerOnly, [string]$Server)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$files = 'client\game'
$godot = 'tools\godot\Godot_v4.7.2-stable_win64.exe'
foreach ($needed in "$files\Script.pvf", $godot, 'bin\dfo-server.exe', 'client\bin\dfo_client.dll') {
    if (-not (Test-Path $needed)) { Write-Host "Please run setup.bat first: $needed is missing." -ForegroundColor Red; exit 1 }
}
if ($ServerOnly) { & bin\dfo-server.exe --client $files --content content --database dfo.sqlite --listen 0.0.0.0:7050; exit $LASTEXITCODE }
$process = $null
if (-not $Server) {
    $Server = '127.0.0.1'
    $alreadyRunning = $false
    try {
        $probe = New-Object System.Net.Sockets.TcpClient
        $ar = $probe.BeginConnect('127.0.0.1', 7050, $null, $null)
        if ($ar.AsyncWaitHandle.WaitOne(250, $false) -and $probe.Connected) {
            $alreadyRunning = $true
        }
        $probe.Close()
    } catch {}
    if (-not $alreadyRunning) {
        $serving = '--client', $files, '--content', 'content', '--database', 'dfo.sqlite', '--listen', '0.0.0.0:7050'
        $process = Start-Process bin\dfo-server.exe $serving -WindowStyle Minimized -PassThru
        if ($process.WaitForExit(2000)) {
            Write-Host 'The server did not start. Is another one still running on port 7050?' -ForegroundColor Red
            exit 1
        }
    }
}
try {
    if (-not (Test-Path client\.godot)) { Start-Process $godot '--headless', '--path', 'client', '--import' -Wait }
    Start-Process $godot '--path', 'client', '--', '--server', $Server -Wait
} finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id }
}
