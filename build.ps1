$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force target/mpv | Out-Null
if (!(Test-Path target/mpv/libmpv-2.dll)) {
    curl.exe -fLsS --retry 2 https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/mpv-dev-x86_64-20261210-git-afd386480c.7z -o target/mpv.7z
    if ((Get-FileHash target/mpv.7z).Hash -ne '9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5') { throw 'Checksum mismatch' }
    tar.exe -xf target/mpv.7z -C target/mpv
}
$env:Path = "$HOME\.cargo\bin;$env:Path"
$bin = "$(rustc --print sysroot)\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
if (Test-Path "$bin\dlltool.exe") {
    $env:Path = "$bin;$env:Path"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$bin\x86_64-w64-mingw32-gcc.exe"
}
cargo build --release
if ($LASTEXITCODE) { throw 'Build failed' }
Copy-Item target/mpv/libmpv-2.dll target/release -Force
New-Item -ItemType Directory -Force OpenVideo | Out-Null

Copy-Item README.md OpenVideo -Force
if (!(Test-Path OpenVideo/libmpv-2.dll) -or (Get-FileHash OpenVideo/libmpv-2.dll).Hash -ne (Get-FileHash target/mpv/libmpv-2.dll).Hash) {
    Copy-Item target/mpv/libmpv-2.dll OpenVideo -Force
}
Copy-Item target/release/openvideo.exe target/packaged.exe -Force
& "$PSScriptRoot/assets/embed-icon.ps1" target/packaged.exe
$dest = "$PSScriptRoot\OpenVideo\openvideo.exe"
if (Test-Path $dest) {
    [IO.File]::Replace("$PSScriptRoot\target\packaged.exe",$dest,"$PSScriptRoot\target\previous.exe")
} else {
    Move-Item target/packaged.exe $dest
}
