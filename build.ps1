$ErrorActionPreference = "Stop"
$env:PATH = "C:\prs-target\tools;$env:PATH"
cargo xwin build --release
Copy-Item "C:\prs-target\x86_64-pc-windows-msvc\release\paint-rs.exe" "$PSScriptRoot\PaintRS.exe" -Force
Write-Host "OK: PaintRS.exe gerado."
