# Installs Helm for the current Windows user. No admin rights needed.
# Copies Helm to %LOCALAPPDATA%\Programs\Helm, adds Start menu and desktop
# shortcuts and a Settings > Apps entry with an uninstaller, then opens Helm.
param([string]$AppName = 'Helm')   # another name only for testing
$ErrorActionPreference = 'Stop'
$src = $PSScriptRoot
$dest = Join-Path $env:LOCALAPPDATA "Programs\$AppName"
$version = (Get-Content (Join-Path $src 'VERSION.txt') -ErrorAction SilentlyContinue | Select-Object -First 1)
if (-not $version) { $version = '0.3.0' }

Write-Host "Installing Helm $version to $dest"
$running = Get-Process helm -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq (Join-Path $dest 'helm.exe') }
if ($running) {
    Write-Host 'Helm is open. Close every Helm window, then run Install Helm again.' -ForegroundColor Yellow
    Read-Host 'Press Enter to exit'
    exit 1
}
Get-Process atlas-search-service -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -like "$dest\*" } | Stop-Process -Force

New-Item -ItemType Directory -Force $dest | Out-Null
$files = 'helm.exe', 'helm.ico', 'atlas-search-service.exe', 'atlas-cloud-extension.exe',
         'atlas-icon-extension.exe', 'UnRAR.exe', 'LICENSE.txt', 'NOTICE', 'THIRD-PARTY-NOTICES.txt',
         'portable', 'uninstall.ps1', 'VERSION.txt'
foreach ($f in $files) {
    $from = Join-Path $src $f
    if (Test-Path $from) { Copy-Item $from (Join-Path $dest $f) -Force }
}
# Files from a downloaded zip carry a "came from the internet" mark; clear it
# so Windows does not warn every time Helm starts.
Get-ChildItem $dest -File | Unblock-File

$shell = New-Object -ComObject WScript.Shell
foreach ($link in @(
        (Join-Path ([Environment]::GetFolderPath('Programs')) "$AppName.lnk"),
        (Join-Path ([Environment]::GetFolderPath('Desktop')) "$AppName.lnk"))) {
    $s = $shell.CreateShortcut($link)
    $s.TargetPath = Join-Path $dest 'helm.exe'
    $s.WorkingDirectory = $dest
    $s.IconLocation = (Join-Path $dest 'helm.ico') + ',0'
    $s.Description = 'Helm file manager'
    $s.Save()
}

$key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppName"
New-Item $key -Force | Out-Null
$size = (Get-ChildItem $dest -File | Measure-Object Length -Sum).Sum
$values = @{
    DisplayName     = $AppName
    DisplayVersion  = $version
    Publisher       = 'Helm (community fork of Atlas File Manager)'
    DisplayIcon     = Join-Path $dest 'helm.ico'
    InstallLocation = $dest
    URLInfoAbout    = 'https://github.com/themuzamil1/helm-file-manager'
    UninstallString = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$dest\uninstall.ps1`" -AppName `"$AppName`""
}
foreach ($n in $values.Keys) { New-ItemProperty $key -Name $n -Value $values[$n] -PropertyType String -Force | Out-Null }
foreach ($n in 'NoModify', 'NoRepair') { New-ItemProperty $key -Name $n -Value 1 -PropertyType DWord -Force | Out-Null }
New-ItemProperty $key -Name EstimatedSize -Value ([int]($size / 1KB)) -PropertyType DWord -Force | Out-Null

Write-Host 'Done. Helm is in the Start menu and on the desktop.' -ForegroundColor Green
Start-Process (Join-Path $dest 'helm.exe')
Start-Sleep 2
