param([int]$Rounds=3,[int]$Seconds=4)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$exe=Join-Path $root 'OpenVideo/openvideo.exe'
$clip=Join-Path $root 'target/OpenVideo-Benchmark.mp4'
if(!(Test-Path $clip)){throw 'Generate the video with benchmarks/playback.ps1 first.'}
if($Seconds -lt 1 -or $Seconds -gt 30 -or $Rounds -lt 1){throw 'Use 1–30 seconds and at least one round.'}
function Measure-DecodeMode($round,$api,$mode){
    $stats=Join-Path $root "target/gpu-$([guid]::NewGuid()).txt"
    $start=[Diagnostics.ProcessStartInfo]::new($exe)
    $start.UseShellExecute=$false
    $start.ArgumentList.Add($clip)
    $start.Environment['OPENVIDEO_STATS']=$stats
    $start.Environment['OPENVIDEO_BENCH_SECONDS']=[string]$Seconds
    $start.Environment['OPENVIDEO_RENDERER']=$api
    $start.Environment['OPENVIDEO_DECODE']=$mode
    $p=[Diagnostics.Process]::Start($start)
    try{
        Start-Sleep 4
        $p.Refresh()
        if($p.MainWindowTitle -notlike 'OpenVideo-Benchmark.mp4*'){throw 'Media failed to load'}
        $cpu=$p.TotalProcessorTime
        $clock=[Diagnostics.Stopwatch]::StartNew()
        $memory=0
        for($i=0;$i -lt $Seconds;$i++){
            Start-Sleep 1
            $p.Refresh()
            $memory+=$p.WorkingSet64
        }
        $used=($p.TotalProcessorTime-$cpu).TotalMilliseconds/$clock.Elapsed.TotalSeconds
    }finally{
        if(!$p.WaitForExit(9000)){throw "Timed benchmark window did not exit"}
    }
    $data=ConvertFrom-StringData (Get-Content $stats -Raw)
    if([double]$data['time-pos'] -lt $Seconds){throw 'Playback did not advance as expected'}
    [pscustomobject]@{
        Round=$round;Preference=$api;Mode=$mode;Decoder=$data['hwdec-current']
        Texture=$data['video-params/pixelformat'];ZeroCopyOption=$data['d3d11va-zero-copy']
        CpuMsPerSecond=[math]::Round($used,2).ToString('F2',[cultureinfo]::InvariantCulture)
        MeanWorkingSetMiB=($memory/$Seconds/1MB).ToString('F1',[cultureinfo]::InvariantCulture)
        RendererDrops=$data['frame-drop-count'];DecoderDrops=$data['decoder-frame-drop-count']
    }
}
$modes=@('auto auto','d3d11 direct','vulkan auto','d3d11 cpu')
$rows=foreach($round in 1..$Rounds){
    for($i=0;$i -lt 4;$i++){
        $api,$mode=$modes[($round-1+$i)%4].Split(' ')
        $row=Measure-DecodeMode $round $api $mode
        Write-Host "$round $api $mode $($row.Decoder) $($row.CpuMsPerSecond) $($row.MeanWorkingSetMiB)"
        $row
    }
}
$rows | Export-Csv (Join-Path $root 'target/gpu.csv') -NoTypeInformation
