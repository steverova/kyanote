# Build Kyanote on Windows natively.
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $Root

cargo build --release
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item target/release/note-app.exe dist/Kyanote.exe -Force
Write-Host "Built dist/Kyanote.exe"
