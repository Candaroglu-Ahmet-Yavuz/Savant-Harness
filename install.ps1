# Savant-Harness installer for Windows (no admin rights required).
#
# One line:
#   irm https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/main/install.ps1 | iex
# Keep this file plain ASCII without a byte order mark: a mark breaks the line above.
#
# To read it first, or to pin a version (download, inspect, then run):
#   Invoke-WebRequest -Uri "https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/<tag-or-commit>/install.ps1" -OutFile install.ps1 -UseBasicParsing
#   Get-Content install.ps1
#   .\install.ps1 -DryRun
#   .\install.ps1
#
# Optional environment variables:
#   $env:SAVANT_DRY_RUN = "1"
#   $env:SAVANT_CLI_ONLY = "1"
#   $env:SAVANT_VERSION = "v0.1.0"
#
# Downloads ALL required prebuilt assets from GitHub Releases and verifies SHA-256
# against SHA256SUMS.txt BEFORE installing or modifying your user PATH.
# Note: SHA256SUMS.txt checks transfer integrity, not cryptographic publisher signing.
param(
    [switch]$Help,
    [switch]$DryRun,
    [switch]$CliOnly,
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"

if ($args -contains "--help" -or $args -contains "-h") { $Help = $true }
if ($args -contains "--dry-run") { $DryRun = $true }
if ($args -contains "--cli-only") { $CliOnly = $true }
if (-not $DryRun -and $env:SAVANT_DRY_RUN -eq "1") { $DryRun = $true }
if (-not $CliOnly -and $env:SAVANT_CLI_ONLY -eq "1") { $CliOnly = $true }
if ([string]::IsNullOrWhiteSpace($Version)) {
    if (-not [string]::IsNullOrWhiteSpace($env:SAVANT_VERSION)) {
        $Version = $env:SAVANT_VERSION.Trim()
    } else {
        $Version = "latest"
    }
}

if ($Help) {
    @"
Usage: install.ps1 [-CliOnly] [-DryRun] [-Version <tag>] [-Help]

  -CliOnly          install only the subq command line tool
  -DryRun           print what would be done without downloading or writing files
  -Version <tag>    release tag to download (default: latest)
  -Help             show this help text

Environment overrides:
  SAVANT_DRY_RUN=1, SAVANT_CLI_ONLY=1, SAVANT_VERSION=<tag>

Installs under %LOCALAPPDATA%\Programs\Savant-Harness without administrator rights.
Verifies SHA-256 checksums for ALL assets before making any change to your system.
"@ | Write-Host
    return
}

$repoUrl = "https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness"
$baseUrl = if ($Version -eq "latest") {
    "$repoUrl/releases/latest/download"
} else {
    "$repoUrl/releases/download/$Version"
}

$installDir = Join-Path $env:LOCALAPPDATA "Programs\Savant-Harness"
$cliAsset = "subq-windows-x64.exe"
$setupAsset = "Savant-Harness-windows-x64-setup.exe"
$targetCli = Join-Path $installDir "subq.exe"

Write-Host "Detected Windows (x64)"
Write-Host "  Release base: $baseUrl"
Write-Host "  Verify:       $baseUrl/SHA256SUMS.txt (SHA-256; transfer integrity only, unsigned)"
Write-Host "  CLI target:   $targetCli <- $cliAsset"
if (-not $CliOnly) {
    Write-Host "  App setup:    $setupAsset (per-user installer, no admin)"
}

if ($DryRun) {
    Write-Host "Dry run complete; no files were downloaded or modified."
    return
}

function Verify-Sha256 {
    param(
        [string]$SumsPath,
        [string]$FilePath,
        [string]$AssetName
    )
    $expected = $null
    foreach ($line in Get-Content -LiteralPath $SumsPath) {
        if ($line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$') {
            $hash = $matches[1].ToLowerInvariant()
            $name = $matches[2].Trim()
            if ($name -eq $AssetName) {
                $expected = $hash
                break
            }
        }
    }
    if (-not $expected) {
        throw "$AssetName not listed in SHA256SUMS.txt; refusing to install."
    }
    $actual = (Get-FileHash -LiteralPath $FilePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($expected -ne $actual) {
        throw "SHA-256 mismatch for $AssetName (expected $expected, got $actual)."
    }
    Write-Host "  SHA-256 OK: $AssetName"
}

$tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("savant-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null

$cliBackup = $null
$installedCli = $false

try {
    # Phase 1: Download and verify ALL assets before making any system changes.
    $sumsFile = Join-Path $tmpDir "SHA256SUMS.txt"
    Write-Host "==> Downloading SHA256SUMS.txt"
    Invoke-WebRequest -Uri "$baseUrl/SHA256SUMS.txt" -OutFile $sumsFile -UseBasicParsing

    $cliTemp = Join-Path $tmpDir $cliAsset
    Write-Host "==> Downloading $cliAsset"
    Invoke-WebRequest -Uri "$baseUrl/$cliAsset" -OutFile $cliTemp -UseBasicParsing
    Verify-Sha256 -SumsPath $sumsFile -FilePath $cliTemp -AssetName $cliAsset

    $setupTemp = $null
    if (-not $CliOnly) {
        $setupTemp = Join-Path $tmpDir $setupAsset
        Write-Host "==> Downloading $setupAsset"
        Invoke-WebRequest -Uri "$baseUrl/$setupAsset" -OutFile $setupTemp -UseBasicParsing
        Verify-Sha256 -SumsPath $sumsFile -FilePath $setupTemp -AssetName $setupAsset
    }

    # Phase 2: Run desktop setup first and verify its exit code before installing CLI/PATH.
    if (-not $CliOnly) {
        Write-Host "==> Launching installer (unsigned binary: if SmartScreen appears, click 'More info' -> 'Run anyway')"
        $proc = Start-Process -FilePath $setupTemp -Wait -PassThru
        if ($null -eq $proc -or $proc.ExitCode -ne 0) {
            $code = if ($null -ne $proc) { $proc.ExitCode } else { -1 }
            throw "Desktop installer did not complete successfully (exit code $code); aborting before CLI/PATH changes."
        }
    }

    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
    if (Test-Path -LiteralPath $targetCli) {
        $stamp = Get-Date -Format "yyyyMMdd-HHmmss"
        $cliBackup = "$targetCli.bak-$stamp"
        Copy-Item -LiteralPath $targetCli -Destination $cliBackup -Force
    }
    Copy-Item -LiteralPath $cliTemp -Destination $targetCli -Force
    $installedCli = $true

    # Add install folder to the current user's PATH if missing (no admin required).
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $parts = if ($userPath) { $userPath -split ";" | Where-Object { $_ -ne "" } } else { @() }
    if ($parts -notcontains $installDir) {
        $newPath = (@($parts) + $installDir) -join ";"
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        Write-Host "Added $installDir to your user PATH (restart your terminal to pick it up)."
    }

    Write-Host ""
    Write-Host "Done. Installed subq to $targetCli."
    Write-Host "Note: Builds are currently unsigned; the Python sandbox is Linux-only."
    Write-Host "Next: open a new terminal, run 'subq connect' to store your SubQ API key in Windows Credential Manager, then 'subq'."
} catch {
    if (-not $installedCli -and $cliBackup -and (Test-Path -LiteralPath $cliBackup)) {
        Copy-Item -LiteralPath $cliBackup -Destination $targetCli -Force -ErrorAction SilentlyContinue
    }
    throw
} finally {
    if (Test-Path -LiteralPath $tmpDir) {
        Remove-Item -LiteralPath $tmpDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
