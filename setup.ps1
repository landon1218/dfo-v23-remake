# Gets everything ready to play: the programs, the Godot engine, and the game files, which are
# taken from your own DFO V23 (English) folder. See setup.bat.
param(
    [string]$GameFolder,
    # Build the programs here instead of downloading them. Needs Rust and the Visual Studio C++ tools.
    [switch]$Build
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'  # Downloads are many times slower with the bar.
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
# PowerShell reads [ ] in a folder's name as a pattern, also through the current folder. So files are
# named in full here, with -LiteralPath where there is one.
$root = $PSScriptRoot
Set-Location -LiteralPath $root

$repository = 'landon1218/dfo-v23-remake'
$godot = "$root\tools\godot\Godot_v4.7.2-stable_win64.exe"
$godotHash = 'ab1824f85bfd8e0e4128182c000c4003a3e042245b2967848d089b2a04b22424'
$godotPage = 'https://github.com/godotengine/godot/releases/download/4.7.2-stable/Godot_v4.7.2-stable_win64.exe.zip'
$programs = "$root\bin\dfo-server.exe", "$root\bin\dfo-setup.exe", "$root\client\bin\dfo_client.dll"

function Get-Archive($Address, $Folder) {
    $file = Join-Path ([IO.Path]::GetTempPath()) "dfo-remake-$PID.zip"
    try {
        Invoke-WebRequest $Address -OutFile $file -UseBasicParsing
        # Not Expand-Archive, which unpacks to the wrong place if the folder has [ ] in its name.
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [IO.Compression.ZipFile]::OpenRead($file)
        try {
            foreach ($entry in $zip.Entries | Where-Object Name) {
                $to = [IO.Path]::Combine($Folder, $entry.FullName)
                [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($to)) | Out-Null
                [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $to, $true)
            }
        } finally {
            $zip.Dispose()
        }
    } finally {
        Remove-Item -LiteralPath $file -ErrorAction SilentlyContinue
    }
}

function Select-GameFolder {
    Add-Type -AssemblyName System.Windows.Forms
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    $dialog.Description = 'Choose your DFO V23 (English) folder, the one with Script.pvf in it.'
    $dialog.ShowNewFolderButton = $false
    if ($dialog.ShowDialog() -eq 'OK') { $dialog.SelectedPath }
}

try {
    Write-Host "`n[1/3] Programs"
    $version = (Select-String '^version = "(.+)"' -LiteralPath "$root\Cargo.toml" | Select-Object -First 1).Matches.Groups[1].Value
    # Programs of another version do not understand these files.
    $have = if (Test-Path -LiteralPath "$root\bin\version.txt") { (Get-Content -LiteralPath "$root\bin\version.txt" -Raw).Trim() }
    if ($Build) {
        & .\build.ps1
        if ($LASTEXITCODE) { throw 'The programs could not be built.' }
    } elseif ($have -eq $version -and -not ($programs | Where-Object { -not (Test-Path -LiteralPath $_) })) {
        Write-Host '  Already there.'
    } else {
        Write-Host "  Downloading version $version..."
        try {
            Get-Archive "https://github.com/$repository/releases/download/v$version/dfo-remake-windows.zip" $root
        } catch {
            throw "The programs of version $version could not be downloaded ($($_.Exception.Message)). Try again later, or install Rust from https://rustup.rs and run: setup.bat -Build"
        }
    }

    Write-Host "`n[2/3] Godot engine"
    if (Test-Path -LiteralPath $godot) {
        Write-Host '  Already there.'
    } else {
        Write-Host '  Downloading from godotengine on GitHub (86 MB)...'
        Get-Archive $godotPage "$root\tools\godot"
        if ((Get-FileHash -LiteralPath $godot -Algorithm SHA256).Hash -ne $godotHash) {
            Remove-Item -LiteralPath $godot
            throw 'The download of Godot was damaged. Please run the setup again.'
        }
    }

    Write-Host "`n[3/3] Game files"
    # audio.xml is copied last, so with it everything is there.
    if (-not $GameFolder -and (Test-Path -LiteralPath "$root\client\game\audio.xml")) { $GameFolder = 'client\game' }
    if (-not $GameFolder) {
        Write-Host '  The remake comes without game files. Choose your own DFO V23 (English) folder.'
        $GameFolder = Select-GameFolder
        if (-not $GameFolder) { throw 'No folder was chosen.' }
    }
    # A path dropped on setup.bat can end in a quotation mark.
    & bin\dfo-setup.exe $GameFolder.Trim('"').TrimEnd('\') client\game
    if ($LASTEXITCODE) { throw 'The game files could not be taken from that folder.' }
    # Godot has to look through the project once before it can run it.
    # Godot is a window program; piping its output makes PowerShell wait for it.
    & $godot --headless --path client --import | Out-Null

    Write-Host "`nAll set. Start the game with play.bat.`n" -ForegroundColor Green
} catch {
    Write-Host "`n$($_.Exception.Message)`n" -ForegroundColor Red
    exit 1
}
