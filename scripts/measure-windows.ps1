param([Parameter(Mandatory=$true)][string]$Archive)
$ErrorActionPreference='Stop'
# Provide a local build produced by scripts/package.py. This starts five warm
# launches and one idle run, each using the same new portable workspace.
Add-Type -AssemblyName UIAutomationClient
if(!(Test-Path -LiteralPath $Archive -PathType Leaf)){throw 'Build or extract a trusted EaseShell release first'}
$null=New-Item -ItemType Directory -Force -Path (Join-Path $PSScriptRoot '..\.local')
$trial=Join-Path (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\.local')).Path ("metrics-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $trial | Out-Null
Expand-Archive -LiteralPath $Archive -DestinationPath $trial
Write-Output "Fresh workspace and results directory: $trial"
$binary=Join-Path $trial 'easeshell.exe'
$env:WEBVIEW2_USER_DATA_FOLDER=Join-Path $trial 'view-data'
$criterion=New-Object System.Windows.Automation.PropertyCondition ([System.Windows.Automation.AutomationElement]::NameProperty,'添加主机')
function Start-SampleApp {
    Start-Process -FilePath $binary -ArgumentList '--portable' -WindowStyle Hidden -WorkingDirectory $trial -PassThru
}
function Close-SampleApp($app) {
    if($app -and !$app.HasExited) {
        $null=$app.CloseMainWindow()
        if(!$app.WaitForExit(12000)){throw 'Sample process still running'}
    }
}
function Get-SampleStats([int]$rootId){
    $rows=@(Get-CimInstance -ClassName Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$rootId OR Name LIKE 'msedgewebview2%'" -Property IDProcess,CreatingProcessID,WorkingSetPrivate,PercentProcessorTime,Timestamp_Sys100NS)
    $processIds=@($rootId)
    do{
        $children=@($rows | Where-Object {($_.CreatingProcessID -in $processIds) -and ($_.IDProcess -notin $processIds)} | Select-Object -ExpandProperty IDProcess)
        $processIds+=$children
    }while($children.Count -gt 0)
    $selected=@($rows | Where-Object { $_.IDProcess -in $processIds })
    if($selected.Count -lt 3){throw "Expected WebView children. Saw $($selected.Count) processes."}
    $totals=@{}
    foreach($entry in $selected){$totals[[int]$entry.IDProcess]=[long]$entry.PercentProcessorTime}
    [pscustomobject]@{
        Time=[long]$selected[0].Timestamp_Sys100NS
        Bytes=($selected | Measure-Object -Property WorkingSetPrivate -Sum).Sum
        Processes=$selected.Count
        Counters=$totals
    }
}
$times=@()
for($i=0;$i -lt 5;$i++){
    $timer=[Diagnostics.Stopwatch]::StartNew()
    $app=Start-SampleApp
    try{
        $ready=$false
        while($timer.Elapsed.TotalSeconds -lt 25){
            $app.Refresh()
            if($app.HasExited){throw 'App exited at startup'}
            if($app.MainWindowHandle -ne 0){
                $main=[System.Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
                $add=$main.FindFirst([System.Windows.Automation.TreeScope]::Descendants,$criterion)
                if($add -and $add.Current.IsEnabled){
                    $ready=$true
                    break
                }
            }
            Start-Sleep -Milliseconds 25
        }
        if(!$ready){throw 'Could not find enabled Add host button'}
        $times+=$timer.ElapsedMilliseconds
        Write-Output "Launch $($i+1) ms=$($times[-1])"
    }finally{Close-SampleApp $app}
    Start-Sleep -Milliseconds 1600
}
Write-Output "Median launch with warm OS caches (ms)=$(($times|Sort-Object)[2])"
$app=Start-SampleApp
try{
    Start-Sleep -Seconds 4
    $app.Refresh()
    if ($app.HasExited -or !$app.MainWindowHandle){throw 'Idle sample failed to launch'}
    $initial=Get-SampleStats $app.Id
    Write-Output "Idle process tree initial count=$($initial.Processes)"
    Start-Sleep -Seconds 60
    $prev=Get-SampleStats $app.Id
    $start=$prev.Time
    $ticks=0L
    $samples=@($prev.Bytes)
    $counts=@($prev.Processes)
    $changes=0
    $watch=[Diagnostics.Stopwatch]::StartNew()
    for($i=1;$i -le 18;$i++) {
        $wait=[int]($i*10000-$watch.ElapsedMilliseconds)
        if($wait -gt 0){Start-Sleep -Milliseconds $wait}
        $app.Refresh()
        if($app.HasExited){throw "Benchmark process closed during idle sample $i (exit $($app.ExitCode))"}
        $next=Get-SampleStats $app.Id
        foreach($key in $next.Counters.Keys){
            if($prev.Counters.ContainsKey($key)){$ticks+=[math]::Max(0L,$next.Counters[$key]-$prev.Counters[$key])}else{$changes++}
        }
        $samples+=$next.Bytes
        $counts+=$next.Processes
        $prev=$next
    }
    $mean=($samples|Measure-Object -Average).Average
    $cpu=100*$ticks/($prev.Time-$start)/[Environment]::ProcessorCount
    $records=[ordered]@{WarmLaunchMS=$times; LogicalCPUs=[Environment]::ProcessorCount; Seconds=($prev.Time-$start)/10000000;PrivateWorkingSetBytes=$samples;MeanMB=[math]::Round($mean/1000000,2);MeanMiB=[math]::Round($mean/1MB,2);CPUPercent=[math]::Round($cpu,4);ProcessCount=$counts;NewProcesses=$changes}
    $records['ArchiveBytes']=(Get-Item -LiteralPath $Archive).Length
    $records['ArchiveSHA256']=(Get-FileHash -Algorithm SHA256 -LiteralPath $Archive).Hash.ToLowerInvariant()
    $records | ConvertTo-Json -Compress | Tee-Object -FilePath (Join-Path $trial 'results.json')
}finally{Close-SampleApp $app}
