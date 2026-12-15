param(
    [string]$Ffmpeg = "ffmpeg",
    [int]$Rounds = 3,
    [int]$Seconds = 10
)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$exe = (Resolve-Path OpenVideo/openvideo.exe).Path
$clip = "$PWD\target\OpenVideo-Benchmark.mp4"
if ($Seconds -gt 30 -or $Seconds -lt 1) {throw 'Use 1 to 30 seconds'}
if (Get-Process -Name 'Microsoft.Media.Player','openvideo' -ErrorAction SilentlyContinue) {throw 'Close both players before benchmarking.'}
& $Ffmpeg -loglevel error -y -f lavfi -i testsrc2=size=1920x1080:rate=30 -f lavfi -i anullsrc=r=48000:cl=stereo -t 45 -c:v libx264 -preset veryfast -crf 20 -pix_fmt yuv420p -c:a aac $clip
if ($LASTEXITCODE) {throw 'Fixture generation failed'}
if (!('MediaActivation' -as [type])) {
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class MediaActivation {
 [ComImport, Guid("2E941141-7F97-4756-BA1D-9DECDE894A3D"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface IManager {
    void ActivateApplication();
    void ActivateForFile([MarshalAs(UnmanagedType.LPWStr)]string app, IntPtr files, [MarshalAs(UnmanagedType.LPWStr)]string verb, out uint pid);
 }
 [DllImport("shell32.dll",CharSet=CharSet.Unicode,PreserveSig=false)]
 static extern void SHCreateItemFromParsingName(string path, IntPtr ctx, ref Guid iid, out IntPtr item);
 [DllImport("shell32.dll",PreserveSig=false)]
 static extern void SHCreateShellItemArrayFromShellItem(IntPtr item, ref Guid iid, out IntPtr items);
 public static uint Open(string path) {
    var manager=(IManager)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("45BA127D-10A8-46EA-8AB7-56EA9078943C")));
    Guid single=new Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), array=new Guid("B63EA76D-1F85-456F-A19C-48159EFA858B");
    IntPtr item=IntPtr.Zero,items=IntPtr.Zero;
    try {
      SHCreateItemFromParsingName(path,IntPtr.Zero,ref single,out item);
      SHCreateShellItemArrayFromShellItem(item,ref array,out items);
      uint pid;
      manager.ActivateForFile("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic",items,"open",out pid);
      return pid;
    } finally {
      if(items!=IntPtr.Zero) Marshal.Release(items);
      if(item!=IntPtr.Zero) Marshal.Release(item);
      Marshal.ReleaseComObject(manager);
    }
 }
}
"@
}
function Measure-PlayerRun($name,$round) {
    if($name -eq 'OpenVideo'){
        $p=Start-Process $exe -ArgumentList ('"'+$clip+'"') -PassThru
    } else {
        $p=Get-Process -Id ([MediaActivation]::Open($clip))
    }
    try {
        Start-Sleep -Seconds 5
        $p.Refresh()
        if (!$p.MainWindowHandle -or !$p.Responding) {throw "$name did not open"}
        Write-Host "$name round $round $($p.ProcessName) $($p.MainWindowTitle)"
        $cpu=$p.TotalProcessorTime
        $clock=[Diagnostics.Stopwatch]::StartNew()
        $memory=0
        for ($i=0;$i -lt $Seconds;$i++){
            Start-Sleep -Seconds 1
            $p.Refresh()
            if($p.HasExited){throw "$name exited early"}
            $memory+=$p.WorkingSet64
        }
        $used=($p.TotalProcessorTime-$cpu).TotalMilliseconds
        [pscustomobject]@{Round=$round;Player=$name;CpuMsPerSecond=[math]::Round($used/$clock.Elapsed.TotalSeconds,2);MeanWorkingSetMiB=[math]::Round($memory/$Seconds/1MB,1)}
    } finally {
        if(!$p.HasExited){
            [void]$p.CloseMainWindow()
            if(!$p.WaitForExit(5000)){throw "Close the test window for $name before retrying."}
        }
    }
}
$rows=foreach($round in 1..$Rounds){
    $order=@('OpenVideo','Media Player')
    if($round%2 -eq 0){[array]::Reverse($order)}
    foreach($name in $order){Measure-PlayerRun $name $round}
}
$rows | Export-Csv target/playback.csv -NoTypeInformation
$rows | Format-Table
