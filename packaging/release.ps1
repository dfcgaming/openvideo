param([Parameter(Mandatory)][string]$MakeNSIS)
$ErrorActionPreference='Stop'
Set-Location "$PSScriptRoot/.."
$compiler=(Resolve-Path $MakeNSIS).Path
. ./build.ps1
cargo test --release --locked
if($LASTEXITCODE){throw 'Tests failed'}
& $compiler /V2 packaging/installer.nsi
if($LASTEXITCODE){throw 'NSIS failed'}
$zip='target/OpenVideo-0.3.0-x64.zip'
Compress-Archive -Path OpenVideo/openvideo.exe,LICENSE,README.md,THIRD-PARTY.txt -DestinationPath $zip -Force
Get-FileHash $zip,target/OpenVideo-0.3.0-x64-Setup.exe | ForEach-Object {
    "$($_.Hash.ToLowerInvariant())  $(Split-Path $_.Path -Leaf)"
} | Set-Content target/SHA256SUMS.txt -Encoding ascii
