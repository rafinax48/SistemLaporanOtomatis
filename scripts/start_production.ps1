param(
    [switch]$ForceRebuild
)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $ProjectRoot

function Test-PortOpen {
    param([int]$Port = 3000)
    $client = New-Object System.Net.Sockets.TcpClient
    try {
        $iar = $client.BeginConnect("127.0.0.1", $Port, $null, $null)
        $wait = $iar.AsyncWaitHandle.WaitOne(250, $false)
        if ($wait -and $client.Connected) {
            $client.EndConnect($iar)
            return $true
        }
        return $false
    } catch {
        return $false
    } finally {
        $client.Close()
    }
}

Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host "  Sistem Laporan Otomatis - Mode Produksi Ringan     " -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host ""

if ((Test-PortOpen -Port 3000) -and (-not $ForceRebuild)) {
    Write-Host "[INFO] Server sudah berjalan di http://localhost:3000" -ForegroundColor Green
    Write-Host "[INFO] Membuka browser..." -ForegroundColor Cyan
    Start-Process "http://localhost:3000"
    exit 0
}

if ($ForceRebuild -and (Test-PortOpen -Port 3000)) {
    Write-Host "[PERINGATAN] Port 3000 masih dipakai oleh server lama." -ForegroundColor Yellow
    Write-Host "Silakan tutup jendela server lama terlebih dahulu sebelum rebuild." -ForegroundColor Yellow
    pause
    exit 1
}

$BuildIdPath = Join-Path $ProjectRoot ".next\BUILD_ID"
if ($ForceRebuild -or (-not (Test-Path $BuildIdPath))) {
    Write-Host "[1/2] Membangun bundle produksi (npm run build)..." -ForegroundColor Yellow
    & npm run build
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Build produksi gagal. Periksa log di atas." -ForegroundColor Red
        pause
        exit 1
    }
    Write-Host "[OK] Build produksi selesai." -ForegroundColor Green
} else {
    Write-Host "[1/2] Build produksi sudah siap (.next ditemukan)." -ForegroundColor Green
}

Write-Host "[2/2] Menyalakan server mode ringan (npm run start)..." -ForegroundColor Yellow
Write-Host "      Tutup jendela ini atau tekan Ctrl+C untuk mematikan server." -ForegroundColor DarkGray
Write-Host ""

# Buka browser otomatis begitu port 3000 siap
$openBrowserScript = {
    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 500
        $tcp = New-Object System.Net.Sockets.TcpClient
        try {
            $iar = $tcp.BeginConnect("127.0.0.1", 3000, $null, $null)
            if ($iar.AsyncWaitHandle.WaitOne(200, $false) -and $tcp.Connected) {
                $tcp.EndConnect($iar)
                Start-Process "http://localhost:3000"
                break
            }
        } catch {
        } finally {
            $tcp.Close()
        }
    }
}
Start-Job -ScriptBlock $openBrowserScript | Out-Null

& npm run start
