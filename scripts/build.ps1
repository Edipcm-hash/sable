# Sable gelistirme yardimcisi: bu makinede cargo'yu dogru PATH ile calistirir.
# Kullanim:
#   .\scripts\build.ps1                         -> cargo build --offline
#   .\scripts\build.ps1 test --offline          -> cargo test --offline
#   .\scripts\build.ps1 build --release --offline
#   .\scripts\build.ps1 clippy --offline --all-targets --quiet -DenyWarnings
#     (PowerShell '--' isaretini yuttugu icin -D warnings' icin bu switch kullanilir)
param(
    [switch]$DenyWarnings,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$toolsBin = Join-Path $root '.tools\bin'
$dlltool = Join-Path $toolsBin 'dlltool.exe'

# rustc, x86_64-pc-windows-gnu hedefinde raw-dylib icin dlltool arar.
# Bu makinedeki Rust kurulumunda dlltool yok; Android NDK'nin LLVM dlltool'unu
# dlltool.exe adiyla kopyaliyoruz. (Ayrintilar README "Bu ortamda derleme" bolumunde.)
$ndkBin = $null
$ndkCandidates = @(
    'C:\AndroidTools\android-ndk-r27c\toolchains\llvm\prebuilt\windows-x86_64\bin'
)
if ($env:SABLE_LLVM_BIN) { $ndkCandidates = @($env:SABLE_LLVM_BIN) + $ndkCandidates }
foreach ($candidate in $ndkCandidates) {
    if (Test-Path (Join-Path $candidate 'llvm-dlltool.exe')) {
        $ndkBin = $candidate
        break
    }
}
if (-not $ndkBin) {
    $found = Get-ChildItem 'C:\AndroidTools' -Recurse -Filter 'llvm-dlltool.exe' -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($found) { $ndkBin = $found.DirectoryName }
}

if (-not (Test-Path -LiteralPath $dlltool)) {
    if (-not $ndkBin) {
        throw "dlltool bulunamadi. SABLE_LLVM_BIN ortam degiskenini llvm-dlltool.exe iceren klasore ayarlayin."
    }
    New-Item -ItemType Directory -Force -Path $toolsBin | Out-Null
    Copy-Item -LiteralPath (Join-Path $ndkBin 'llvm-dlltool.exe') -Destination $dlltool -Force
}

if ($ndkBin) { $env:PATH = "$ndkBin;$env:PATH" }
$env:PATH = "$toolsBin;$env:PATH"

if (-not $CargoArgs -or $CargoArgs.Count -eq 0) {
    $CargoArgs = @('build', '--offline')
}
if ($DenyWarnings -and $CargoArgs.Count -gt 0 -and $CargoArgs[0] -eq 'clippy') {
    $CargoArgs = @($CargoArgs) + @('--', '-D', 'warnings')
}

# Bu makinede sistem temp klasoru (D:\Temp) bazi surecler icin erisilemez hale
# gelebildi; testlerin tempfile kullanimi icin calisma alani altinda bir temp sec.
$tmpDir = Join-Path $root 'target\tmp'
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
$env:TEMP = $tmpDir
$env:TMP = $tmpDir

Push-Location $root
try {
    & cargo @CargoArgs
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
