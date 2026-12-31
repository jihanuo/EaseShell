param([ValidateSet("doctor","dev","build","test","test-large","test-ui","test-m2","test-m3","test-m4","test-m41","test-m42","test-m43","test-m44","test-m45","test-m51","test-v02","server","stage")][string]$Action="doctor")
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$extra=@("$HOME\.cargo\bin","$HOME\.local\bin")
if(Test-Path -LiteralPath '.local\tools.json'){
  $paths=Get-Content -LiteralPath '.local\tools.json' -Encoding UTF8 -Raw | ConvertFrom-Json
  $extra+=@($paths.nodes,$paths.compiler) | Where-Object {$_ -and (Test-Path -LiteralPath $_ -PathType Container)}
}
$env:Path=($extra -join ';')+';'+$env:Path
$llvm=Get-Command x86_64-w64-mingw32-clang.exe -ErrorAction SilentlyContinue
function Assert-ExitCode {
  if($LASTEXITCODE -ne 0){throw "Command failed ($LASTEXITCODE)"}
}
function Copy-DesktopBuild {
  $out='artifacts\windows-x64'
  New-Item -ItemType Directory -Force $out | Out-Null
  Copy-Item -LiteralPath 'target\debug\easeshell.exe' -Destination $out
  if(Test-Path 'target\debug\WebView2Loader.dll'){ Copy-Item 'target\debug\WebView2Loader.dll' $out }
  if($llvm){ Copy-Item -LiteralPath (Join-Path (Split-Path $llvm.Source) 'libunwind.dll') -Destination $out }
}
switch($Action){
 'doctor' {
  node -v
  npm.cmd -v
  rustc -V
  cargo -V
  rustup target list --installed
  if(Test-Path '.venv\Scripts\python.exe'){ & .venv\Scripts\python.exe -c 'import asyncssh; print(asyncssh.__version__)' }
 }
 'dev' { npm.cmd run tauri dev; Assert-ExitCode }
 'stage' { Copy-DesktopBuild }
 'build' {
  npm.cmd run build
  Assert-ExitCode
  cargo build --locked -p easeshell --features custom-protocol
  Assert-ExitCode
  Copy-DesktopBuild
 }
 'server' { & .venv\Scripts\python.exe tests/loopback.py; Assert-ExitCode }
 'test-m2' {
  npm.cmd run check
  Assert-ExitCode
  cargo fmt --all -- --check
  Assert-ExitCode
  cargo clippy --locked --workspace --all-targets --features custom-protocol -- -D warnings
  Assert-ExitCode
  & .venv\Scripts\python.exe tests/loopback.py cargo test --locked -p easeshell --features custom-protocol -- --include-ignored
  Assert-ExitCode
 }
 'test-v02' {
  & $PSCommandPath test-m51
  foreach($suite in @('exchange','desktop-actions','productivity','phone','settings','monitor')){
   node "tests/$suite.mjs"
   Assert-ExitCode
  }
 }
 'test-m51' {
  & $PSCommandPath test-m45
  node tests/workbench.mjs
  Assert-ExitCode
 }
 'test-m45' {
  & $PSCommandPath test-m44
  & .venv\Scripts\python.exe tests/loopback.py cargo test --locked -p ease-core --lib --test resume -- --ignored
  Assert-ExitCode
  node tests/profiles.mjs
  Assert-ExitCode
  node tests/transfer.mjs
  Assert-ExitCode
 }
 'test-m44' {
  & $PSCommandPath test-m43
  & .venv\Scripts\python.exe tests/loopback.py cargo test --locked -p ease-core --test edit -- --ignored
  Assert-ExitCode
  node tests/editor.mjs
  Assert-ExitCode
 }
 'test-m43' {
  & $PSCommandPath test-m42
  node tests/layout.mjs
  Assert-ExitCode
 }
 'test-m42' {
  & $PSCommandPath test-m41
 }
 'test-m41' {
  & $PSCommandPath test-m4
  & .venv\Scripts\python.exe tests/loopback.py powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File tests/shell-targets.ps1
  Assert-ExitCode
 }
 'test-m4' {
  & $PSCommandPath test-m3
  npm.cmd run test:files
  Assert-ExitCode
 }
 'test-m3' {
  & $PSCommandPath build
  & $PSCommandPath test-m2
  npm.cmd run test:terminal
  Assert-ExitCode
  & $PSCommandPath test
  & $PSCommandPath test-ui
 }
 'test-ui' {
  & .venv\Scripts\python.exe tests/loopback.py powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File tests/window.ps1
  Assert-ExitCode
 }
 default {
  $env:EASE_LARGE=if($Action -eq 'test-large'){'1'}else{'0'}
  & .venv\Scripts\python.exe tests/loopback.py cargo test --locked -p ease-core --test loopback -- --include-ignored --nocapture --test-threads=1
  Assert-ExitCode
 }
}
