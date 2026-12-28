# Start a local server (if one is not already running on port 7050) and the game client.
# For standalone hosting/multiplayer, use server.bat + client.bat (or -ServerOnly / -Server HOST).
param([switch]$ServerOnly, [string]$Server)
$ErrorActionPreference = 'Stop'
# PowerShell reads [ ] in a folder's name as a pattern, also through the current folder. So files are
# named in full here, with -LiteralPath where there is one.
$root = $PSScriptRoot
Set-Location -LiteralPath $root
$files = 'client\game'
$godot = "$root\tools\godot\Godot_v4.7.2-stable_win64.exe"
foreach ($needed in "$root\$files\Script.pvf", $godot, "$root\bin\dfo-server.exe", "$root\client\bin\dfo_client.dll") {
    if (-not (Test-Path -LiteralPath $needed)) { Write-Host "Please run setup.bat first: $needed is missing." -ForegroundColor Red; exit 1 }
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
        # Start-Process takes no -LiteralPath, so it is given the folder with [ ] escaped.
        $process = Start-Process bin\dfo-server.exe $serving -WorkingDirectory ([WildcardPattern]::Escape($root)) -WindowStyle Minimized -PassThru
        if ($process.WaitForExit(2000)) {
            Write-Host 'The server did not start. Is another one still running on port 7050?' -ForegroundColor Red
            exit 1
        }
    }
}
try {
    # Godot is a window program; piping its output makes PowerShell wait for it.
    if (-not (Test-Path -LiteralPath "$root\client\.godot")) { & $godot --headless --path client --import | Out-Null }
    & $godot '--path' 'client' '--' '--server' $Server | Out-Null
} finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id }
}
