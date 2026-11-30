<#
.SYNOPSIS
  Build the Speccraft installer for Windows.

.DESCRIPTION
  Added by the Speccraft fork; not part of the original WordCraft.

  Makes, in dist\speccraft (in the repository folder):
    Speccraft-<version>-setup.msi       installer: for the current user, no administrator rights,
                                        Start menu and desktop shortcuts, .speccraft files open
                                        in Speccraft. Running a newer one updates Speccraft.
    Speccraft-<version>-portable.zip    Speccraft.exe on its own, to run without installing.

  The version is the one in packaging\speccraft\VERSION (e.g. 0.1) followed by the number of
  commits in the repository, so every `git pull` gives a higher version and the new installer
  replaces the old one.

  The program is built with the C runtime linked in (+crt-static), so other computers don't need
  the Visual C++ redistributable. The first build takes a while (it builds everything once for
  that setting); later ones are quicker.

  Needs: Rust (the MSVC toolchain you already build Speccraft with), git, and the .NET SDK 8 or
  later for WiX. If WiX isn't installed, the script installs WiX 5 and its two extensions as a
  .NET tool for your account. The installer is not signed: Windows SmartScreen may say it is from
  an unknown publisher (More info > Run anyway).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File packaging\speccraft\windows\build-installer.ps1
  powershell -ExecutionPolicy Bypass -File packaging\speccraft\windows\build-installer.ps1 -SkipBuild
