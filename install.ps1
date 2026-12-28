# Sable one-line installer for Windows.
# Usage:
#   irm https://raw.githubusercontent.com/Edipcm-hash/sable/main/install.ps1 | iex
#   .\install.ps1 -Version v2.3.0 -InstallDir "$env:LOCALAPPDATA\Programs\Sable\bin"
# Downloads the matching GitHub release ZIP, verifies it against SHA256SUMS and
# installs sable.exe. Temporary files are removed on exit.
param(
    [string]$Version = "",
    [string]$InstallDir = "",
    [ValidateSet("msvc", "gnu")]
    [string]$Variant = "msvc",
    [ValidateSet("auto", "x64", "arm64")]
    [string]$Architecture = "auto",
    [string]$Repo = "Edipcm-hash/sable",
    [switch]$NoPath
)
$ErrorActionPreference = "Stop"
if (-not $InstallDir) { $InstallDir = Join-Path $env:LOCALAPPDATA "Programs\Sable\bin" }
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("sable-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
try {
    if (-not $Version) {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "sable-installer" }
        $Version = $release.tag_name
    }
    if (-not $Version) { throw "Could not determine the latest release; pass -Version vX.Y.Z" }
    if ($Architecture -eq "auto") {
        if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64" -or $env:PROCESSOR_ARCHITEW6432 -eq "ARM64") { $Architecture = "arm64" } else { $Architecture = "x64" }
    }
    if ($Architecture -eq "arm64" -and $Variant -ne "msvc") { throw "Windows ARM64 assets are MSVC only; use -Variant msvc" }
    $archLabel = if ($Architecture -eq "x64") { "x86_64" } else { "aarch64" }
    $asset = "sable-$Version-windows-$archLabel-$Variant.zip"
    $base = "https://github.com/$Repo/releases/download/$Version"
    Write-Host "Sable $Version (windows-$archLabel-$Variant) -> $(Join-Path $InstallDir 'sable.exe')"
    $zip = Join-Path $tmp $asset
    $sums = Join-Path $tmp "SHA256SUMS"
    Invoke-WebRequest -UseBasicParsing -Uri "$base/$asset" -OutFile $zip
    Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS" -OutFile $sums
    $line = Get-Content $sums | Where-Object { $_ -match "  $([regex]::Escape($asset))$" } | Select-Object -First 1
    if (-not $line) { throw "SHA256SUMS has no entry for $asset" }
    $expected = ($line -split "  ", 2)[0].ToLowerInvariant()
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { throw "Checksum mismatch for $asset" }
    $unpacked = Join-Path $tmp "unpacked"
    Expand-Archive -LiteralPath $zip -DestinationPath $unpacked -Force
    $exe = Join-Path $unpacked "sable.exe"
    if (-not (Test-Path -LiteralPath $exe)) { throw "Release ZIP did not contain sable.exe" }
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -LiteralPath $exe -Destination (Join-Path $InstallDir "sable.exe") -Force
    Write-Host "Installed: $(Join-Path $InstallDir 'sable.exe')"
    Write-Host ("Version:   " + (& (Join-Path $InstallDir "sable.exe") --version))
    if (-not $NoPath) {
        $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
        if (($userPath -split ";") -notcontains $InstallDir) {
            [Environment]::SetEnvironmentVariable("Path", ((@($userPath, $InstallDir) | Where-Object { $_ }) -join ";"), "User")
            Write-Host "Added $InstallDir to the user PATH. Open a new terminal to use sable."
        }
    }
} finally {
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
