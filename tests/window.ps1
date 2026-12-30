param([string]$Archive='')
$ErrorActionPreference='Stop'
$MonitorSmoke=$env:EASE_MONITOR_SMOKE -eq '1'
if($MonitorSmoke -and !$Archive){throw 'Use an isolated portable archive'}
Add-Type -AssemblyName UIAutomationClient
if(!$env:EASE_TMP){throw 'Run this test through tests/loopback.py'}
$env:EASE_TEST_DATA=Join-Path $env:EASE_TMP 'profile'
$binary=Join-Path $PWD 'artifacts\windows-x64\easeshell.exe'
$exchange=$env:EASE_WINDOW_EXCHANGE -eq '1'
if($exchange) {
 if($env:GITHUB_ACTIONS -ne 'true' -or $env:EASE_DISPOSABLE_DESKTOP -ne '1' -or $Archive){throw 'Requires an isolated CI desktop'}
 Add-Type -AssemblyName System.Windows.Forms
 $binary=Join-Path $PWD 'target\debug\easeshell.exe'
 $env:WEBVIEW2_USER_DATA_FOLDER=Join-Path $env:EASE_TMP 'edge-profile'
 $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--force-renderer-accessibility'
}
if($Archive) {
 $extract=Join-Path $env:EASE_TMP 'release test'
 Expand-Archive -LiteralPath $Archive -DestinationPath $extract
 $binary=Join-Path $extract 'easeshell.exe'
 $env:EASE_TEST_DATA=Join-Path $extract 'EaseShellData'
}
function Start-EaseTestApp {
 $opts=@{FilePath=$binary;WindowStyle='Hidden';PassThru=$true}
 if($exchange){
   $opts.WorkingDirectory=Split-Path -Parent $binary
   $opts.RedirectStandardError=Join-Path $env:EASE_TMP 'app.log'
 }
 if($Archive){$opts.ArgumentList='--portable'}
 Start-Process @opts
}
function Wait-EaseTestWindow($process) {
 for($i=0;$i -lt 150;$i++){
   $process.Refresh()
   if($process.HasExited){throw 'EaseShell quit during startup'}
   if($process.MainWindowHandle -ne 0){
     Start-Sleep -Seconds 2
     if($exchange){
       Write-Output "Test app window $($process.MainWindowTitle)" | Out-Host
       $process.Refresh()
       if($process.MainWindowHandle -eq 0){continue}
     }
     return [System.Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
   }
   Start-Sleep -Milliseconds 150
 }
 throw 'No application window appeared'
}
# Fixture documents belong to the isolated loopback server only.
$sample=Join-Path $env:EASE_TMP 'remote'
New-Item -ItemType Directory -Path "$sample\config","$sample\releases","$sample\scripts" | Out-Null
Set-Content "$sample\deploy.yaml" 'environment: development'
Set-Content "$sample\metrics.csv" 'time,latency'
Set-Content "$sample\README.md" 'Development workspace'
$app=Start-EaseTestApp
function Get-Elements { $root.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition) }
function Find-Element($name,$kind) {
 # Wait through the SSH probe before the password prompt becomes available.
 $attempts=if($name -in @('连接','信任并连接')){72}else{24}
 for($i=0;$i -lt $attempts;$i++) {
 $one=Get-Elements | Where-Object { $_.Current.Name -eq $name -and $_.Current.ControlType.ProgrammaticName -eq "ControlType.$kind" } | Select-Object -First 1
 if($one){return $one}
 Start-Sleep -Milliseconds 250
 }
 Get-Elements | Where-Object {$_.Current.ControlType.ProgrammaticName -in @("ControlType.Button","ControlType.Edit","ControlType.TabItem","ControlType.MenuItem","ControlType.Spinner")} | ForEach-Object {Write-Host $_.Current.ControlType.ProgrammaticName $_.Current.Name}
 throw "No $kind $name"
}
function Invoke-Button($name){$button=Find-Element $name 'Button'; $button.SetFocus(); Start-Sleep -Milliseconds 180; $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke();Start-Sleep -Milliseconds 750}
function Set-InputField($name,$value){(Find-Element $name 'Edit').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue($value);Start-Sleep -Milliseconds 500}
function Open-EaseSettings($name) {
 $trigger=Find-Element $name 'Button'
 $pattern=$null
 if($trigger.TryGetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern,[ref]$pattern)){
   $pattern.Expand()
 } else {
   $trigger.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
 }
}
function Invoke-FileMenu($name) {
 (Find-Element '更多操作' 'Button').GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
 (Find-Element $name 'MenuItem').GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
 Start-Sleep -Milliseconds 400
}
function Assert-LocalTransfer($source,$folder) {
 $dest=Join-Path $folder (Split-Path -Leaf $source)
 for($i=0; $i -lt 60 -and !(Test-Path -LiteralPath $dest); $i++){Start-Sleep -Milliseconds 250}
 if(!(Test-Path -LiteralPath $dest)){throw 'No transferred file'}
 if([Convert]::ToBase64String([IO.File]::ReadAllBytes($dest)) -cne [Convert]::ToBase64String([IO.File]::ReadAllBytes($source))){throw 'Content differs'}
}
try {
 $root=Wait-EaseTestWindow $app
 Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class EaseWindowState {
 [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr window);
 [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
 [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr window, int cmd);
}
"@
 $hwnd=$app.MainWindowHandle
 if($exchange) {
   $null=[EaseWindowState]::ShowWindowAsync($hwnd,9)
   Start-Sleep -Seconds 3
   $app.Refresh()
   $root=[System.Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
   Write-Host "Root $($root.Current.Name) $($root.Current.ClassName)"
   Get-Elements | Select-Object -First 12 | ForEach-Object {Write-Host $_.Current.ControlType.ProgrammaticName $_.Current.Name}
 }
 if(!$exchange) {
 Invoke-Button '最大化'
 if(![EaseWindowState]::IsZoomed($hwnd)){throw 'Window did not maximize'}
 Invoke-Button '还原'
 if([EaseWindowState]::IsZoomed($hwnd)){throw 'Window did not restore'}
 Invoke-Button '最小化'
 if(![EaseWindowState]::IsIconic($hwnd)){throw 'Window did not minimize'}
 $null=[EaseWindowState]::ShowWindowAsync($hwnd,9)
 Start-Sleep -Milliseconds 700
 if([EaseWindowState]::IsIconic($hwnd)){throw 'Window still minimized'}
 Write-Output 'Native caption maximize, restore and minimize passed'
 }
 for($retry=0;$retry -lt 3;$retry++){
   Invoke-Button '新建分组'
   if(Get-Elements | Where-Object {$_.Current.Name -eq '分组名称'}){break}
 }
 Set-InputField '分组名称' '开发环境'
 Invoke-Button '创建'
 Invoke-Button '添加主机'
 Set-InputField '主机别名' 'web-dev'
 Set-InputField '主机地址' '127.0.0.1'
 Set-InputField '用户名' 'demo'
 (Find-Element '端口' 'Spinner').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue($env:EASE_PORT)
 Start-Sleep -Milliseconds 400
 New-Item -ItemType File -Path "$env:EASE_TMP\report-directory" | Out-Null
 Invoke-Button '保存并连接'
 $null=Find-Element '信任并连接' 'Button'
 if(Get-Elements | Where-Object {$_.Current.Name -match 'SHA256|指纹|fingerprint' -or $_.Current.Name -eq $env:EASE_FP}){throw 'Raw host identity visible'}
 Write-Output 'Trust confirmation without raw key passed'
 Set-InputField '密码' $env:EASE_PASSWORD
 Invoke-Button '信任并连接'
 if($MonitorSmoke){
   Invoke-Button '主机状态'
   for($i=0;$i -lt 40;$i++){
     if(Get-Elements | Where-Object {$_.Current.Name -like '*38%*'}){break}
     Start-Sleep -Milliseconds 300
   }
   if($i -eq 40){throw 'Missing disk sample'}
   Write-Output 'Native monitoring over authenticated SSH passed'
   Invoke-Button '详细信息'
   Invoke-Button '停止监控'
   $other=$null
   try{
     Invoke-Button '新建窗口'
     for($i=0;$i -lt 50;$i++){
       $other=Get-Process -Name easeshell -ErrorAction SilentlyContinue | Where-Object {$_.Id -ne $app.Id -and $_.Path -eq $binary} | Select-Object -First 1
       if($other){break}
       Start-Sleep -Milliseconds 250
     }
     if(!$other){throw 'No independent child window'}
     $parentRoot=$root
     $root=Wait-EaseTestWindow $other
     $null=Find-Element '新建窗口' 'Button'
     $null=$other.CloseMainWindow()
     if(!$other.WaitForExit(8000)){throw 'Second window did not close'}
     $root=$parentRoot
     $null=Find-Element 'SSH · web-dev' 'Text'
     Invoke-Button '打开文件'
     $null=Find-Element '断开连接' 'Button'
     Write-Output 'Independent window closed, first window and SSH session retained'
   }finally{
     if($other -and !$other.HasExited){$null=$other.CloseMainWindow()}
   }
   return
 }
 if($exchange) {
   Start-Sleep -Seconds 2
   $local=Join-Path $env:EASE_TMP '源 文件'
   New-Item -ItemType Directory -Path $local | Out-Null
   $paths=New-Object System.Collections.Specialized.StringCollection
   $null=$paths.Add((Join-Path $local '日志 数据.txt'))
   $null=$paths.Add((Join-Path $local 'empty'))
   [IO.File]::WriteAllBytes($paths[0],[byte[]](0,1,27,65,255))
   [IO.File]::WriteAllBytes($paths[1],[byte[]]@())
   [System.Windows.Forms.Clipboard]::SetFileDropList($paths)
   Invoke-Button '粘贴'
   $dest=(Find-Element '选择远程目录' 'Edit').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value
   if($dest -ne '/logs'){throw "Unexpected terminal destination $dest"}
   Invoke-Button '取消'
   if((Get-ChildItem -LiteralPath "$sample\logs").Count){throw 'Cancel uploaded a file'}
   Invoke-Button '粘贴'
   Invoke-Button '上传'
   foreach($path in $paths){Assert-LocalTransfer $path "$sample\logs"}
   Write-Output 'CF_HDROP to WebView2 terminal, OSC 7, cancel and verified SFTP upload passed'
   Invoke-Button '打开文件'
   Start-Sleep -Seconds 2
   $paths.RemoveAt(1)
   [System.Windows.Forms.Clipboard]::SetFileDropList($paths)
   Invoke-FileMenu '粘贴'
   Assert-LocalTransfer $paths[0] $sample
   if(Test-Path -LiteralPath "$sample\empty"){throw 'Stale clipboard used'}
   Write-Output 'File menu paste uploaded the new clipboard only, keeping local originals'
   if($env:EASE_EXPLORER_GESTURES -eq '1') {
     Start-Sleep -Seconds 1
     & (Join-Path $PSScriptRoot 'explorer.ps1')
   }
   return
 }
 New-Item -Path "$env:EASE_TMP\desktop-terminal" -ItemType File | Out-Null
 Invoke-Button '添加主机'
 Set-InputField '主机别名' 'build-02'
 Set-InputField '主机地址' '127.0.0.1'
 Set-InputField '用户名' 'demo'
 (Find-Element '端口' 'Spinner').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue($env:EASE_SECOND_PORT)
 Start-Sleep -Milliseconds 400
 Invoke-Button '保存并连接'
 $null=Find-Element '信任并连接' 'Button'
 if(Get-Elements | Where-Object {$_.Current.Name -match 'SHA256|指纹|fingerprint' -or $_.Current.Name -eq $env:EASE_SECOND_PIN}){throw 'Raw host identity visible'}
 Set-InputField '密码' $env:EASE_PASSWORD
 Invoke-Button '信任并连接'
 $null=Find-Element '关闭 web-dev 终端' 'Button'
 $null=Find-Element 'SSH · build-02' 'Text'
 $null=Find-Element '浅色模式' 'Button'
 (Find-Element '终端主题' 'Button').GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
 Invoke-Button 'Tokyo Night'
 Write-Output 'Dark default and terminal theme picker passed'
 if(Get-Elements | Where-Object {$_.Current.Name -like '*远程终端已关闭*'}){throw 'Unexpected PTY close'}
 function Start-FixtureStep($step){
   New-Item -Path (Join-Path $env:EASE_TMP $step) -ItemType File | Out-Null
   Start-Sleep -Milliseconds 650
 }
 function Test-TerminalText($query){
   (Find-Element '搜索终端' 'Button').GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
   Start-Sleep -Milliseconds 450
   $field=Find-Element '查找终端文本' 'Edit'
   $field.SetFocus()
   for($wait=0;$wait -lt 25 -and !$field.Current.HasKeyboardFocus;$wait++){Start-Sleep -Milliseconds 80}
   if(!$field.Current.HasKeyboardFocus){throw 'Search did not receive focus'}
   $field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue($query)
   Start-Sleep -Milliseconds 450
   $null=Find-Element '1 / 1' 'Text'
   Invoke-Button '关闭搜索'
 }
 Test-TerminalText '中文回显'
 if(!(Test-Path "$env:EASE_TMP\cursor-ok")){throw 'Cursor response missing after large output'}
 Invoke-Button '折叠主机列表'
 $size=Get-Content "$env:EASE_TMP\resized" -Encoding UTF8
 $null=Find-Element $size 'Text'
 Invoke-Button '显示主机列表'
 Start-FixtureStep 'alt'
 Test-TerminalText 'alternate-buffer'
 Start-FixtureStep 'normal'
 Test-TerminalText '中文回显'
 Write-Output 'Large stream, cursor report, resize, alternate screen, Chinese search passed'
 Start-FixtureStep 'exit-1'
 Invoke-Button '重新连接'
 Test-TerminalText 'fresh session 2'
 for($iteration=2;$iteration -le 4;$iteration++){
   Start-FixtureStep "exit-$iteration"
   Invoke-Button '重新连接'
   Test-TerminalText ('fresh session '+($iteration+1))
 }
 Start-FixtureStep 'drop-5'
 Invoke-Button '重新连接'
 $null=Find-Element '连接' 'Button'
 if(Get-Elements | Where-Object {$_.Current.Name -match 'SHA256|指纹|fingerprint' -or $_.Current.Name -eq $env:EASE_SECOND_PIN}){throw 'Raw host identity visible on reconnect'}
 Set-InputField '密码' $env:EASE_PASSWORD
 Invoke-Button '连接'
 Test-TerminalText 'fresh session 6'
 if(Test-Path "$env:EASE_TMP\unexpected-input"){throw 'Unexpected input after reconnect'}
 Write-Output 'PTY reopen, transport reauthentication and no replay passed'
 Invoke-Button '关闭 build-02 终端'
 $null=Find-Element 'SSH · web-dev' 'Text'
 Invoke-Button '终端与文件分屏'
 Start-Sleep -Milliseconds 800
 Invoke-Button '同步终端目录'
 $null=Find-Element 'logs' 'Button'
 Invoke-Button '退出分屏'
 Invoke-Button '打开文件'
 Invoke-Button '双栏文件管理'
 Start-Sleep -Milliseconds 700
 Invoke-Button '上一级'
 $buttons=Get-Elements | Where-Object {$_.Current.Name -eq '仅保留此栏'}
 if($buttons.Count -ne 2){throw 'Missing dual view'}
 Invoke-Button '同步到另一栏'
 Start-Sleep -Milliseconds 300
 if((Get-Elements | Where-Object {$_.Current.Name -like '*welcome.txt*'}).Count -lt 2){throw 'Missing files after sync'}
 Invoke-Button '仅保留此栏'
 Write-Output 'Windows split, OSC 7, directory sync and dual file panes passed'

 Start-Sleep -Milliseconds 1200
 if(!(Get-Elements | Where-Object {$_.Current.Name -like '*welcome.txt*'})){throw 'No SFTP file'}
 Write-Output 'Authenticated, opened SFTP and listed welcome.txt'
 Invoke-Button '转到路径'
 Set-InputField '远程绝对路径' '/welcome.txt'
 Invoke-Button '转到'
 $null=Find-Element '复制路径' 'Button'
 Write-Output 'Direct SFTP path lookup and selection passed'
 Invoke-Button '打开终端'
 $null=Find-Element 'SSH · web-dev' 'Text'
 Invoke-Button '打开文件'
 $null=Find-Element '复制路径' 'Button'
 Write-Output 'Terminal and file view reused with selection intact'
 Invoke-Button '取消选择'
 Invoke-Button '紧凑模式'
 Invoke-Button '关闭 web-dev 终端'
 Invoke-Button '刷新'
 if(!(Get-Elements | Where-Object {$_.Current.Name -like '*welcome.txt*'})){throw 'SFTP lost after terminal close'}
 Invoke-Button '断开连接'
 Open-EaseSettings '设置'
 if($Archive){
   Invoke-Button '关于与更新'
   $null=Find-Element '检查更新' 'Button'
   if(!(Get-Elements | Where-Object {$_.Current.Name -like '*Windows ZIP*'})){throw 'Expected portable updates'}
   if($env:EASE_VERIFY_FEED -eq '1'){
     Invoke-Button '检查更新'
     for($i=0;$i -lt 65;$i++){
       if(Get-Elements | Where-Object {$_.Current.Name -like '*已是最新版本*'}){break}
       Start-Sleep -Milliseconds 750
     }
     if($i -eq 65){throw 'No matching update feed'}
     Write-Host 'Native updater checked the public version feed'
   }
   Invoke-Button '通用'
   Write-Host 'Packaged About page and ZIP mode verified'
 }
 $null=Find-Element 'English' 'Button'
 (Find-Element 'English' 'Button').GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
 Invoke-Button 'Increase interface size'
 Invoke-Button 'Increase terminal size'
 Invoke-Button 'Editor'
 (Find-Element '8' 'Button').GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
 Invoke-Button 'Close settings'
 Invoke-Button 'Close window'
 if(!$app.WaitForExit(5000)){throw 'App still running'}
 $db=Join-Path $env:EASE_TEST_DATA 'workspace.sqlite3'
 & .venv\Scripts\python.exe -c "import sqlite3,sys; db=sqlite3.connect(sys.argv[1]); assert db.execute('SELECT theme,density,terminal_theme,language,ui_size,terminal_size FROM preferences WHERE id=1').fetchone()==('dark','compact','tokyo-night','en',16,17)" $db
 if($LASTEXITCODE){throw 'Theme or density was not persisted'}
 & .venv\Scripts\python.exe -c "import sqlite3,sys,json; db=sqlite3.connect(sys.argv[1]); assert json.loads(db.execute('SELECT behavior FROM preferences WHERE id=1').fetchone()[0])['tabWidth']==8" $db
 if($LASTEXITCODE){throw 'Editor preference was not persisted'}
 $app=Start-EaseTestApp
 $root=Wait-EaseTestWindow $app
 $null=Find-Element 'Standard view' 'Button'
 Open-EaseSettings 'Settings'
 Invoke-Button 'Editor'
 $width=(Find-Element '8' 'Button').GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
 if($width.Current.ToggleState.ToString() -ne 'On'){throw 'Setting not restored after restart'}
 Write-Output 'Settings page persisted editor width after native restart'
 Invoke-Button 'General'
 Invoke-Button 'Reset font sizes'
 (Find-Element '简体中文' 'Button').GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
 Invoke-Button '关闭设置'
 $null=Find-Element '标准模式' 'Button'
 (Find-Element '终端主题' 'Button').GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
 $selectedTheme=Find-Element 'Tokyo Night' 'Button'
 for($i=0; $i -lt 20 -and !$selectedTheme.Current.HasKeyboardFocus; $i++){Start-Sleep -Milliseconds 100}
 if(!$selectedTheme.Current.HasKeyboardFocus){throw 'Saved theme was not initially focused after restart'}
 Invoke-Button '跟随应用'
 Write-Output 'Terminal theme persisted after restart and reset to auto'
 Set-InputField '搜索主机' 'build-02'
 if(Get-Elements | Where-Object {$_.Current.Name -eq '打开 web-dev 文件'}){throw 'Search did not filter hosts'}
 Set-InputField '搜索主机' ''
 Invoke-Button '打开 web-dev 文件'
 $null=Find-Element '连接' 'Button'
 Set-InputField '密码' $env:EASE_PASSWORD
 Invoke-Button '连接'
 for($n=0;$n -lt 20;$n++){
 if(Get-Elements | Where-Object {$_.Current.Name -like '*welcome.txt*'}){break}
 Start-Sleep -Milliseconds 250
 }
 if($n -eq 20){
 Get-Elements | Where-Object {$_.Current.ControlType.ProgrammaticName -eq "ControlType.Text"} | ForEach-Object {Write-Host $_.Current.Name}
 throw 'Direct SFTP failed'
 }
 if(Get-Elements | Where-Object {$_.Current.Name -eq '关闭 web-dev 终端'}){throw 'Unexpected terminal'}
 Invoke-FileMenu '新建文件'
 Set-InputField '文件名' '测试文件.txt'
 Invoke-Button '创建'
 if(!(Test-Path -LiteralPath "$sample\测试文件.txt")){throw 'Create failed'}
 Invoke-FileMenu '编辑文件'
 Set-InputField '文件内容' 'EaseShell 中文'
 Invoke-Button '保存'
 $remotePath="$sample\测试文件.txt"
 if([IO.File]::ReadAllText($remotePath) -ne 'EaseShell 中文'){throw 'Editor write failed'}
 Set-InputField '文件内容' 'keep draft'
 [IO.File]::WriteAllText($remotePath,'external')
 Invoke-Button '保存'
 if([IO.File]::ReadAllText($remotePath) -ne 'external'){throw 'Editor overwrote remote change'}
 if((Find-Element '文件内容' 'Edit').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value -ne 'keep draft'){throw 'Draft lost'}
 Invoke-Button '关闭编辑器'
 Invoke-Button '放弃修改'
 Write-Output 'M4.4 native open, save, conflict and draft retention passed'
 Invoke-FileMenu '重命名'
 Set-InputField '新名称' 'renamed.txt'
 Invoke-Button '重命名'
 if(!(Test-Path -LiteralPath "$sample\renamed.txt")){throw 'Rename failed'}
 Invoke-FileMenu '修改权限'
 Set-InputField '权限值' '666'
 Invoke-Button '应用权限'
 Invoke-FileMenu '复制到…'
 Set-InputField '目标名称' 'copied.txt'
 Invoke-Button '复制'
 if(!(Test-Path -LiteralPath "$sample\copied.txt")){throw 'Copy failed'}
 Invoke-FileMenu '移动到…'
 (Find-Element '远程目标文件夹' 'ComboBox').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue('/logs')
 Start-Sleep -Milliseconds 400
 Invoke-Button '移动'
 if(!(Test-Path -LiteralPath "$sample\logs\copied.txt") -or (Test-Path -LiteralPath "$sample\copied.txt")){throw 'Move failed'}
 Invoke-Button '转到路径'
 Set-InputField '远程绝对路径' '/renamed.txt'
 Invoke-Button '转到'
 Invoke-FileMenu '删除…'
 Invoke-Button '取消'
 if(!(Test-Path -LiteralPath "$sample\renamed.txt")){throw 'Cancel deletion failed'}
 Invoke-FileMenu '删除…'
 Invoke-Button '永久删除'
 if(Test-Path -LiteralPath "$sample\renamed.txt"){throw 'Delete failed'}
 Write-Output 'M4.2 native create, rename, chmod, copy, move, cancel and delete passed'
 Invoke-Button '断开连接'
 Write-Output 'Host, trust persistence, SFTP without terminal passed'
}catch{
 if($exchange){Write-Host "CI window test stopped at line $($_.InvocationInfo.ScriptLineNumber), $($_.Exception.Message)"}
 if($exchange -and !(Test-Path -LiteralPath "$env:EASE_TMP\report-directory")){
   Get-Content "$env:EASE_TMP\app.log" -Tail 10 -ErrorAction SilentlyContinue
 }
 throw
}finally{
 if(!$app.HasExited){
   $null=$app.CloseMainWindow()
   if(!$app.WaitForExit(8000)){
     if($exchange){$app.Kill();$null=$app.WaitForExit(5000)}
     throw 'Database handle not released'
   }
 }
 # WebView2 writes browser metrics after the host exits. Let the isolated
 # profile finish closing before TemporaryDirectory reclaims its files.
 if($exchange) {
   for($i=0; $i -lt 30; $i++){
     $locked=$false
     foreach($file in Get-ChildItem -LiteralPath "$env:EASE_TMP\edge-profile\EBWebView\BrowserMetrics" -Filter '*.pma' -ErrorAction SilentlyContinue){
       try{$stream=[IO.File]::Open($file.FullName,'Open','Read','None'); $stream.Dispose()}
       catch{$locked=$true}
     }
     if(!$locked -and $i -ge 3){break}
     Start-Sleep -Milliseconds 500
   }
 }
}
