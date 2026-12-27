# Local directory only. No elevation, global packages or changes to client settings.
[CmdletBinding()]
param([string]$Repo = '', [switch]$Build, [switch]$Offline)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$Version = '0.2.0'
if ($Build -and $Repo) { throw 'Choose -Repo or -Build.' }
if ($env:OS -ne 'Windows_NT') { throw 'Use sh install.sh on Linux/macOS.' }
if (-not [Environment]::Is64BitOperatingSystem) { throw '64-bit Windows required.' }
Push-Location -LiteralPath $PSScriptRoot
try {
    $App = Join-Path $PSScriptRoot 'rhythm-market.exe'
    if (-not (Test-Path -LiteralPath $App -PathType Leaf)) {
        if ($Repo) {
            if ($Offline) { throw 'Offline mode forbids downloads.' }
            if ($Repo -cnotmatch '^[a-zA-Z0-9_-]+/[a-zA-Z0-9_.-]+$' -or $Repo.Contains('..') -or $Repo.EndsWith('/.')) { throw 'Expected OWNER/REPO.' }
            $Temp = Join-Path $PSScriptRoot ('.rm-setup.'+[Guid]::NewGuid().ToString('N'))
            [IO.Directory]::CreateDirectory($Temp) | Out-Null
            try {
                [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
                $Asset = "RhythmMarket-v$Version-windows-x64.zip"
                $Base = "https://github.com/$Repo/releases/download/v$Version"
                $Zip = Join-Path $Temp $Asset
                $Hashes = Join-Path $Temp 'SHA256SUMS.txt'
                Invoke-WebRequest "$Base/SHA256SUMS.txt" -UseBasicParsing -OutFile $Hashes -TimeoutSec 60
                $Match = @(Get-Content -LiteralPath $Hashes | Where-Object { $_ -cmatch ('^[a-f0-9]{64}  '+[regex]::Escape($Asset)+'$') })
                if ($Match.Count -ne 1) { throw 'Missing or ambiguous asset checksum.' }
                Invoke-WebRequest "$Base/$Asset" -UseBasicParsing -OutFile $Zip -TimeoutSec 240
                if ((Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash -ne $Match[0].Substring(0,64)) { throw 'Release checksum mismatch.' }
                Add-Type -AssemblyName System.IO.Compression.FileSystem
                $Archive=[IO.Compression.ZipFile]::OpenRead($Zip)
                try {
                    $Item=$Archive.GetEntry('RhythmMarket/rhythm-market.exe')
                    if ($null -eq $Item) { throw 'Missing binary.' }
                    [IO.Compression.ZipFileExtensions]::ExtractToFile($Item,$App,$false)
                } finally { $Archive.Dispose() }
            } finally { Remove-Item -LiteralPath $Temp -Recurse -Force }
        } else {
            if (-not (Test-Path -LiteralPath 'Cargo.toml') -or -not (Get-Command 'cargo' -ErrorAction SilentlyContinue)) {
                throw 'Get the Windows x64 ZIP, pass -Repo OWNER/REPO, or install Rust 1.88+ and build from source.'
            }
            $BuildArgs = @('build','--release','--locked','--target-dir','target')
            if ($Offline) { $BuildArgs += '--offline' }
            & cargo @BuildArgs
            if ($LASTEXITCODE -ne 0) { throw 'Build failed.' }
            [IO.File]::Copy((Join-Path $PSScriptRoot 'target\release\rhythm-market.exe'), $App, $false)
        }
    }
    if ((Get-Item -LiteralPath $App).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected executable link.' }
    $Installed = & $App --version
    if ($LASTEXITCODE -ne 0 -or $Installed -ne "rhythm-market $Version") { throw "Use a fresh folder for v$Version." }
    $SetupArgs=@('setup','--dir','.')
    if ($Offline) { $SetupArgs += '--offline' }
    & $App @SetupArgs
    if ($LASTEXITCODE -ne 0) { throw 'Setup failed. See the message above.' }
} finally { Pop-Location }
