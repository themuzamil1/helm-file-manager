# Makes dist\Helm-<version>-windows-x64.zip from a build in dist\Helm (run build-helm.ps1 first).
# Your own settings (dist\Helm\data) are never included.
param([string]$Version = '0.3.0-helm.1')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$build = Join-Path $root 'dist\Helm'
$name = "Helm-$Version-windows-x64"
$stage = Join-Path $root "dist\$name"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage | Out-Null
foreach ($f in 'helm.exe', 'helm.ico', 'atlas-search-service.exe', 'atlas-cloud-extension.exe',
               'atlas-icon-extension.exe', 'UnRAR.exe', 'LICENSE.txt', 'NOTICE', 'THIRD-PARTY-NOTICES.txt', 'portable') {
    Copy-Item (Join-Path $build $f) $stage
}
Copy-Item (Join-Path $root 'packaging\helm-release\*') $stage
Set-Content (Join-Path $stage 'VERSION.txt') $Version
$zip = "$stage.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Get-Item $zip | Select-Object Name, Length
