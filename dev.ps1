if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $env:PATH = "D:\rust\cargo\bin;$env:PATH"
}

$env:DEMO_MODE = "true"
cargo run -p tools -- seed-demo | Out-Null

$backend = Start-Process -FilePath "cargo" -ArgumentList "run", "-p", "server" -NoNewWindow -PassThru
$frontend = Start-Process -FilePath "cmd.exe" -ArgumentList "/c", "npm", "--prefix", "frontend", "run", "dev" -NoNewWindow -PassThru

Write-Host "Started backend (PID $($backend.Id)) and frontend (PID $($frontend.Id)). Press Ctrl+C to stop both."

try {
    Wait-Process -Id $backend.Id, $frontend.Id
} finally {
    if (-not $backend.HasExited) { Stop-Process -Id $backend.Id -Force -ErrorAction SilentlyContinue }
    if (-not $frontend.HasExited) { Stop-Process -Id $frontend.Id -Force -ErrorAction SilentlyContinue }
}
