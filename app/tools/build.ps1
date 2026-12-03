# Build Bojan Text even while a copy of it is running.
# Windows will not let cargo replace bojan_text.exe while it runs, but the running file can be renamed.
# Use from the app folder:  powershell -File tools/build.ps1
$ErrorActionPreference = "Stop"
$app = Split-Path -Parent $PSScriptRoot
Set-Location $app
$exe = Join-Path $app "target\debug\bojan_text.exe"
if (Test-Path $exe) {
    $running = Get-Process bojan_text -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
    if ($running) {
        $old = Join-Path $app "target\debug\bojan_text_old_running.exe"
        if (Test-Path $old) { Remove-Item $old -Force -ErrorAction SilentlyContinue }
        Rename-Item -LiteralPath $exe -NewName "bojan_text_old_running.exe"
        Write-Host "A running copy was found; it was renamed so the build can replace the file."
    }
}
# the linker settings must stay in .cargo/config.toml (see the comment there); check before a long build
$cfg = Get-Content (Join-Path $app ".cargo\config.toml") -Raw
if ($cfg -notmatch 'linker = "rust-lld"' -or $cfg -notmatch 'linker-flavor=ld.lld') {
    throw ".cargo/config.toml lost its linker lines: the program would crash at start-up."
}
cargo build
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host "Built: $exe"
