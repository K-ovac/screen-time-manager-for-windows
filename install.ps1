# Screen Time Manager - Install Script
# Run as Administrator for best results

param(
    [string]$ExePath = "",
    # Windows account of the child. The app starts only for this account and
    # exits immediately for any other one (e.g. the parent's).
    # Leave empty for the old behaviour (current user, no restriction).
    [string]$ChildUser = $null
)

$ErrorActionPreference = "Stop"
$TaskName = "ScreenTimeManager"
$Description = "Screen Time Manager - Manages daily computer time limits"

Write-Host "Screen Time Manager - Installation" -ForegroundColor Cyan
Write-Host "===================================" -ForegroundColor Cyan
Write-Host ""

# Find the executable
if ($ExePath -eq "") {
    # Try to find it in common locations
    $scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    $possiblePaths = @(
        (Join-Path $scriptDir "screen-time-manager.exe"),
        (Join-Path $scriptDir "target\release\screen-time-manager.exe"),
        (Join-Path $scriptDir "target\debug\screen-time-manager.exe")
    )

    foreach ($path in $possiblePaths) {
        if (Test-Path $path) {
            $ExePath = $path
            break
        }
    }
}

if ($ExePath -eq "" -or -not (Test-Path $ExePath)) {
    Write-Host "ERROR: Could not find screen-time-manager.exe" -ForegroundColor Red
    Write-Host ""
    Write-Host "Usage: .\install.ps1 -ExePath 'C:\path\to\screen-time-manager.exe'" -ForegroundColor Yellow
    Write-Host ""
    exit 1
}

$ExePath = (Resolve-Path $ExePath).Path
Write-Host "Found executable: $ExePath" -ForegroundColor Green
Write-Host ""

# Which Windows account should be limited?
if ($null -eq $ChildUser) {
    $ChildUser = Read-Host "Windows account name of the child (Enter = $env:USERNAME, no restriction)"
}
$ChildUser = $ChildUser.Trim()
$ConfigDir  = Join-Path $env:ProgramData "ScreenTimeManager"
$ConfigFile = Join-Path $ConfigDir "allowed_user.txt"

# Check if task already exists
$existingTask = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
if ($existingTask) {
    Write-Host "Existing installation found. Removing..." -ForegroundColor Yellow
    Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
}

# Create the scheduled task
Write-Host "Creating scheduled task..." -ForegroundColor White

$action = New-ScheduledTaskAction -Execute $ExePath
if ($ChildUser -ne "") {
    $TaskUser = $ChildUser
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $TaskUser
    # Machine-wide file read by the app (see src/user_check.rs); written without BOM
    New-Item -ItemType Directory -Force -Path $ConfigDir | Out-Null
    [System.IO.File]::WriteAllText($ConfigFile, $ChildUser, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "Restricted to Windows account: $ChildUser" -ForegroundColor Green
} else {
    $TaskUser = $env:USERNAME
    $trigger = New-ScheduledTaskTrigger -AtLogOn
    Remove-Item -Path $ConfigFile -Force -ErrorAction SilentlyContinue
}
$principal = New-ScheduledTaskPrincipal -UserId $TaskUser -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -StartWhenAvailable `
    -ExecutionTimeLimit (New-TimeSpan -Days 0) `
    -RestartCount 3 `
    -RestartInterval (New-TimeSpan -Minutes 1)

$task = New-ScheduledTask -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Description $Description

Register-ScheduledTask -TaskName $TaskName -InputObject $task | Out-Null

Write-Host ""
Write-Host "Installation complete!" -ForegroundColor Green
Write-Host ""
Write-Host "Screen Time Manager will now start automatically when you log in." -ForegroundColor White
Write-Host ""

# Ask if user wants to start it now
$response = Read-Host "Do you want to start Screen Time Manager now? (Y/n)"
if ($response -eq "" -or $response -match "^[Yy]") {
    Write-Host "Starting Screen Time Manager..." -ForegroundColor White
    Start-ScheduledTask -TaskName $TaskName
    Write-Host "Started!" -ForegroundColor Green
}

Write-Host ""
Write-Host "To uninstall, run: .\uninstall.ps1" -ForegroundColor Cyan
Write-Host ""
