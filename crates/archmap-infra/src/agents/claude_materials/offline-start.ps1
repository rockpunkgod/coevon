$ErrorActionPreference = 'Stop'
$probe = Get-Content -LiteralPath (Join-Path $PSScriptRoot 'launch.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$socket = New-Object System.Net.Sockets.TcpClient
try {
    try {
        $connect = $socket.ConnectAsync([Net.IPAddress]::Loopback, [int]$probe.port)
        $connected = $connect.Wait(1800) -and $socket.Connected
    } catch { $connected = $false }
    if ($connected) { throw 'MXC unexpectedly reached the Guard listener' }
} finally { $socket.Dispose() }
[Console]::WriteLine('{"archmap_offline":true}')
[Console]::Out.Flush()
foreach ($key in @('ANTHROPIC_AUTH_TOKEN','ANTHROPIC_API_KEY','ANTHROPIC_BASE_URL','CLAUDE_CODE_USE_BEDROCK','CLAUDE_CODE_USE_VERTEX','CLAUDE_CODE_USE_FOUNDRY')) {
    [Environment]::SetEnvironmentVariable($key, $null, 'Process')
}
$env:HTTP_PROXY = $probe.proxy
$env:HTTPS_PROXY = $probe.proxy
$env:ALL_PROXY = $probe.proxy
$env:NO_PROXY = 'localhost,127.0.0.1'
$env:CLAUDE_CONFIG_DIR = Join-Path $PSScriptRoot 'disposable-client-state'
$env:CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC = '1'
$env:API_TIMEOUT_MS = '5000'
$env:CLAUDE_CODE_MAX_RETRIES = '0'
$arguments = @($probe.args)
'{"type":"user","message":{"role":"user","content":"Offline startup fixture."}}' | & $probe.binary @arguments
exit $LASTEXITCODE

