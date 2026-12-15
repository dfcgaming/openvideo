param(
    [string]$Ffmpeg = "ffmpeg",
    [int]$Rounds = 3,
    [int]$Seconds = 10,
    [switch]$CompareClassic,
    [switch]$CompareNative,
    [switch]$ReuseClip
)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/common.ps1"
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
        $start = New-PlayerStartInfo $exe $clip
        $start.Environment['OPENVIDEO_BENCHMARK']='1'
        $start.Environment['OPENVIDEO_RENDERER']=if($name -eq 'OpenVideo Classic'){'classic'}else{'auto'}
        $start.Environment['OPENVIDEO_ENGINE']=if($name -eq 'OpenVideo Windows'){'windows'}else{'mpv'}
        $start.Environment['OPENVIDEO_DECODE']='auto'
        $p=[Diagnostics.Process]::Start($start)
    } else {
        $p=Get-Process -Id ([MediaActivation]::Open($clip))
    }
    try {
        Start-Sleep -Seconds 5
        $p.Refresh()
        if (!$p.MainWindowHandle -or !$p.Responding) {throw "$name did not open"}
        if($name -eq 'OpenVideo Windows' -and $p.MainWindowTitle -notlike '*OpenVideo · Windows'){throw 'Native playback unavailable'}
        Write-Host "$name round $round $($p.ProcessName) $($p.MainWindowTitle)"
        $usage = Measure-PlayerUsage $p $Seconds
        [pscustomobject]@{
            Round = $round
            Player = $name
            CpuMsPerSecond = [math]::Round($usage.CpuMsPerSecond, 2)
            MeanWorkingSetMiB = [math]::Round($usage.MeanWorkingSetMiB, 1)
        }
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
    if($CompareClassic -or $CompareNative){
        $players=@('OpenVideo','Media Player','OpenVideo Classic')
        if($CompareNative){$players[2]='OpenVideo Windows';if($CompareClassic){$players+='OpenVideo Classic'}}
        $order=foreach($i in 0..($players.Count-1)){$players[($i+$round-1)%$players.Count]}
    }
    foreach($name in $order){Measure-PlayerRun $name $round}
}
$rows | Export-Csv target/playback.csv -NoTypeInformation
$rows | Format-Table
