param(
    [switch]$Dev,
    [switch]$Rebuild
)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $ProjectRoot

$LocalPythonBin = Join-Path $env:LOCALAPPDATA "Python\bin"
$ExtraPaths = @()
if (Test-Path $LocalPythonBin) { $ExtraPaths += $LocalPythonBin }
$ExtraPaths += "$env:USERPROFILE\.cargo\bin"
$ExtraPaths += "C:\msys64\mingw64\bin"
$env:PATH = ($ExtraPaths -join ";") + ";" + $env:PATH

if ($Dev) {
    Write-Host "[Tauri Dev] Menjalankan Vite + Rust Desktop App..." -ForegroundColor Cyan
    & npx tauri dev
    exit $LASTEXITCODE
}

$ReleaseExe = Join-Path $ProjectRoot "src-tauri\target\x86_64-pc-windows-gnu\release\sistem-laporan-otomatis.exe"
if ($Rebuild -or (-not (Test-Path $ReleaseExe))) {
    Write-Host "[Tauri Build] Membangun aplikasi desktop native (.exe)..." -ForegroundColor Yellow
    & npx tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Build Tauri gagal." -ForegroundColor Red
        pause
        exit 1
    }
}

Write-Host "[Tauri] Membuka Sistem Laporan Praktikum UAD (Desktop App)..." -ForegroundColor Green
Start-Process -FilePath $ReleaseExe -WorkingDirectory $ProjectRoot
