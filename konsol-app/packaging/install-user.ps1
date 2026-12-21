# User-local Windows installer for Savant-Harness (no admin rights required).
param(
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"

$projectDir = Split-Path -Parent $PSScriptRoot
$binary = Join-Path $projectDir "src-tauri\target\release\savant-harness.exe"
$installDir = Join-Path $env:LOCALAPPDATA "Programs\Savant-Harness"
$targetExe = Join-Path $installDir "savant-harness.exe"
$startMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$shortcutPath = Join-Path $startMenuDir "Savant-Harness.lnk"

Write-Host "Binary:   $binary -> $targetExe"
Write-Host "Shortcut: $shortcutPath"

if ($DryRun) {
    exit 0
}

if (-not (Test-Path -LiteralPath $binary)) {
    throw "Release binary not found at $binary. Build it first."
}

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
New-Item -ItemType Directory -Force -Path $startMenuDir | Out-Null

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
if (Test-Path -LiteralPath $targetExe) {
    Copy-Item -LiteralPath $targetExe -Destination "$targetExe.bak-$stamp" -Force
}

Copy-Item -LiteralPath $binary -Destination $targetExe -Force

$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($shortcutPath)
$shortcut.TargetPath = $targetExe
$shortcut.WorkingDirectory = $installDir
$shortcut.Description = "Savant-Harness"
$shortcut.Save()

Write-Host "Savant-Harness installed to $installDir."
