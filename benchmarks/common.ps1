function New-PlayerStartInfo($Executable, $Clip) {
    $start = [Diagnostics.ProcessStartInfo]::new($Executable)
    $start.UseShellExecute = $false
    $start.ArgumentList.Add($Clip)
    return $start
}

function Measure-PlayerUsage($Process, $Seconds) {
    $cpu = $Process.TotalProcessorTime
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $memory = 0
    for ($i = 0; $i -lt $Seconds; $i++) {
        Start-Sleep -Seconds 1
        $Process.Refresh()
        if ($Process.HasExited) { throw 'Player exited during measurement' }
        $memory += $Process.WorkingSet64
    }
    [pscustomobject]@{
        CpuMsPerSecond = ($Process.TotalProcessorTime - $cpu).TotalMilliseconds / $clock.Elapsed.TotalSeconds
        MeanWorkingSetMiB = $memory / $Seconds / 1MB
    }
}
