param([switch]$Offline)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$repo=Split-Path $root
$target=if($env:HAYLOU_BUILD_TARGET_DIR){$env:HAYLOU_BUILD_TARGET_DIR}else{Join-Path $repo 'target'}
$manifest=Join-Path $root 'studio\Cargo.toml'
$metadata=(& cargo metadata --offline --locked --no-deps --format-version 1 --manifest-path $manifest) | ConvertFrom-Json
if($LASTEXITCODE -ne 0){throw 'Cannot read the Studio version'}
$version=($metadata.packages | Where-Object name -eq 'haylou-studio-universal').version
$dist=Join-Path $repo "dist\Haylou-Studio-Universal-v$version"
$env:CARGO_TARGET_DIR=$target
$flags=@("--remap-path-prefix=$env:USERPROFILE=/user","--remap-path-prefix=$repo=/source","--remap-path-prefix=$target=/target")
$env:CARGO_ENCODED_RUSTFLAGS=$flags -join [char]31
$extra=@()
if($Offline){$extra+='--offline'}
function Invoke-Cargo($crate,$arguments){
 Push-Location (Join-Path $root $crate)
 try{& cargo @arguments @extra;if($LASTEXITCODE -ne 0){throw "Cargo failed: $crate $arguments"}}finally{Pop-Location}
}
Invoke-Cargo 'strict_reader_ble002_r03' @('test','--release','--locked')
Invoke-Cargo 'studio' @('test','--release','--locked')
Invoke-Cargo 'studio' @('build','--release','--locked')
New-Item -ItemType Directory -Force -Path $dist|Out-Null
Copy-Item -LiteralPath (Join-Path $target 'release\haylou-studio-universal.exe'),(Join-Path $repo 'README.md'),(Join-Path $repo 'LICENSE'),(Join-Path $repo 'SUPPORTED_DEVICES.md'),(Join-Path $repo 'supported-devices.json') -Destination $dist -Force
& (Join-Path $dist 'haylou-studio-universal.exe') --self-test
if($LASTEXITCODE -ne 0){throw 'Live self-test failed'}
Get-ChildItem -LiteralPath $dist -File -Filter '*.exe'|ForEach-Object {"$((Get-FileHash -Algorithm SHA256 -LiteralPath $_.FullName).Hash.ToLowerInvariant())  $($_.Name)"}|Set-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt') -Encoding ASCII
Write-Host "Release built and verified: $dist"
