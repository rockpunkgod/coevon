[CmdletBinding()]
param([switch]$Install)

$ErrorActionPreference = 'Stop'
$guardRoot = Join-Path ([IO.Path]::GetPathRoot([Environment]::SystemDirectory)) 'ProgramData\ClaudeProxyGuard'
$config = Get-Content -LiteralPath (Join-Path $guardRoot 'config.json') -Raw | ConvertFrom-Json
$inbound = @($config.inbounds | Where-Object { $_.tag -eq 'claude-proxy-in' -and $_.type -eq 'mixed' -and $_.listen -eq '127.0.0.1' })
if ($inbound.Count -ne 1 -or [int]$inbound[0].listen_port -notin 2..65534) { throw 'Invalid Guard loopback listener.' }
$port = [int]$inbound[0].listen_port
$proxyUrl = "http://127.0.0.1:$port"
$registryPath = 'HKLM:\SOFTWARE\Policies\Claude'
$serviceName = 'CoworkVMService'
$group = 'Claude Proxy Guard - Cowork VM'
$service = Get-CimInstance Win32_Service -Filter "Name='$serviceName'"
if (-not $service -or $service.PathName -notmatch '^"?(?<exe>[^"]*\\cowork-svc\.exe)"?(?:\s|$)') { throw 'Expected Claude Cowork VM service was not found.' }
$exe = $Matches.exe
if (-not (Test-Path -LiteralPath $exe -PathType Leaf) -or $exe -notmatch '\\WindowsApps\\Claude_[^\\]+\\app\\resources\\cowork-svc\.exe$') {
    throw 'Cowork VM service is not the expected Claude package binary.'
}

# The Windows Cowork service relays guest packets from the gVisor network stack.
# Bind persistent rules to its service SID and an additional set to the installed executable.
$specs = @(
    @{ Suffix='External-v4'; Protocol='Any'; Ports='Any'; Addresses=@('0.0.0.0-127.0.0.0','127.0.0.2-255.255.255.255') },
    @{ Suffix='All-v6'; Protocol='Any'; Ports='Any'; Addresses=@('::/1','8000::/1') },
    @{ Suffix='Loopback-TCP-Low'; Protocol='TCP'; Ports="1-$($port - 1)"; Addresses=@('127.0.0.1') },
    @{ Suffix='Loopback-TCP-High'; Protocol='TCP'; Ports="$($port + 1)-65535"; Addresses=@('127.0.0.1') },
    @{ Suffix='Loopback-UDP'; Protocol='UDP'; Ports='Any'; Addresses=@('127.0.0.1') }
)
$sha = [Security.Cryptography.SHA256]::Create()
try {
    $pathBytes = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($exe.ToLowerInvariant()))
    $pathKey = ([BitConverter]::ToString($pathBytes) -replace '-', '').Substring(0,16)
} finally { $sha.Dispose() }
$scopes = @(
    @{ Key='Service'; Filter=@{Service=$serviceName} },
    @{ Key="Program-$pathKey"; Filter=@{Program=$exe} }
)

function Test-CoworkRule($Name, $Spec, $Scope) {
    $rule = Get-NetFirewallRule -PolicyStore ActiveStore -Name $Name -ErrorAction SilentlyContinue
    if (-not $rule -or $rule.Direction.ToString() -ne 'Outbound' -or $rule.Action.ToString() -ne 'Block' -or
        $rule.Enabled.ToString() -ne 'True' -or $rule.Profile.ToString() -ne 'Any') { return $false }
    $addresses = @((($rule | Get-NetFirewallAddressFilter).RemoteAddress) | Sort-Object)
    $transport = $rule | Get-NetFirewallPortFilter
    if (($addresses -join ',') -ne (($Spec.Addresses | Sort-Object) -join ',') -or
        (@($transport.RemotePort) -join ',') -ne $Spec.Ports -or $transport.Protocol.ToString() -ne $Spec.Protocol) { return $false }
    if ($Scope.Filter.Service) { return ($rule | Get-NetFirewallServiceFilter).Service -eq $serviceName }
    return ($rule | Get-NetFirewallApplicationFilter).Program -eq $exe
}

if (Get-NetFirewallProfile -PolicyStore ActiveStore | Where-Object { $_.Enabled.ToString() -ne 'True' }) {
    throw 'Windows Firewall is disabled for one or more profiles.'
}
$policy = Get-ItemProperty -LiteralPath $registryPath -ErrorAction SilentlyContinue
$userPolicy = Get-ItemProperty -LiteralPath 'HKCU:\SOFTWARE\Policies\Claude' -ErrorAction SilentlyContinue
if ($policy.egressProxyPacUrl -or $userPolicy.egressProxyPacUrl -or
    ($policy.egressProxyUrl -and $policy.egressProxyUrl -ne $proxyUrl) -or
    ($userPolicy.egressProxyUrl -and $userPolicy.egressProxyUrl -ne $proxyUrl)) {
    throw 'A conflicting managed Claude proxy policy is already configured.'
}
$created = [Collections.Generic.List[string]]::new()
try {
    foreach ($scope in $scopes) {
        foreach ($spec in $specs) {
            $name = "ClaudeProxyOnly-Cowork-$($scope.Key)-$($spec.Suffix)"
            if (Test-CoworkRule $name $spec $scope) { continue }
            if (-not $Install -or (Get-NetFirewallRule -Name $name -ErrorAction SilentlyContinue)) { throw "Missing or invalid rule: $name" }
            $filter = $scope.Filter
            New-NetFirewallRule -Name $name -DisplayName $name -Group $group -Enabled True -Direction Outbound -Action Block -Profile Any `
                -Protocol $spec.Protocol -RemotePort $spec.Ports -RemoteAddress $spec.Addresses @filter | Out-Null
            $created.Add($name)
            if (-not (Test-CoworkRule $name $spec $scope)) { throw "Firewall rule did not verify: $name" }
        }
    }
    if ($Install -and $policy.egressProxyUrl -ne $proxyUrl) {
        if (-not (Test-Path -LiteralPath $registryPath)) { New-Item -Path $registryPath -Force | Out-Null }
        New-ItemProperty -LiteralPath $registryPath -Name 'egressProxyUrl' -Value $proxyUrl -PropertyType String -Force | Out-Null
    }
    if ((Get-ItemPropertyValue -LiteralPath $registryPath -Name 'egressProxyUrl') -ne $proxyUrl) { throw 'Cowork proxy pin did not verify.' }
} catch {
    foreach ($name in $created) { Remove-NetFirewallRule -Name $name -ErrorAction SilentlyContinue }
    throw
}
"Cowork VM service guarded: $serviceName; pinned proxy: $proxyUrl"
