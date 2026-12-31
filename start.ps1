<#
.SYNOPSIS
  One-command local launcher for MoneyFlow (PostgreSQL check + Rust Actix + Vite).
.EXAMPLE
  .\start.ps1
  .\start.ps1 -Open
  .\start.ps1 -CheckOnly
#>
param(
    [switch]$Open,
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Stop'
$RootDir = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $RootDir

if (Test-Path 'D:\rust\cargo\bin') {
    if ($env:PATH -notlike '*D:\rust\cargo\bin*') {
        $env:PATH = "D:\rust\cargo\bin;$env:PATH"
    }
}

Write-Host '[MoneyFlow] Checking toolchain & services...' -ForegroundColor Cyan

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'cargo not found in PATH (expected D:\rust\cargo\bin\cargo.exe).'
}
if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    throw 'npm not found in PATH.'
}

# Fast TCP check for PostgreSQL on 127.0.0.1:5432
$pgOk = $false
$tcp = $null
try {
    $tcp = New-Object System.Net.Sockets.TcpClient
    $iar = $tcp.BeginConnect('127.0.0.1', 5432, $null, $null)
    if ($iar.AsyncWaitHandle.WaitOne(500, $false) -and $tcp.Connected) {
        $pgOk = $true
    }
} catch {
    $pgOk = $false
} finally {
    if ($tcp) { $tcp.Dispose() }
}

if (-not $pgOk) {
    Write-Warning 'PostgreSQL (127.0.0.1:5432) is not reachable. Start PostgreSQL service before logging in.'
} else {
    Write-Host '[MoneyFlow] PostgreSQL 127.0.0.1:5432: OK' -ForegroundColor Green
}

if (-not (Test-Path (Join-Path $RootDir 'frontend\node_modules'))) {
    Write-Host '[MoneyFlow] Installing frontend dependencies...' -ForegroundColor Yellow
    Push-Location (Join-Path $RootDir 'frontend')
    try {
        npm install
        if ($LASTEXITCODE -ne 0) { throw 'npm install failed' }
    } finally {
        Pop-Location
    }
}

if ($CheckOnly) {
    Write-Host '[MoneyFlow] Preflight check complete.' -ForegroundColor Green
    exit 0
}

# Clear any locked accounting.exe from a previous interrupted run
Get-Process -Name 'accounting' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

Write-Host '[MoneyFlow] Starting Actix backend (127.0.0.1:8080) & Vite frontend (http://127.0.0.1:5173)...' -ForegroundColor Cyan
$be = Start-Process -FilePath 'cargo' -ArgumentList 'run' -WorkingDirectory $RootDir -PassThru -NoNewWindow

$openJob = $null
if ($Open) {
    $openJob = Start-Job -ScriptBlock {
        for ($i = 0; $i -lt 120; $i++) {
            Start-Sleep -Milliseconds 500
            try {
                $beReady = (Invoke-WebRequest -Uri 'http://127.0.0.1:8080/health' -UseBasicParsing -TimeoutSec 1).StatusCode -eq 200
                $feReady = (Invoke-WebRequest -Uri 'http://127.0.0.1:5173/src/main.tsx' -UseBasicParsing -TimeoutSec 1).StatusCode -eq 200
                if ($beReady -and $feReady) {
                    Start-Process 'http://127.0.0.1:5173/'
                    break
                }
            } catch {}
        }
    }
}

Push-Location (Join-Path $RootDir 'frontend')
try {
    npx vite
} finally {
    $ErrorActionPreference = 'Continue'
    Pop-Location
    if ($openJob) {
        Stop-Job -Job $openJob -ErrorAction SilentlyContinue
        Remove-Job -Job $openJob -Force -ErrorAction SilentlyContinue
    }
    if ($be -and -not $be.HasExited) {
        taskkill /F /T /PID $be.Id 2>$null | Out-Null
    }
}
