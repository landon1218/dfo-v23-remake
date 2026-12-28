# Build the programs, and put them where setup.ps1 would download them to.
param([switch]$Test)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
Set-Location -LiteralPath $root
cargo build --release -p dfo-server -p dfo-setup -p dfo-client
if ($LASTEXITCODE) { exit 1 }
# Named in full and with -LiteralPath, as PowerShell reads [ ] in a folder's name as a pattern.
[IO.Directory]::CreateDirectory("$root\bin") | Out-Null
[IO.Directory]::CreateDirectory("$root\client\bin") | Out-Null
Copy-Item -LiteralPath "$root\target\release\dfo-server.exe", "$root\target\release\dfo-setup.exe" -Destination "$root\bin" -Force
Copy-Item -LiteralPath "$root\target\release\dfo_client.dll" -Destination "$root\client\bin" -Force
(Select-String '^version = "(.+)"' -LiteralPath "$root\Cargo.toml" | Select-Object -First 1).Matches.Groups[1].Value | Set-Content -LiteralPath "$root\bin\version.txt"
if ($Test) { cargo test --release; exit $LASTEXITCODE }
exit 0
