param(
    [switch]$Silent
)

$ErrorActionPreference = "SilentlyContinue"

$AppName = "Random Bullshit Generator"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\RandomBullshitGenerator"
$RegKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\RandomBullshitGenerator"
$RunKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"

# Stop running app
Get-Process -Name "random-bs-gen" -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300

# Remove shortcuts
$StartMenuLink = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$AppName.lnk"
$DesktopLink = Join-Path ([Environment]::GetFolderPath("Desktop")) "$AppName.lnk"
Remove-Item -Path $StartMenuLink -Force
Remove-Item -Path $DesktopLink -Force

# Remove registry entries
Remove-Item -Path $RegKey -Recurse -Force
Remove-ItemProperty -Path $RunKey -Name "RandomBullshitGenerator"

# Remove install directory (schedule cleanup if running uninstall.ps1 from inside it)
if (Test-Path $InstallDir) {
    $SelfDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    if ($SelfDir -eq $InstallDir) {
        Start-Process -FilePath "cmd.exe" -ArgumentList "/c timeout /t 2 /nobreak >nul & rmdir /s /q `"$InstallDir`"" -WindowStyle Hidden
    } else {
        Remove-Item -Path $InstallDir -Recurse -Force
    }
}

Write-Host "Uninstalled $AppName." -ForegroundColor Yellow
if (-not $Silent) {
    Start-Sleep -Seconds 2
}
