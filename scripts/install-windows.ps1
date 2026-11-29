param(
    [string]$BinaryPath = "$PSScriptRoot\..\target\release\syspulse.exe",
    [string]$ListenAddr = "127.0.0.1:9108"
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $BinaryPath)) {
    Write-Error "Binary not found at $BinaryPath. Run 'cargo build --release' first."
}

$destDir = "$env:ProgramFiles\syspulse"
New-Item -ItemType Directory -Force -Path $destDir | Out-Null
Copy-Item -Force $BinaryPath "$destDir\syspulse.exe"
Write-Host "Installed syspulse.exe to $destDir. Run: & '$destDir\syspulse.exe' --serve $ListenAddr"
