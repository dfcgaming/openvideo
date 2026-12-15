param([ValidateRange(1,30)][int]$Rounds=6,[string]$Executable)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
if(!$Executable){$Executable="$root/OpenVideo/openvideo.exe"}
$exe=(Resolve-Path $Executable).Path
$clip=(Resolve-Path "$root/target/OpenVideo-Benchmark.mp4").Path
. "$PSScriptRoot/activation.ps1"
function Measure-Startup($name,$round){
    if(Get-Process -Name 'Microsoft.Media.Player','openvideo' -ErrorAction SilentlyContinue){throw 'Close both players before benchmarking'}
    $watch=[Diagnostics.Stopwatch]::StartNew()
    if($name -eq 'OpenVideo'){
        $start=[Diagnostics.ProcessStartInfo]::new($exe)
        $start.UseShellExecute=$false
        $start.ArgumentList.Add($clip)
        $start.Environment['OPENVIDEO_BENCHMARK']='1'
        $p=[Diagnostics.Process]::Start($start)
    }else{
        $p=Get-Process -Id ([MediaActivation]::Open($clip))
    }
    try{
        while($watch.ElapsedMilliseconds -lt 12000){
            $p.Refresh()
            if($p.HasExited){throw "$name exited before its window appeared"}
            if($p.MainWindowHandle -ne 0){
                $windowMs=$watch.ElapsedMilliseconds
                Write-Host "$round $name window=$windowMs"
                return [pscustomobject]@{Round=$round;Player=$name;WindowMs=$windowMs}
            }
            Start-Sleep -Milliseconds 10
        }
        throw "$name startup timed out"
    }finally{
        Start-Sleep -Milliseconds 1800
        for($i=0;$i -lt 3 -and !$p.HasExited;$i++){
            $p.Refresh()
            [void]$p.CloseMainWindow()
            if($p.WaitForExit(2000)){break}
        }
        if(!$p.HasExited){throw "$name failed to close"}
        Start-Sleep -Milliseconds 750
    }
}
$rows=foreach($round in 0..$Rounds){
    $order=@('OpenVideo','Media Player')
    if($round%2 -eq 0){[array]::Reverse($order)}
    foreach($name in $order){
        $run=Measure-Startup $name $round
        if($round -gt 0){$run}
    }
}
$rows | Export-Csv "$root/target/startup.csv" -NoTypeInformation
