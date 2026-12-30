param([ValidateSet('runtime','add','remove')][string]$Action,[string]$Folder)
$ErrorActionPreference='Stop'
if($Action -eq 'runtime'){
    $client='Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    foreach ($base in 'HKCU:\Software','HKLM:\Software\WOW6432Node','HKLM:\Software'){
        $version=Get-ItemPropertyValue -LiteralPath "$base\$client" -Name pv -ErrorAction SilentlyContinue
        if ($version -and $version -ne '0.0.0.0'){exit 0}
    }
    $file=Join-Path $PSScriptRoot 'WebView2Setup.exe'
    $ProgressPreference='SilentlyContinue'
    Invoke-WebRequest -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $file -UseBasicParsing -TimeoutSec 90
    $sig=Get-AuthenticodeSignature -LiteralPath $file
    if($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'CN=Microsoft Corporation,'){throw 'Invalid WebView2 signature'}
    $setup=Start-Process -FilePath $file -ArgumentList '/silent','/install' -WindowStyle Hidden -Wait -PassThru
    exit $setup.ExitCode
}
if(!$Folder -or $Folder.Contains(';') -or $Folder.Contains('%')){throw 'Unsupported PATH entry'}
$reg=[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
try{
    $raw=$reg.GetValue('Path','',[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
    $entries=@($raw.Split(';'))
    if($Action -eq 'add'){
        if($entries -contains $Folder){exit 2}
        $new=if($raw){$raw.TrimEnd(';')+';'+$Folder}else{$Folder}
    }else{
        if($entries -notcontains $Folder){exit 0}
        $new=($entries | Where-Object { $_ -ne $Folder }) -join ';'
    }
    $kind=if($reg.GetValueNames() -contains 'Path'){$reg.GetValueKind('Path')}else{[Microsoft.Win32.RegistryValueKind]::ExpandString}
    $reg.SetValue('Path',$new,$kind)
}finally{$reg.Dispose()}
