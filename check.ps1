# Usage:  .\check.ps1          full gate (before commit/push)
#         .\check.ps1 -Quick   inner loop: fmt, clippy, unit tests
# Run from the repo root.
param([switch]$Quick)

$env:PATH = "D:\rust\cargo\bin;$env:PATH"
$root  = (Get-Location).Path
$total = [Diagnostics.Stopwatch]::StartNew()

function Step([string]$Name, [scriptblock]$Cmd) {
    $sw = [Diagnostics.Stopwatch]::StartNew()
    & $Cmd
    if ($LASTEXITCODE -ne 0) { Write-Host "FAILED: $Name" -ForegroundColor Red; exit $LASTEXITCODE }
    Write-Host ("== {0}: {1:n1}s" -f $Name, $sw.Elapsed.TotalSeconds) -ForegroundColor Cyan
}

$frontend = $null
try {
    # Frontend runs in the background while Rust builds
    if (-not $Quick) {
        $frontend = Start-Job -ScriptBlock {
            Set-Location (Join-Path $using:root "frontend")
            $sw = [Diagnostics.Stopwatch]::StartNew()
            npm test 2>&1 | ForEach-Object { "$_" }
            if ($LASTEXITCODE -ne 0) { throw "npm test failed" }
            npm run build 2>&1 | ForEach-Object { "$_" }
            if ($LASTEXITCODE -ne 0) { throw "npm run build failed" }
            "== frontend: {0:n1}s" -f $sw.Elapsed.TotalSeconds
        }
    }

    Step "fmt"    { cargo fmt --all }
    Step "clippy" { cargo clippy --all-targets -- -D warnings }

    if ($Quick) {
        Step "unit tests" { cargo test --lib --bins }
    } else {
        Step "tests" { cargo test }
        Step "assets hub (PostgreSQL)" { cargo test --test assets_hub_integration -- --ignored --nocapture }

        $frontend | Wait-Job | Out-Null
        $frontend | Receive-Job -ErrorAction Continue
        if ($frontend.State -eq "Failed") { Write-Host "FAILED: frontend" -ForegroundColor Red; exit 1 }

        Step "codegraph" { codegraph sync }
    }
} finally {
    if ($frontend) { Remove-Job $frontend -Force }
}

Write-Host ("== total: {0:n1}s" -f $total.Elapsed.TotalSeconds) -ForegroundColor Green
