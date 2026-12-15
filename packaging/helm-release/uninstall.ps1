# Removes Helm for the current user. Keeps your Helm settings unless you say otherwise.
param([string]$AppName = 'Helm')
$dest = Join-Path $env:LOCALAPPDATA "Programs\$AppName"
$running = Get-Process helm -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq (Join-Path $dest 'helm.exe') }
if ($running) {
    $running | ForEach-Object { $_.CloseMainWindow() | Out-Null }
    Start-Sleep 3
    if (Get-Process helm -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq (Join-Path $dest 'helm.exe') }) {
        Write-Host 'Helm is still open. Close all Helm windows, then uninstall again.'
        Start-Sleep 8
        exit 1
    }
}
Get-Process atlas-search-service -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$dest\*" } | Stop-Process -Force
Start-Sleep 1
Get-ChildItem $dest -File -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
foreach ($link in @(
        (Join-Path ([Environment]::GetFolderPath('Programs')) "$AppName.lnk"),
        (Join-Path ([Environment]::GetFolderPath('Desktop')) "$AppName.lnk"))) {
    Remove-Item $link -ErrorAction SilentlyContinue
}
Remove-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$AppName" -Recurse -ErrorAction SilentlyContinue
Write-Host "Helm is removed. Your settings are still in $dest\data (delete that folder to remove them too)."
Start-Sleep 5
