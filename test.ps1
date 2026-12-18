# Custom DFO V23 Remake Test & Parity Tool launcher.
# Examples:
#   .\test.ps1                          # Run audit + all skills + parity + GDScript check
#   .\test.ps1 -Mode audit -Class all   # Audit compilation & skill coverage
#   .\test.ps1 -Mode skills -Class priest -Report docs\SKILL_REPORT.md
#   .\test.ps1 -Mode parity             # 1:1 DFO V23 physics/combat parity checks
#   .\test.ps1 -Mode dungeon -Class all # Live TCP server smoke test for all 6 classes
#   .\test.ps1 -Mode godot -Class priest -Practise "1,3,4,5"  # Live Godot client capture
#   .\test.ps1 -Mode bench -Class priest                      # Launch interactive Godot Test Bench
param(
    [ValidateSet('all', 'audit', 'skills', 'parity', 'dungeon', 'godot', 'bench')]
    [string]$Mode = 'all',
    [string]$Class = 'all',
    [string]$Only = '',
    [string]$Report = '',
    [string]$Json = '',
    [string]$Practise = '',
    [switch]$Strict
)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$godot = Join-Path $PSScriptRoot 'tools\godot\Godot_v4.7.2-stable_win64_console.exe'

function Test-GDScript {
    if (Test-Path $godot) {
        Write-Host "=== GDScript syntax check (re/check.gd) ==="
        $out = & $godot --headless --path client -s (Join-Path $PSScriptRoot 're\check.gd') 2>&1
        if ($LASTEXITCODE -ne 0) {
            $out | Write-Host
            throw "GDScript check failed"
        }
        Write-Host "  [PASS] All GDScript files parsed cleanly"
    }
}

