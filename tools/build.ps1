# Windows x64 release build. Run with PowerShell 7 from any directory.
#Requires -Version 7.0
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    function Invoke-ProjectCargo {
        & cargo +stable-x86_64-pc-windows-msvc @args
        if ($LASTEXITCODE -ne 0) { throw "cargo $args failed ($LASTEXITCODE)" }
    }

    Invoke-ProjectCargo fmt --all '--' --check
    Invoke-ProjectCargo clippy --workspace --all-targets --release --locked '--' -D warnings
    Invoke-ProjectCargo test --workspace --release --locked
    Invoke-ProjectCargo rustc --release --locked -p remains-client --bin RemainsRust '--' -C target-feature=+crt-static

    $metadata = Invoke-ProjectCargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    $binary = Join-Path $metadata.target_directory 'release/RemainsRust.exe'
    $out = New-Item -ItemType Directory -Path 'dist' -Force
    $exe = Join-Path $out.FullName 'RemainsRust.exe'
    Copy-Item -LiteralPath $binary -Destination $exe
    $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  RemainsRust.exe`n" | Set-Content -NoNewline -LiteralPath (Join-Path $out.FullName 'SHA256SUMS.txt') -Encoding ascii
    Write-Host "Built $exe ($hash)"
} finally {
    Pop-Location
}
