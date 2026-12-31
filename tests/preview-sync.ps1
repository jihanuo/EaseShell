# Run only with a locally built portable archive via tests/loopback.py.
# Exercise the real release UI with a separate WebView2 profile and database.
param([Parameter(Mandatory = $true)][string]$Archive)
$ErrorActionPreference = 'Stop'
if (!$env:EASE_TMP -or !$env:EASE_PORT -or !$env:EASE_SECOND_PORT -or !$env:EASE_PASSWORD) {
    throw 'Use the local tests/loopback.py fixture'
}

$work = Join-Path $env:EASE_TMP 'client'
$profile = Join-Path $env:EASE_TMP 'ux-webview'
if ((Test-Path -LiteralPath $work) -or (Test-Path -LiteralPath $profile)) {
    throw 'A new test directory is required'
}
Expand-Archive -LiteralPath $Archive -DestinationPath $work
$binary = Join-Path $work 'easeshell.exe'
$env:WEBVIEW2_USER_DATA_FOLDER = $profile
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-address=127.0.0.1 --remote-debugging-port=0 --disable-background-timer-throttling --disable-renderer-backgrounding'
$app = Start-Process -FilePath $binary -ArgumentList '--portable' -WindowStyle Hidden -WorkingDirectory $work -PassThru
try {
    for ($i = 0; $i -lt 120; $i++) {
        if ($app.HasExited) { throw 'EaseShell exited early' }
        $endpoint = Get-ChildItem -LiteralPath $profile -Recurse -Filter 'DevToolsActivePort' -File -ErrorAction SilentlyContinue |
            Select-Object -First 1
        if ($endpoint) {
            $dev = Get-Content -LiteralPath $endpoint.FullName -ErrorAction SilentlyContinue
            if ($dev.Count -ge 2) { break }
        }
        Start-Sleep -Milliseconds 160
    }
    if ($dev.Count -lt 2) { throw 'No isolated test WebView2 endpoint' }
    $env:UX_TEST_WS = 'ws://127.0.0.1:' + $dev[0] + $dev[1]
    & node (Join-Path $PSScriptRoot 'preview-sync.mjs')
    if ($LASTEXITCODE) { throw 'Portable sync verification failed' }
} finally {
    $app.Refresh()
    if (!$app.HasExited) {
        $null = $app.CloseMainWindow()
        # A disconnect confirmation can keep the disposable test client open.
        if (!$app.WaitForExit(6500) -and !$app.HasExited -and $app.Path -eq $binary) {
            Stop-Process -InputObject $app
            $null = $app.WaitForExit(5000)
        }
    }
    # Allow WebView2 to finish flushing the disposable user profile.
    Start-Sleep -Milliseconds 2200
}
