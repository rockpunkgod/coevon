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
$env:HTTP_PROXY = $probe.proxy
$env:HTTPS_PROXY = $probe.proxy
$env:ALL_PROXY = $probe.proxy
$env:NO_PROXY = 'localhost,127.0.0.1'
if (-not $env:CLAUDE_CONFIG_DIR) {
    $env:CLAUDE_CONFIG_DIR = Join-Path $PSScriptRoot 'disposable-client-state'
}
$env:CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC = '1'
$env:API_TIMEOUT_MS = '5000'
$env:CLAUDE_CODE_MAX_RETRIES = '0'
function ConvertTo-WindowsArgument([string]$argument) {
    if ($argument.Length -gt 0 -and $argument -notmatch '[ \t"]') { return $argument }
    # Double backslashes before each quote, including the closing delimiter.
    # A literal quote needs one additional backslash.
    $escaped = [regex]::Replace($argument, '(\\*)"', '$1$1\"')
    return '"' + [regex]::Replace($escaped, '(\\+)\z', '$1$1') + '"'
}

$start = [Diagnostics.ProcessStartInfo]::new()
$start.FileName = $probe.binary
$start.Arguments = ($probe.args | ForEach-Object { ConvertTo-WindowsArgument $_ }) -join ' '
$start.UseShellExecute = $false
$start.RedirectStandardInput = $true
$start.RedirectStandardOutput = $true
$start.StandardOutputEncoding = [Text.Encoding]::UTF8
$start.RedirectStandardError = $true

$child = [Diagnostics.Process]::Start($start)
try {
    $child.BeginErrorReadLine()
    $child.StandardInput.WriteLine('{"type":"user","message":{"role":"user","content":"Offline startup fixture."}}')
    $child.StandardInput.Close()
    $stdout = [IO.StreamWriter]::new([Console]::OpenStandardOutput(), [Text.UTF8Encoding]::new($false))
    try {
        $stdout.AutoFlush = $true
        while ($null -ne ($line = $child.StandardOutput.ReadLine())) {
            $stdout.WriteLine($line)
        }
    } finally { $stdout.Dispose() }
    $child.WaitForExit()
    exit $child.ExitCode
} finally {
    $child.Dispose()
}

