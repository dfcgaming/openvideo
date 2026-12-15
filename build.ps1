$ErrorActionPreference = 'Stop'
$env:Path = "$HOME\.cargo\bin;$env:Path"
$bin = "$(rustc --print sysroot)\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
if (Test-Path "$bin\dlltool.exe") {
    $env:Path = "$bin;$env:Path"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$bin\x86_64-w64-mingw32-gcc.exe"
}
cargo build --release --locked
if ($LASTEXITCODE) { throw 'Build failed' }
New-Item -ItemType Directory -Force OpenVideo | Out-Null
Copy-Item README.md,LICENSE,THIRD-PARTY.txt OpenVideo -Force
Copy-Item target/release/openvideo.exe target/packaged.exe -Force
& "$PSScriptRoot/assets/embed-icon.ps1" target/packaged.exe
$dest = "$PSScriptRoot\OpenVideo\openvideo.exe"
if (Test-Path $dest) {
    [IO.File]::Replace("$PSScriptRoot\target\packaged.exe",$dest,"$PSScriptRoot\target\previous.exe")
} else {
    Move-Item target/packaged.exe $dest
}
