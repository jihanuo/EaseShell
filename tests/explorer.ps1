# Run only from window.ps1 in the disposable CI user session. The source, destination
# and SFTP server belong to one fresh loopback fixture.
if (-not $exchange -or $env:GITHUB_ACTIONS -ne 'true' -or $env:EASE_DISPOSABLE_DESKTOP -ne '1' -or
    $env:EASE_EXPLORER_GESTURES -ne '1' -or -not $env:EASE_TMP) { throw 'Requires a fresh Windows test runner' }

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class EaseGesture {
  [StructLayout(LayoutKind.Sequential)] public struct Point { public int X,Y; }
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x,int y);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, int flag);
  [DllImport("user32.dll")] static extern void mouse_event(uint flags,uint x,uint y,uint data,UIntPtr info);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int height,bool repaint);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, System.Text.StringBuilder name, int length);
  public static IntPtr DesktopAt(int x,int y) {
    IntPtr root=GetAncestor(WindowFromPoint(new Point{X=x,Y=y}),2);
    var name=new System.Text.StringBuilder(64);
    GetClassName(root,name,name.Capacity);
    if (name.ToString()!="Progman" && name.ToString()!="WorkerW")
      throw new Exception("Expected a clear test desktop, found "+name);
    return root;
  }
  public static void Check(IntPtr h,int x,int y) {
    if (GetAncestor(WindowFromPoint(new Point{X=x,Y=y}),2)!=h)
      throw new Exception("Test window not under pointer at "+x+" "+y);
  }
  public static void Move(int x, int y) {
    if(!SetCursorPos(x,y)) throw new Exception("No interactive test desktop");
  }
  public static void Button(bool down) { mouse_event(down?2u:4u,0,0,0,UIntPtr.Zero); }
}
"@
function Select-FixturePoint([IntPtr]$handle,[int]$x,[int]$y) {
    [EaseGesture]::Check($handle,$x,$y)
    [EaseGesture]::Move($x,$y)
    Start-Sleep -Milliseconds 120
    [EaseGesture]::Button($true)
    [EaseGesture]::Button($false)
    Start-Sleep -Milliseconds 500
    if([EaseGesture]::GetForegroundWindow() -ne $handle){throw 'Test window did not receive focus'}
}
function Invoke-FixtureDrag([IntPtr]$source,[int]$x,[int]$y,[IntPtr]$target,[int]$tx,[int]$ty,[bool]$cancel) {
    [EaseGesture]::Check($source,$x,$y)
    [EaseGesture]::Check($target,$tx,$ty)
    [EaseGesture]::Move($x,$y)
    Start-Sleep -Milliseconds 200
    [EaseGesture]::Button($true)
    try {
        Start-Sleep -Milliseconds 180
        for($step=1;$step -le 32;$step++){
            [EaseGesture]::Move($x+($tx-$x)*$step/32,$y+($ty-$y)*$step/32)
            Start-Sleep -Milliseconds 40
        }
        Start-Sleep -Milliseconds 550
        if($cancel) {
            if([EaseGesture]::GetForegroundWindow() -ne $source){throw 'Unexpected foreground during drag'}
            [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
            Start-Sleep -Milliseconds 250
        }
    } finally { [EaseGesture]::Button($false) }
    Start-Sleep -Seconds 2
}
function Get-RemoteFixtureRow($name) {
    $node=Get-Elements | Where-Object {
        $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' -and $_.Current.Name -like "$name*"
    } | Select-Object -First 1
    if(!$node){throw "Missing remote row $name"}
    $r=$node.Current.BoundingRectangle
    if($r.Height -lt 12 -or $r.Width -lt 120){throw "Remote row hidden $name"}
    Write-Host "$name row $r"
    return @([int]($r.Left+54),[int]($r.Top+$r.Height/2))
}
# Runner Temp may be an 8.3 path. Use a fresh name and compare both the
# folder name and the fixture bytes in Explorer's canonical (long) path.
$marker='EaseTest-'+[Guid]::NewGuid().ToString('N')
$localView=Join-Path $env:EASE_TMP $marker
New-Item -ItemType Directory -Path $localView | Out-Null
$inputFile=Join-Path $localView 'local-drag.txt'
[IO.File]::WriteAllBytes($inputFile,[byte[]](240,159,147,132,13,10,0,254))
$bounds=[System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
Write-Host "Disposable Windows test area $bounds"
if ($bounds.Width -lt 1000 -or $bounds.Height -lt 560) {throw 'Insufficient Windows desktop for two test windows'}
$height=[Math]::Min($bounds.Height,720)
$right=$bounds.Width-500
$tx=$bounds.Width-65
$ty=$height-130
$explorer=New-Object -ComObject Shell.Application
$before=@($explorer.Windows() | ForEach-Object {$_.HWND})
$view=$null
try {
    $null=[EaseGesture]::MoveWindow($hwnd,0,0,800,$height,$true)
    $explorer.Explore($localView)
    for($i=0;$i -lt 90;$i++) {
        Start-Sleep -Milliseconds 240
        $view=$explorer.Windows() | Where-Object {
            $_.HWND -notin $before -and $_.Document.Folder.Self.Path -like "*\$marker"
        } | Select-Object -First 1
        if($view){break}
        if($i -eq 36){$explorer.Open($localView)}
    }
    if(!$view){
        Write-Host "Shell window count $($explorer.Windows().Count)"
        Get-Process -Name explorer -ErrorAction SilentlyContinue | ForEach-Object {Write-Host "Shell process $($_.SessionId) $($_.MainWindowHandle)"}
        throw 'Test Explorer folder unavailable'
    }
    $localView=$view.Document.Folder.Self.Path
    Assert-LocalTransfer $inputFile $localView
    $eh=[IntPtr]$view.HWND
    $null=[EaseWindowState]::ShowWindowAsync($eh,9)
    Start-Sleep -Milliseconds 400
    $null=[EaseGesture]::MoveWindow($eh,$right,0,500,$height,$true)
    Start-Sleep -Seconds 2
    $folderRoot=[System.Windows.Automation.AutomationElement]::FromHandle($eh)
    $row=Get-RemoteFixtureRow 'welcome.txt'
    Select-FixturePoint $hwnd $row[0] $row[1]
    [System.Windows.Forms.SendKeys]::SendWait('^+c')
    Start-Sleep -Seconds 1
    Select-FixturePoint $eh $tx $ty
    [System.Windows.Forms.SendKeys]::SendWait('^v')
    Assert-LocalTransfer (Join-Path $sample 'welcome.txt') $localView
    Write-Host 'Remote selection transferred into the real Explorer folder via Ctrl+Shift+C and Ctrl+V'
    $row=Get-RemoteFixtureRow 'metrics.csv'
    Invoke-FixtureDrag $hwnd $row[0] $row[1] $eh $tx $ty $true
    if(Test-Path -LiteralPath (Join-Path $localView 'metrics.csv')){throw 'Cancelled download was created'}
    Invoke-FixtureDrag $hwnd $row[0] $row[1] $eh $tx $ty $false
    Invoke-Button '下载'
    Assert-LocalTransfer (Join-Path $sample 'metrics.csv') $localView
    Write-Host 'Cancelled drag and second drag from WebView2 to Explorer verified'
    Select-FixturePoint $eh $tx $ty
    $item=$folderRoot.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition) |
        Where-Object { $_.Current.Name -like 'local-drag*' -and $_.Current.ControlType.ProgrammaticName -eq 'ControlType.ListItem' } | Select-Object -First 1
    if(!$item){throw 'Explorer upload source unavailable'}
    $rect=$item.Current.BoundingRectangle
    Write-Host "Upload source $rect"
    $row=Get-RemoteFixtureRow 'logs'
    Invoke-FixtureDrag $eh ($rect.Left+22) ($rect.Top+$rect.Height/2) $hwnd $row[0] $row[1] $false
    Assert-LocalTransfer $inputFile (Join-Path $sample 'logs')
    if(Test-Path -LiteralPath (Join-Path $sample 'local-drag.txt')){throw 'Incorrect remote directory'}
    Write-Host 'Dragged from Explorer onto a remote folder in WebView2 and verified actual bytes'
    $null=[EaseWindowState]::ShowWindowAsync($eh,6)
    Start-Sleep -Seconds 1
    # The hosted runner's console may cover the previous Explorer drop point.
    # Only accept actual desktop windows and keep the drag's final hit test.
    $desktopRoot=[IntPtr]::Zero
    :searchDesktop for($x=$bounds.Right-32;$x -gt $bounds.Left+140;$x-=64){
        for($y=$bounds.Bottom-48;$y -gt $bounds.Top+32;$y-=64){
            try { $desktopRoot=[EaseGesture]::DesktopAt($x,$y) }
            catch { continue }
            $tx=$x
            $ty=$y
            break searchDesktop
        }
    }
    if($desktopRoot -eq [IntPtr]::Zero){throw 'No clear point on the disposable test desktop'}
    $desk=[Environment]::GetFolderPath('DesktopDirectory')
    $deskName='data '+[guid]::NewGuid().ToString('N')+'.txt'
    if(!$desk -or (Test-Path -LiteralPath (Join-Path $desk $deskName))){throw 'Test desktop destination unavailable'}
    $deskFixture=Join-Path $sample $deskName
    [IO.File]::WriteAllBytes($deskFixture,[byte[]](0,1,32,9,252,13,10))
    Invoke-Button '刷新'
    $row=Get-RemoteFixtureRow $deskName
    Invoke-FixtureDrag $hwnd $row[0] $row[1] $desktopRoot $tx $ty $false
    Invoke-Button '下载'
    Assert-LocalTransfer $deskFixture $desk
    Write-Host 'Dragged a remote file with spaces onto the Windows desktop and verified actual bytes'
} finally {
    if($view -and $view.Document.Folder.Self.Path -eq $localView){$view.Quit()}
}
