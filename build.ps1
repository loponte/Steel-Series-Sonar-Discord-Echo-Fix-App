<#
.SYNOPSIS
  Builds the release executable and the Windows installer into .\dist.

.DESCRIPTION
  Requires the Rust toolchain (MSVC target) and, for the installer, Inno Setup 6
  (winget install JRSoftware.InnoSetup). Use -SkipInstaller to build only the exe.
#>
param([switch]$SkipInstaller)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches.Groups[1].Value
Write-Host "Sonar Discord Fix $version" -ForegroundColor Cyan

Write-Host "[1/3] cargo build --release"
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\SonarDiscordFix.exe dist\SonarDiscordFix.exe -Force

if ($SkipInstaller) { Write-Host "Done: dist\SonarDiscordFix.exe"; exit 0 }

Write-Host "[2/3] locating Inno Setup"
$candidates = @(
    $env:INNO_SETUP_DIR,
    "$env:LOCALAPPDATA\Programs\Inno Setup 6",
    "${env:ProgramFiles(x86)}\Inno Setup 6",
    "$env:ProgramFiles\Inno Setup 6"
) | Where-Object { $_ }
$iscc = $candidates | ForEach-Object { Join-Path $_ 'ISCC.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { $iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source }
if (-not $iscc) { throw "Inno Setup not found. Install it (winget install JRSoftware.InnoSetup) or set INNO_SETUP_DIR." }

Write-Host "[3/3] building the installer"
& $iscc "/DAppVersion=$version" installer\SonarDiscordFix.iss
if ($LASTEXITCODE -ne 0) { throw "ISCC failed" }

Write-Host "Done:" -ForegroundColor Green
Get-ChildItem dist | Select-Object Name, @{n = 'MB'; e = { [math]::Round($_.Length / 1MB, 2) } } | Format-Table -AutoSize
