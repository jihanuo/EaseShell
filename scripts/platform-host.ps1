#Requires -Version 5.1
[CmdletBinding()]
param(
  [Parameter(Mandatory)][ValidateSet('Features','WSL','Desktop','Android')][string]$Stage,
  [string]$Root = 'D:\VirtualMachines\EaseShell',
  [string]$Sdk = "$env:LOCALAPPDATA\Android\Sdk"
)
$ErrorActionPreference = 'Stop'
function Invoke-EaseTool([string]$Tool, [string[]]$Arguments) {
  & $Tool @Arguments
  if ($LASTEXITCODE -ne 0) { throw "$Tool exited with $LASTEXITCODE" }
}
switch ($Stage) {
  'Features' {
    $features = 'VirtualMachinePlatform','Microsoft-Windows-Subsystem-Linux','HypervisorPlatform','Microsoft-Hyper-V-All'
    foreach ($feature in $features) {
      $state = Get-WindowsOptionalFeature -Online -FeatureName $feature
      if ($state.State -eq 'Disabled') {
        Enable-WindowsOptionalFeature -Online -FeatureName $feature -All -NoRestart
      }
    }
  }
  'WSL' {
    $archive = Join-Path $Root 'ubuntu-24.04.5-wsl-amd64.wsl'
    $installed = (& wsl.exe --list --quiet | Out-String).Replace([string][char]0,'')
    if ($installed -notmatch '(?m)^Ubuntu-24\.04\s*$') {
      if (Test-Path $archive) {
        if ((Get-FileHash $archive).Hash -ne 'bb415d824822c4b878125729af451a5d18fb13d1cf5cbed9a7393ad64ac6039e') {
          throw 'Ubuntu WSL checksum mismatch'
        }
        Invoke-EaseTool wsl.exe @('--import','Ubuntu-24.04',(Join-Path $Root 'WSL'),$archive,'--version','2')
      } else {
        Invoke-EaseTool wsl.exe @('--install','-d','Ubuntu-24.04','--web-download','--no-launch')
      }
    }
    Invoke-EaseTool wsl.exe @('-d','Ubuntu-24.04','-u','root','--','sh','-ec','apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y build-essential curl git pkg-config libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev python3-venv')
    Invoke-EaseTool wsl.exe @('--list','--verbose')
  }
  'Desktop' {
    $name = 'EaseShell-Ubuntu'
    $iso = Join-Path $Root 'ubuntu-24.04.5.1-desktop-amd64.iso'
    if ((Get-FileHash $iso).Hash -ne '4da4a0c9035da8e68a59a838674f403f0a54472c78a83b4fb7f78d03588f85a7') {
      throw 'Ubuntu Desktop ISO checksum mismatch'
    }
    if (Get-VM -Name $name -ErrorAction SilentlyContinue) { throw 'VM already exists' }
    $net = Get-VMSwitch | Where-Object Id -eq 'c08cb7b8-9b3c-408e-8e30-5e16a3aeb444'
    if (!$net) { throw 'Hyper-V Default Switch unavailable' }
    New-VM -Name $name -Path $Root -Generation 2 -MemoryStartupBytes 6GB -SwitchName $net.Name -NewVHDPath (Join-Path $Root "$name.vhdx") -NewVHDSizeBytes 80GB
    Set-VMProcessor -VMName $name -Count 4
    $dvd = Add-VMDvdDrive -VMName $name -Path $iso -Passthru
    Set-VMFirmware -VMName $name -SecureBootTemplate MicrosoftUEFICertificateAuthority -FirstBootDevice $dvd
    Start-VM -Name $name
  }
  'Android' {
    $tools = Join-Path $Sdk 'cmdline-tools\latest\bin'
    $image = 'system-images;android-35;google_apis;x86_64'
    $env:ANDROID_HOME = $Sdk
    if (Test-Path "$tools\android.exe") {
      Invoke-EaseTool "$tools\android.exe" @("--sdk=$Sdk",'sdk','install','emulator','platform-tools','platforms;android-35',$image)
    } else {
      Invoke-EaseTool "$tools\sdkmanager.bat" @("--sdk_root=$Sdk",'emulator','platform-tools','platforms;android-35',$image)
    }
    $devices = & "$Sdk\emulator\emulator.exe" -list-avds
    if ($devices -notcontains 'EaseShell35') {
      'no' | & "$tools\avdmanager.bat" create avd -n EaseShell35 -k $image
      if ($LASTEXITCODE) { throw 'AVD creation failed' }
    }
    Invoke-EaseTool "$Sdk\emulator\emulator.exe" @('-accel-check')
    Invoke-EaseTool "$Sdk\emulator\emulator.exe" @('-list-avds')
  }
}
