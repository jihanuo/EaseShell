# Only an isolated Windows CI runner may modify this test user's HKCU.
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows'){throw 'Disposable Windows runner required'}
$version=(Get-Content package.json -Raw|ConvertFrom-Json).version
$setup=(Resolve-Path "artifacts/EaseShell-v$version-windows-x64-Setup.exe").Path
$dir=Join-Path $env:RUNNER_TEMP ('Ease Test '+[guid]::NewGuid().ToString('N'))
$key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\EaseShell'
$profileDir=Join-Path $env:APPDATA 'dev.easeshell.client'
if((Test-Path $key) -or (Test-Path $profileDir)){throw 'Needs a clean profile'}
$desktop=Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'EaseShell.lnk'
$menu=Join-Path ([Environment]::GetFolderPath('Programs')) 'EaseShell.lnk'
$exe=Join-Path $dir 'easeshell.exe'
$un=Join-Path $dir 'Uninstall.exe'
function Run-Package($file,$params,[bool]$reject=$false){
    $p=Start-Process -FilePath $file -ArgumentList $params -PassThru -WindowStyle Hidden
    if(!$p.WaitForExit(150000)){throw "Timeout during $params"}
    Write-Host "Result $($p.ExitCode) for $params"
    if(($p.ExitCode -ne 0) -ne $reject){throw 'Unexpected installer result'}
}
function Check-PathEntry {
    return ([Environment]::GetEnvironmentVariable('Path','User') -split ';') -contains $dir
}
$archive=Join-Path $env:RUNNER_TEMP 'portable'
Expand-Archive "artifacts/EaseShell-v$version-windows-x64.zip" $archive
Run-Package $setup "/S /D=$archive" $true
Run-Package $setup "/S /ADDPATH /D=$dir"
foreach($path in @($desktop,$menu,$exe,$un,$key)){if(!(Test-Path -LiteralPath $path)){throw "Missing $path"}}
if((Get-ItemPropertyValue $key DisplayVersion) -ne $version -or !(Check-PathEntry)){throw 'Missing version or PATH'}
if((Get-FileHash $exe).Hash -ne (Get-FileHash (Join-Path $archive 'easeshell.exe')).Hash){throw 'Payload differs'}
Write-Host 'Initial install, version, shortcuts, PATH and payload verified'
New-Item -ItemType Directory -Path $profileDir | Out-Null
$db=Join-Path $profileDir 'workspace.sqlite3'
Set-Content -LiteralPath $db -Value 'fixture'
$hold=[IO.File]::OpenRead($exe)
try{Run-Package $setup '/S' $true}finally{$hold.Dispose()}
Set-Content -LiteralPath (Join-Path $dir 'keep.txt') -Value 'foreign'
Set-ItemProperty $key DisplayVersion '99.0.0'
Run-Package $setup '/S' $true
Set-ItemProperty $key DisplayVersion '0.2.0'
Run-Package $setup '/S'
if((Get-ItemPropertyValue $key DisplayVersion) -ne $version -or (Get-Content $db) -ne 'fixture'){throw 'Upgrade failed'}
Write-Host 'Busy file refused, in-place reinstall and settings retention passed'
Run-Package $un "/S _?=$dir"
if((Test-Path $key) -or (Test-Path $exe) -or (Test-Path $desktop) -or (Test-Path $menu) -or (Check-PathEntry)){throw 'Uninstall incomplete'}
if((Get-Content $db) -ne 'fixture' -or !(Test-Path (Join-Path $dir 'keep.txt'))){throw 'Unexpected cleanup'}
Write-Host 'Uninstall preserved workspace and foreign file, removed registry, PATH and shortcuts'
