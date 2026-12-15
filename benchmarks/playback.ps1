param(
    [string]$Ffmpeg = "ffmpeg",
    [int]$Rounds = 3,
    [int]$Seconds = 10,
    [switch]$CompareClassic,
    [switch]$ReuseClip
)
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$exe = (Resolve-Path OpenVideo/openvideo.exe).Path
$clip = "$PWD\target\OpenVideo-Benchmark.mp4"
if ($Seconds -gt 30 -or $Seconds -lt 1) {throw 'Use 1 to 30 seconds'}
if (Get-Process -Name 'Microsoft.Media.Player','openvideo' -ErrorAction SilentlyContinue) {throw 'Close both players before benchmarking.'}
if(!$ReuseClip -or !(Test-Path $clip)){
& $Ffmpeg -loglevel error -y -f lavfi -i testsrc2=size=1920x1080:rate=30 -f lavfi -i anullsrc=r=48000:cl=stereo -t 45 -c:v libx264 -preset veryfast -crf 20 -pix_fmt yuv420p -c:a aac $clip
if ($LASTEXITCODE) {throw 'Fixture generation failed'}
}
. "$PSScriptRoot/activation.ps1"
function Measure-PlayerRun($name,$round) {
    if($name -ne 'Media Player'){
        $start=[Diagnostics.ProcessStartInfo]::new($exe)
        $start.UseShellExecute=$false
        $start.ArgumentList.Add($clip)
        $start.Environment['OPENVIDEO_BENCHMARK']='1'
        $start.Environment['OPENVIDEO_RENDERER']=if($name -eq 'OpenVideo Classic'){'classic'}else{'auto'}
        $start.Environment['OPENVIDEO_DECODE']='auto'
        $p=[Diagnostics.Process]::Start($start)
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
            for($i=0;$i -lt 3 -and !$p.HasExited;$i++){
                $p.Refresh()
                [void]$p.CloseMainWindow()
                if($p.WaitForExit(1800)){break}
            }
            if(!$p.WaitForExit(1500)){throw "Close the test window for $name before retrying."}
        }
    }
}
$rows=foreach($round in 1..$Rounds){
    $order=@('OpenVideo','Media Player')
    if($round%2 -eq 0){[array]::Reverse($order)}
    if($CompareClassic){
        $players=@('OpenVideo','Media Player','OpenVideo Classic')
        $order=foreach($i in 0..2){$players[($i+$round-1)%3]}
    }
    foreach($name in $order){Measure-PlayerRun $name $round}
}
$rows | Export-Csv target/playback.csv -NoTypeInformation
$rows | Format-Table
