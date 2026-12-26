$ErrorActionPreference = "Stop"
$repo = Resolve-Path "$PSScriptRoot\..\.."
$out = Join-Path $repo "dist\idlebot-live"
Set-Location $repo
cargo build --release -p idlecore-client --bin idlecore-client
New-Item -ItemType Directory -Force -Path $out | Out-Null
Copy-Item "target\release\idlecore-client.exe" (Join-Path $out "idlebot-live.exe") -Force
if (Test-Path (Join-Path $out "assets")) { Remove-Item (Join-Path $out "assets") -Recurse -Force }
Copy-Item "crates\idlecore-client\assets" (Join-Path $out "assets") -Recurse
Set-Location (Join-Path $repo "live")
bun install
bun build --compile --minify bridge.ts --outfile (Join-Path $out "idlebot-live-bridge.exe")
Write-Host "Pronto: $out (abra idlebot-live.exe)"
