$ErrorActionPreference='Stop'
if(!$env:EASE_TMP){throw 'Run via tests/loopback.py'}
$dest=Join-Path $env:EASE_TMP 'local test'
New-Item -ItemType Directory -Path $dest | Out-Null
$shell=New-Object -ComObject Shell.Application
$old=@($shell.Windows()|ForEach-Object {$_.HWND})
$shell.Explore($dest)
try {
  for($i=0;$i -lt 40;$i++){
    Start-Sleep -Milliseconds 250
    $window=$shell.Windows()|Where-Object {$_.HWND -notin $old -and $_.Document.Folder.Self.Path -eq $dest}|Select-Object -First 1
    if($window){break}
  }
  if(!$window){throw 'Test folder unavailable'}
  $env:EASE_TEST_EXPLORER=$window.HWND
  cargo test --locked -p easeshell --features custom-protocol folder_roundtrip -- --ignored --nocapture
  if($LASTEXITCODE){throw 'Native shell target test failed'}
} finally {
  if($window -and $window.Document.Folder.Self.Path -eq $dest){$window.Quit()}
}
