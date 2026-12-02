param([switch]$Offline)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$repo = Split-Path $root
$target = Join-Path $repo 'target'
$dist = Join-Path $repo 'dist\Haylou-Studio-Universal'
$env:CARGO_TARGET_DIR = $target
$flags = @("--remap-path-prefix=$env:USERPROFILE=/user", "--remap-path-prefix=$repo=/source")
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
$extra = @()
if ($Offline) { $extra += '--offline' }
function Invoke-Cargo($crate, $arguments) {
    Push-Location (Join-Path $root $crate)
    try {
        & cargo @arguments @extra
        if ($LASTEXITCODE -ne 0) { throw "Cargo failed: $crate $arguments" }
    } finally { Pop-Location }
}
Invoke-Cargo 'strict_reader_ble002_r03' @('build','--release','--locked')
$reader = Join-Path $target 'release\ls16-strict-reader.exe'
$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $reader).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path $root 'studio\src\reader_hash.txt'),$hash,[Text.UTF8Encoding]::new($false))
Invoke-Cargo 'strict_reader_ble002_r03' @('test','--release','--locked')
Invoke-Cargo 'studio' @('test','--release','--locked')
Invoke-Cargo 'studio' @('build','--release','--locked')
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item -LiteralPath $reader,(Join-Path $target 'release\haylou-studio-universal.exe'),(Join-Path $repo 'README.md'),(Join-Path $repo 'LICENSE') -Destination $dist -Force
New-Item -ItemType Directory -Force -Path (Join-Path $dist 'scripts'),(Join-Path $dist 'studio\evidence') | Out-Null
Copy-Item -LiteralPath (Join-Path $root 'scripts\import-firmware.ps1') -Destination (Join-Path $dist 'scripts') -Force
Copy-Item -LiteralPath (Join-Path $root 'studio\evidence\universal_firmware_manifest.json') -Destination (Join-Path $dist 'studio\evidence') -Force
& (Join-Path $dist 'haylou-studio-universal.exe') --root $dist --self-test
if ($LASTEXITCODE -ne 0) { throw 'Public self-test failed' }
Get-ChildItem -LiteralPath $dist -File -Filter '*.exe' | ForEach-Object { "$((Get-FileHash -Algorithm SHA256 -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $($_.Name)" } | Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Encoding ASCII
Write-Host "Release built and verified: $dist"
