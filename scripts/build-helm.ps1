# Builds Helm on Windows and puts a ready-to-run portable copy in dist\Helm.
# Usage: powershell -ExecutionPolicy Bypass -File scripts\build-helm.ps1 [-Edition free|full] [-OutDir <folder>]
# Needs: Rust (rustup), Visual Studio C++ Build Tools with the Windows SDK, and LLVM (libclang).
param(
    [ValidateSet('free', 'full')] [string]$Edition = 'free',
    [string]$OutDir
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
if (-not $OutDir) { $OutDir = Join-Path $root 'dist\Helm' }

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Rust is missing. Install it from https://rustup.rs' }

# bindgen (used by winfsp-sys) needs libclang.dll.
if (-not $env:LIBCLANG_PATH) {
    $llvm = Join-Path $env:ProgramFiles 'LLVM\bin'
    if (-not (Test-Path "$llvm\libclang.dll")) {
        throw 'libclang.dll is missing. Run "winget install LLVM.LLVM", or set LIBCLANG_PATH to the folder that has it.'
    }
    $env:LIBCLANG_PATH = $llvm
}

$rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName | Select-Object -Last 1
if (-not $rc) { throw 'rc.exe is missing. Add the Windows SDK in the Visual Studio Installer.' }

# Rewrite build-machine paths (they hold the Windows user name) in the compiled
# programs to neutral ones. Encoded flags allow spaces in paths.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
$sep = [char]0x1f
$env:CARGO_ENCODED_RUSTFLAGS = @(
    "--remap-path-prefix=$cargoHome=~/.cargo",
    "--remap-path-prefix=$rustupHome=~/.rustup",
    "--remap-path-prefix=$root=helm"
) -join $sep

Push-Location $root
try {
    # Helm icon and product name -> helm.res, linked into the exe by scripts\winfsp-build.rs.
    Push-Location packaging\icons
    & $rc.FullName /nologo /fo helm.res helm.rc
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { throw "rc.exe failed ($code)" }

    $cargoArgs = 'build', '--release', '--locked', '-p', 'atlas', '-p', 'atlas-search-service', '-p', 'atlas-cloud-extension', '-p', 'atlas-icon-extension'
    if ($Edition -eq 'free') { $cargoArgs += '--features', 'free' }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }

    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    New-Item -ItemType Directory -Force $OutDir | Out-Null
    Copy-Item "$target\release\atlas.exe" "$OutDir\helm.exe" -Force
    foreach ($exe in 'atlas-search-service.exe', 'atlas-cloud-extension.exe', 'atlas-icon-extension.exe') {
        Copy-Item "$target\release\$exe" $OutDir -Force
    }
    Copy-Item 'packaging\icons\helm.ico', 'crates\atlas-core\vendor\unrar-bin\UnRAR.exe', 'legal\THIRD-PARTY-NOTICES.txt', 'NOTICE' $OutDir -Force
    Copy-Item 'LICENSE' "$OutDir\LICENSE.txt" -Force
    # Portable mode: settings stay in dist\Helm\data, away from an installed Atlas.
    Set-Content "$OutDir\portable" 'Portable mode marker: settings stay in .\data'
}
finally { Pop-Location }
Write-Host "Done: $OutDir\helm.exe"
