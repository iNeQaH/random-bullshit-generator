param(
    [switch]$Silent,
    [switch]$NoLaunch
)

$ErrorActionPreference = "Stop"

$AppName = "Random Bullshit Generator"
$ExeName = "random-bs-gen.exe"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\RandomBullshitGenerator"
$TargetExe = Join-Path $InstallDir $ExeName
$UninstScriptTarget = Join-Path $InstallDir "uninstall.ps1"
$RegKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\RandomBullshitGenerator"

# Locate source executable next to this script, in parent dir, or in target\release
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$Candidates = @(
    (Join-Path $ScriptDir $ExeName),
    (Join-Path $ScriptDir "..\target\release\$ExeName"),
    (Join-Path $ScriptDir "target\release\$ExeName")
)
$SourceExe = $Candidates | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not $SourceExe) {
    Write-Error "Could not find $ExeName. Build it first with: cargo build --release"
    exit 1
}

# Close running instance if any so the file is not locked
Get-Process -Name "random-bs-gen" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Path $SourceExe -Destination $TargetExe -Force

$SourceUninst = Join-Path $ScriptDir "uninstall.ps1"
if (Test-Path $SourceUninst) {
    Copy-Item -Path $SourceUninst -Destination $UninstScriptTarget -Force
}

# Create Start Menu & Desktop shortcuts
$WshShell = New-Object -ComObject WScript.Shell

$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$StartMenuLink = Join-Path $StartMenuDir "$AppName.lnk"
$Shortcut = $WshShell.CreateShortcut($StartMenuLink)
$Shortcut.TargetPath = $TargetExe
$Shortcut.WorkingDirectory = $InstallDir
$Shortcut.Description = $AppName
$Shortcut.IconLocation = "$TargetExe,0"
$Shortcut.Save()

$DesktopDir = [Environment]::GetFolderPath("Desktop")
$DesktopLink = Join-Path $DesktopDir "$AppName.lnk"
$DShortcut = $WshShell.CreateShortcut($DesktopLink)
$DShortcut.TargetPath = $TargetExe
$DShortcut.WorkingDirectory = $InstallDir
$DShortcut.Description = $AppName
$DShortcut.IconLocation = "$TargetExe,0"
$DShortcut.Save()

# Register in Windows Apps & Features (HKCU - no admin required)
$FileSizeKB = [math]::Round((Get-Item $TargetExe).Length / 1KB)
New-Item -Path $RegKey -Force | Out-Null
Set-ItemProperty -Path $RegKey -Name "DisplayName" -Value $AppName
Set-ItemProperty -Path $RegKey -Name "DisplayVersion" -Value "1.0.0"
Set-ItemProperty -Path $RegKey -Name "Publisher" -Value "Random Bullshit Generator"
Set-ItemProperty -Path $RegKey -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $RegKey -Name "DisplayIcon" -Value "$TargetExe,0"
Set-ItemProperty -Path $RegKey -Name "EstimatedSize" -Value $FileSizeKB -Type DWord
Set-ItemProperty -Path $RegKey -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $RegKey -Name "NoRepair" -Value 1 -Type DWord
Set-ItemProperty -Path $RegKey -Name "UninstallString" -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$UninstScriptTarget`""

Write-Host ""
Write-Host "Installed $AppName successfully!" -ForegroundColor Green
Write-Host "Location:   $TargetExe"
Write-Host "Shortcuts:  Desktop & Start Menu"
Write-Host "Uninstall:  Windows Settings > Apps (or Uninstall.bat)"
Write-Host ""

if (-not $NoLaunch -and -not $Silent) {
    $ans = Read-Host "Launch $AppName now? (Y/n)"
    if ($ans -eq "" -or $ans -match "^[Yy]") {
        Start-Process -FilePath $TargetExe -WorkingDirectory $InstallDir
    }
} elseif (-not $NoLaunch) {
    Start-Process -FilePath $TargetExe -WorkingDirectory $InstallDir
}
