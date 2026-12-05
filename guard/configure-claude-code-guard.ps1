[CmdletBinding()]
param(
    [switch]$Install,
    [string]$Program,
    [string[]]$Programs
)

$ErrorActionPreference = 'Stop'
$guard = 'C:\ProgramData\ClaudeProxyGuard'
$config = Get-Content -LiteralPath (Join-Path $guard 'config.json') -Raw | ConvertFrom-Json
$inbound = @($config.inbounds | Where-Object { $_.tag -eq 'claude-proxy-in' -and $_.type -eq 'mixed' -and $_.listen -eq '127.0.0.1' })
if ($inbound.Count -ne 1 -or [int]$inbound[0].listen_port -notin 2..65534) {
    throw 'Claude Proxy Guard loopback listener configuration is invalid.'
}
$port = [int]$inbound[0].listen_port

function Get-ProgramRules([string]$Path) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($Path.ToLowerInvariant()))
        $id = ([BitConverter]::ToString($bytes) -replace '-', '').Substring(0, 20)
    } finally { $sha.Dispose() }
    $prefix = "ClaudeProxyOnly-Code-$id"
    @(
        @{ Name="$prefix-TCP-Low"; Protocol='TCP'; RemotePort="1-$($port - 1)"; Addresses=@('Any') },
        @{ Name="$prefix-TCP-High"; Protocol='TCP'; RemotePort="$($port + 1)-65535"; Addresses=@('Any') },
        @{ Name="$prefix-TCP-NonLoopback-v4"; Protocol='TCP'; RemotePort="$port"; Addresses=@('0.0.0.0-127.0.0.0','127.0.0.2-255.255.255.255') },
        @{ Name="$prefix-TCP-IPv6"; Protocol='TCP'; RemotePort="$port"; Addresses=@('::/1','8000::/1') },
        @{ Name="$prefix-UDP-All"; Protocol='UDP'; RemotePort='Any'; Addresses=@('Any') }
    )
}

function Test-ProgramRule($Spec, [string]$Path) {
    $rule = Get-NetFirewallRule -PolicyStore ActiveStore -Name $Spec.Name -ErrorAction SilentlyContinue
    if (-not $rule) { return $false }
    $application = $rule | Get-NetFirewallApplicationFilter
    $rulePort = $rule | Get-NetFirewallPortFilter
    $address = $rule | Get-NetFirewallAddressFilter
    $expectedProtocol = if ($Spec.Protocol -eq 'TCP') { '6' } else { '17' }
    return $application.Program -eq $Path -and $rule.Enabled.ToString() -eq 'True' -and
        $rule.Profile.ToString() -eq 'Any' -and $rule.Direction.ToString() -eq 'Outbound' -and
        $rule.Action.ToString() -eq 'Block' -and $rulePort.Protocol.ToString() -in @($Spec.Protocol, $expectedProtocol) -and
        (@($rulePort.RemotePort) -join ',') -eq $Spec.RemotePort -and
        ((@($address.RemoteAddress) | Sort-Object) -join ',') -eq (($Spec.Addresses | Sort-Object) -join ',')
}

function Assert-GuardListener {
    $listeners = @(Get-NetTCPConnection -State Listen -LocalPort $port -LocalAddress '127.0.0.1' -ErrorAction SilentlyContinue)
    $expected = Join-Path $guard 'bin\sing-box.exe'
    if ($listeners.Count -ne 1 -or (Get-Process -Id $listeners[0].OwningProcess -ErrorAction SilentlyContinue).Path -ne $expected) {
        throw 'Claude Proxy Guard is unavailable. Claude Code was not started.'
    }
    if (Get-NetFirewallProfile -PolicyStore ActiveStore | Where-Object { $_.Enabled.ToString() -ne 'True' }) {
        throw 'Windows Firewall is disabled for at least one profile. Claude Code was not started.'
    }
}

Assert-GuardListener
if ($Install) {
    if (-not $Programs -or $Program) { throw 'Specify the Claude Code executable paths to protect.' }
    $created = [Collections.Generic.List[string]]::new()
    try {
        foreach ($candidate in $Programs) {
            $target = Get-Item -LiteralPath $candidate
            if ($target.Name -ne 'claude.exe' -or $target.VersionInfo.ProductName -ne 'Claude Code') {
                throw "Expected a Claude Code executable: $candidate"
            }
            foreach ($spec in Get-ProgramRules $target.FullName) {
                if (Test-ProgramRule $spec $target.FullName) { continue }
                if (Get-NetFirewallRule -Name $spec.Name -ErrorAction SilentlyContinue) {
                    throw "Existing firewall rule differs: $($spec.Name)"
                }
                New-NetFirewallRule -Name $spec.Name -DisplayName $spec.Name -Group 'Claude Proxy Guard - Claude Code' `
                    -Enabled True -Profile Any -Direction Outbound -Action Block -Program $target.FullName `
                    -Protocol $spec.Protocol -RemotePort $spec.RemotePort -RemoteAddress $spec.Addresses | Out-Null
                $created.Add($spec.Name)
                if (-not (Test-ProgramRule $spec $target.FullName)) { throw "Could not verify firewall rule $($spec.Name)." }
            }
        }
    } catch {
        foreach ($ruleName in $created) { Remove-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue }
        throw
    }
    return
}

if (-not $Program -or $Programs) { throw 'Specify one Claude Code executable to verify.' }
$target = (Get-Item -LiteralPath $Program).FullName
foreach ($spec in Get-ProgramRules $target) {
    if (-not (Test-ProgramRule $spec $target)) {
        throw "Claude Code was not started. Missing or invalid Guard rule: $($spec.Name)."
    }
}
"http://127.0.0.1:$port"