#>
param(
  [switch] $SkipBuild
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$WixVersion = '5.0.2'
$Target = 'x86_64-pc-windows-msvc'

function Invoke-Native([string] $What, [scriptblock] $Block) {
  Write-Host "==> $What" -ForegroundColor Cyan
  & $Block
  if ($LASTEXITCODE -ne 0) { throw "$What failed (exit code $LASTEXITCODE)" }
}

function Test-Command([string] $Name) { return [bool] (Get-Command $Name -ErrorAction SilentlyContinue) }

# ---- tools ---------------------------------------------------------------------------------------
foreach ($tool in 'cargo', 'git') {
  if (-not (Test-Command $tool)) { throw "$tool was not found. Install it (Rust from https://rustup.rs, Git from https://git-scm.com) and try again." }
}
if (-not (Test-Command 'wix')) {
  if (-not (Test-Command 'dotnet')) {
    throw "WiX needs the .NET SDK. Install it with:  winget install Microsoft.DotNet.SDK.8   then open a new PowerShell window and run this script again."
  }
  Invoke-Native "installing WiX $WixVersion (a .NET tool for your account)" { dotnet tool install --global wix --version $WixVersion }
  $tools = Join-Path $env:USERPROFILE '.dotnet\tools'
  if ($env:PATH -notlike "*$tools*") { $env:PATH = "$env:PATH;$tools" }
}
$extensions = (wix extension list -g 2>$null) -join "`n"
foreach ($ext in 'WixToolset.UI.wixext', 'WixToolset.Util.wixext') {
  if ($extensions -notmatch [regex]::Escape($ext)) {
    Invoke-Native "adding the WiX extension $ext" { wix extension add -g "$ext/$WixVersion" }
  }
}

# ---- version -------------------------------------------------------------------------------------
$Base = (Get-Content (Join-Path $PSScriptRoot '..\VERSION') -Raw).Trim()
if ($Base -notmatch '^\d+\.\d+$') { throw "packaging\speccraft\VERSION must be like 0.1, not '$Base'" }
$Count = [int] (git -C $Root rev-list --count HEAD)
if ($LASTEXITCODE -ne 0) { throw 'git could not count the commits (is this the Speccraft repository?)' }
$Version = "$Base.$([Math]::Min($Count, 65535))"
$Sha = (git -C $Root rev-parse --short HEAD)
Write-Host "Speccraft $Version ($Sha)" -ForegroundColor Green

# ---- build ---------------------------------------------------------------------------------------
$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $Root 'target' }
if (-not $SkipBuild) {
  $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
  if (-not $env:WORDCRAFT_BUILD_SHA) { $env:WORDCRAFT_BUILD_SHA = (git -C $Root rev-parse HEAD) }
  if (-not $env:WORDCRAFT_BUILD_DATE) { $env:WORDCRAFT_BUILD_DATE = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd') }
  Push-Location $Root
  try {
    Invoke-Native 'rustup target add (once)' { rustup target add $Target }
    Invoke-Native 'cargo build --release (this takes a while the first time)' { cargo build --release -p wordcraft --target $Target }
  } finally { Pop-Location }
}
$Exe = Join-Path $TargetDir "$Target\release\wordcraft.exe"
if (-not (Test-Path $Exe)) { throw "$Exe is missing: run without -SkipBuild" }

# ---- stage ---------------------------------------------------------------------------------------
$Stage = Join-Path $TargetDir 'speccraft-installer'
Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
$Bin = Join-Path $Stage 'bin'
$Notices = Join-Path $Stage 'notices'
New-Item -ItemType Directory -Force -Path $Bin, $Notices | Out-Null
Copy-Item $Exe (Join-Path $Bin 'Speccraft.exe')
foreach ($f in 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE', 'ATTRIBUTION.md') {
  $p = Join-Path $Root $f
  if (Test-Path $p) { Copy-Item $p $Notices }
}

# The licence page: Speccraft's note, then the MIT and Apache texts it is under (as WordCraft is).
function ConvertTo-RtfText([string] $Text) {
  $sb = [System.Text.StringBuilder]::new()
  foreach ($ch in $Text.ToCharArray()) {
    $c = [int] $ch
    if ($c -eq 0x5C -or $c -eq 0x7B -or $c -eq 0x7D) { [void] $sb.Append('\').Append($ch) }
    elseif ($c -gt 127) { [void] $sb.Append("\u$(if ($c -gt 32767) { $c - 65536 } else { $c })?") }
    else { [void] $sb.Append($ch) }
  }
  return $sb.ToString()
}
$paras = [System.Collections.Generic.List[string]]::new()
$paras.Add('\b Speccraft\b0')
$paras.Add((ConvertTo-RtfText 'Speccraft is a specification writer built on WordCraft, an open-source word processor. Like WordCraft it is under the MIT License or the Apache License, Version 2.0, at your option; both texts follow. Third-party material keeps its own open licences, listed in NOTICE and ATTRIBUTION.md in the installation folder.'))
foreach ($file in 'LICENSE-MIT', 'LICENSE-APACHE') {
  $path = Join-Path $Root $file
  if (-not (Test-Path $path)) { continue }
  $title = $true
  foreach ($para in ((Get-Content -Raw $path) -split '\r?\n\s*\r?\n')) {
    $joined = (($para -split '\r?\n') | ForEach-Object { $_.Trim() } | Where-Object { $_ }) -join ' '
    if (-not $joined) { continue }
    $paras.Add($(if ($title) { "\b $(ConvertTo-RtfText $joined)\b0" } else { ConvertTo-RtfText $joined }))
    $title = $false
  }
}
$LicenseRtf = Join-Path $Stage 'license.rtf'
$rtf = '{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fswiss\fcharset0 Tahoma;}}\viewkind4\uc1\pard\sa120\f0\fs16 ' + ($paras -join "\par`r`n") + "\par`r`n}`r`n"
[System.IO.File]::WriteAllText($LicenseRtf, $rtf, [System.Text.Encoding]::ASCII)

# ---- installer -----------------------------------------------------------------------------------
$Dist = Join-Path $Root 'dist\speccraft'
New-Item -ItemType Directory -Force -Path $Dist | Out-Null
$Msi = Join-Path $Dist "Speccraft-$Version-setup.msi"
Invoke-Native 'wix build' {
  wix build (Join-Path $PSScriptRoot 'speccraft.wxs') -arch x64 `
    -ext WixToolset.UI.wixext -ext WixToolset.Util.wixext `
    -d "Version=$Version" -d "BinDir=$Bin" -d "NoticesDir=$Notices" -d "LicenseRtf=$LicenseRtf" `
    -d "IconPath=$(Join-Path $Root 'assets\app-icon\speccraft.ico')" `
    -o $Msi
}
Remove-Item -Force -ErrorAction SilentlyContinue ([IO.Path]::ChangeExtension($Msi, '.wixpdb'))

# ---- portable zip --------------------------------------------------------------------------------
$Portable = Join-Path $Stage "Speccraft-$Version-portable"
New-Item -ItemType Directory -Force -Path $Portable | Out-Null
Copy-Item (Join-Path $Bin 'Speccraft.exe') $Portable
Copy-Item (Join-Path $Notices '*') $Portable
$Zip = Join-Path $Dist "Speccraft-$Version-portable.zip"
Remove-Item -Force $Zip -ErrorAction SilentlyContinue
Compress-Archive -Path $Portable -DestinationPath $Zip

Write-Host ''
Write-Host 'Done:' -ForegroundColor Green
Get-Item $Msi, $Zip | Format-Table Name, @{ n = 'Size (MB)'; e = { [Math]::Round($_.Length / 1MB, 1) } } -AutoSize
Write-Host "Double-click $Msi to install or update Speccraft."