switch ($Mode) {
    'audit' {
        $args = @('run', '--release', '-p', 'dfo-tester', '--', 'audit', $Class)
        if ($Strict) { $args += '--strict' }
        & cargo @args
        exit $LASTEXITCODE
    }
    'skills' {
        $args = @('run', '--release', '-p', 'dfo-tester', '--', 'skills', $Class)
        if ($Only) { $args += @('--only', $Only) }
        if ($Report) { $args += @('--md', $Report) }
        if ($Json) { $args += @('--json', $Json) }
        & cargo @args
        exit $LASTEXITCODE
    }
    'parity' {
        & cargo run --release -p dfo-tester -- parity
        exit $LASTEXITCODE
    }
    'dungeon' {
        & cargo run --release -p dfo-tester -- dungeon $Class
        exit $LASTEXITCODE
    }
    'godot' {
        Test-GDScript
        $jobMap = @{ 'swordman' = 0; 'slayer' = 0; 'fighter' = 1; 'gunner' = 2; 'mage' = 3; 'priest' = 4; 'atgunner' = 5; 'all' = 0 }
        $job = if ($Class -match '^\d+$') { [int]$Class } else { $jobMap[$Class.ToLower()] }
        $weaponMap = @{ 0 = 10002; 1 = 15002; 2 = 20002; 3 = 25002; 4 = 30002; 5 = 20002 }
        $outDir = Join-Path $PSScriptRoot "re\out\test_godot_job$job"
        New-Item -ItemType Directory -Force $outDir | Out-Null
        Remove-Item (Join-Path $outDir '*.png') -ErrorAction SilentlyContinue
        $db = Join-Path $outDir 'test.sqlite'
        Remove-Item "$db*" -ErrorAction SilentlyContinue

        $skills = @{}
        1..168 | ForEach-Object { $skills["$_"] = 10 }
        169..191 | ForEach-Object { $skills["$_"] = 1 }
        $seedObj = @{ job = $job; exp = 30000000; gold = 9999999; bag = @(, @(3037, 500)); skills = $skills }
        $seedArg = (($seedObj | ConvertTo-Json -Depth 4 -Compress) -replace '"', '\"')
        & cargo run -q --release -p dfo-server --example seed -- $db "Practice" "bot password" $seedArg
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        $port = 7099
        $srvLog = Join-Path $outDir 'server.log'
        $srvErr = Join-Path $outDir 'server.err.log'
        $cliLog = Join-Path $outDir 'client.log'
        $cliErr = Join-Path $outDir 'client.err.log'
        $serverBin = Join-Path $PSScriptRoot 'target\release\dfo-server.exe'
        if (-not (Test-Path $serverBin)) { $serverBin = Join-Path $PSScriptRoot 'bin\dfo-server.exe' }
        $server = Start-Process -PassThru -WindowStyle Hidden $serverBin `
            -ArgumentList "--client", "client/game", "--content", "content", "--database", "`"$db`"", "--listen", "127.0.0.1:$port" `
            -RedirectStandardOutput $srvLog -RedirectStandardError $srvErr
        try {
            $ready = $false
            for ($i = 0; $i -lt 60; $i++) {
                Start-Sleep -Milliseconds 500
                $txt = ((Get-Content $srvLog -Raw -ErrorAction SilentlyContinue) + "`n" + (Get-Content $srvErr -Raw -ErrorAction SilentlyContinue))
                if ($txt -match 'listening') {
                    $ready = $true; break
                }
                if ($server.HasExited) { break }
            }
            if (-not $ready) {
                if (Test-Path $srvErr) { Get-Content $srvErr | Write-Host }
                throw "dfo-server did not start listening on port $port"
            }
            $gArgs = @('--path', 'client', '--position', '-4000,200', '--audio-driver', 'Dummy', '--',
                '--server', "127.0.0.1:$port", '--bot', 'Practice', '--shots', "`"$outDir`"", '--job', "$job")
            if ($Practise) {
                $gArgs += @('--practise', $Practise)
            } else {
                $gArgs += @('--windows', '1')
            }
            $client = Start-Process -PassThru -WindowStyle Hidden $godot -ArgumentList $gArgs `
                -RedirectStandardOutput $cliLog -RedirectStandardError $cliErr
            $null = $client.Handle
            if (-not $client.WaitForExit(180000)) {
                Stop-Process -Id $client.Id -Force -ErrorAction SilentlyContinue
                throw "Godot client timed out after 180s"
            }
            $client.WaitForExit()
            $code = $client.ExitCode
            $shots = @(Get-ChildItem $outDir -Filter '*.png' -ErrorAction SilentlyContinue)
            $errs = @()
            if (Test-Path $cliErr) {
                $errs = @(Get-Content $cliErr | Where-Object { $_ -match 'SCRIPT ERROR|Parse Error|Invalid (call|get|set|operand|type|access)' -and $_ -notmatch 'Invalid comment' })
            }
            Write-Host "=== LIVE GODOT CLIENT TEST (job $job) ==="
            Write-Host "  Exit code : $code"
            Write-Host "  Captures  : $($shots.Count) PNGs in $outDir"
            if ($errs.Count -gt 0) {
                Write-Host "  Errors    :"
                $errs | Select-Object -First 10 | ForEach-Object { Write-Host "    $_" }
                exit 1
            }
            if ($code -ne 0) {
                if (Test-Path $cliLog) { Get-Content $cliLog | Select-Object -Last 20 | Write-Host }
                exit $code
            }
            Write-Host "  [PASS] Live Godot client ran cleanly"
        } finally {
            if ($server -and -not $server.HasExited) { Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue }
        }
        exit 0
    }
    'bench' {
        Test-GDScript
        $jobMap = @{ 'swordman' = 0; 'slayer' = 0; 'fighter' = 1; 'gunner' = 2; 'mage' = 3; 'priest' = 4; 'atgunner' = 5; 'all' = 4 }
        $job = if ($Class -match '^\d+$') { [int]$Class } else { $jobMap[$Class.ToLower()] }
        $db = Join-Path $PSScriptRoot "re\out\bench.sqlite"
        New-Item -ItemType Directory -Force (Split-Path $db) | Out-Null
        Remove-Item "$db*" -ErrorAction SilentlyContinue
        $skills = @{}
        1..168 | ForEach-Object { $skills["$_"] = 10 }
        169..191 | ForEach-Object { $skills["$_"] = 1 }
        $seedArg = ((@{ job = $job; exp = 30000000; gold = 9999999; bag = @(, @(3037, 999)); skills = $skills } | ConvertTo-Json -Depth 4 -Compress) -replace '"', '\"')
        & cargo run -q --release -p dfo-server --example seed -- $db "Bench" "bench" $seedArg
        $server = Start-Process -PassThru -WindowStyle Hidden (Join-Path $PSScriptRoot 'target\release\dfo-server.exe') `
            -ArgumentList "--client", "client/game", "--content", "content", "--database", "`"$db`"", "--listen", "127.0.0.1:7098"
        try {
            Start-Sleep -Seconds 2
            & (Join-Path $PSScriptRoot 'tools\godot\Godot_v4.7.2-stable_win64.exe') --path client -- --server 127.0.0.1:7098 --test-bench 1
        } finally {
            if (-not $server.HasExited) { Stop-Process -Id $server.Id -Force }
        }
    }
    'all' {
        Test-GDScript
        $args = @('run', '--release', '-p', 'dfo-tester', '--', 'all')
        if ($Report) { $args += @('--md', $Report) }
        if ($Json) { $args += @('--json', $Json) }
        & cargo @args
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        & cargo run --release -p dfo-tester -- dungeon all
        exit $LASTEXITCODE
    }
}
