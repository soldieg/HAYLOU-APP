param([Parameter(Mandatory=$true)][string]$SolarBin,[Parameter(Mandatory=$true)][string]$RS4PlusZip,[Parameter(Mandatory=$true)][string]$Destination)
$ErrorActionPreference='Stop'
$manifest=Get-Content -Raw -LiteralPath (Join-Path (Split-Path $PSScriptRoot) 'studio\evidence\universal_firmware_manifest.json')|ConvertFrom-Json
function Check-File($path,$model,$name){
 $r=@($manifest.files|Where-Object {$_.model -eq $model -and $_.file -eq $name})
 if($r.Count -ne 1 -or !(Test-Path -LiteralPath $path) -or (Get-Item -LiteralPath $path).Length -ne $r[0].bytes -or (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash -ne $r[0].sha256){throw "File does not match expected manifest: $model/$name"}
}
Check-File $SolarBin 'LS05' 'V001947.bin'
Check-File $RS4PlusZip 'LS11' 'V4.21.zip'
$dest=[IO.Path]::GetFullPath($Destination)
if(Test-Path -LiteralPath $dest){throw 'Destination must not already exist; do not overwrite existing firmware'}
$tmp=$dest+'.staging-'+[Guid]::NewGuid().ToString('N')
New-Item -ItemType Directory -Path (Join-Path $tmp 'LS05'),(Join-Path $tmp 'LS11')|Out-Null
try {
 Copy-Item -LiteralPath $SolarBin -Destination (Join-Path $tmp 'LS05\V001947.bin')
 Copy-Item -LiteralPath $RS4PlusZip -Destination (Join-Path $tmp 'LS11\V4.21.zip')
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 $zip=[IO.Compression.ZipFile]::OpenRead([IO.Path]::GetFullPath($RS4PlusZip))
 try{foreach($name in 'outcom_app.bin','outfont.bin','outres.bin','ctrl_packet.bin'){
  $entry=$zip.GetEntry($name)
  if(!$entry){throw "Missing $name"}
  $out=Join-Path $tmp "LS11\$name"
  [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$out,$false)
  Check-File $out 'LS11' $name
 }}finally{$zip.Dispose()}
 Move-Item -LiteralPath $tmp -Destination $dest
 Write-Host "Verified local firmware samples: $dest"
}finally{if(Test-Path -LiteralPath $tmp){Remove-Item -LiteralPath $tmp -Recurse -Force}}
