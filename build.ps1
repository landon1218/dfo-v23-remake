# Build the programs, and put them where setup.ps1 would download them to.
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --release -p dfo-server -p dfo-setup -p dfo-client
if ($LASTEXITCODE) { exit 1 }
New-Item -ItemType Directory -Force bin, client\bin | Out-Null
Copy-Item target\release\dfo-server.exe, target\release\dfo-setup.exe bin\ -Force
Copy-Item target\release\dfo_client.dll client\bin\ -Force
(Select-String '^version = "(.+)"' Cargo.toml | Select-Object -First 1).Matches.Groups[1].Value | Set-Content bin\version.txt
if ($Test) { cargo test --release; exit $LASTEXITCODE }
exit 0
