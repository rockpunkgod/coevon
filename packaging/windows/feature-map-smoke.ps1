#Requires -Version 7.4
# Exercise a published, unpackaged WinUI build. No installation, personal configuration,
# model call or user checkout. Leave the isolated fixture and screenshot for inspection.
param([Parameter(Mandatory)][string]$Desktop)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, WindowsBase
$exe = (Resolve-Path -LiteralPath $Desktop).Path
foreach ($binary in 'coevon-desktop.exe', 'coevon.exe', 'coevon-host.exe') {
    if (!(Test-Path -LiteralPath (Join-Path (Split-Path -Parent $exe) $binary) -PathType Leaf)) {
        throw "Missing preview binary $binary"
    }
}
if ([IO.Path]::GetFileName($exe) -ne 'coevon-desktop.exe') { throw 'Expected coevon-desktop.exe' }
$work = [IO.Directory]::CreateTempSubdirectory('coevon-guide-').FullName
$repo = Join-Path $work 'shop project'
$map = Join-Path $work 'shop.json'
$shot = Join-Path $work 'desktop.png'
$files = [ordered]@{
    'app/checkout/page.tsx' = "import Pay from '../../components/Pay'; export default function Checkout() {return <Pay/>}"
    'components/Pay.tsx' = "export default function Pay() {return fetch('/api/orders', {method:'POST'})}"
    'api/orders.py' = "@app.post('/api/orders')" + [Environment]::NewLine + 'def order(): pass'
    'api/refunds.py' = "@app.post('/api/refunds')" + [Environment]::NewLine + 'def refund(): pass'
}
$nodes = foreach ($file in $files.Keys) {
    $path = Join-Path $repo $file
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path))
    [IO.File]::WriteAllText($path, $files[$file])
    $name = [IO.Path]::GetFileNameWithoutExtension($file)
    @{ id = $name; title = $name; what = $name; code = @($file) }
}
$shared = 'fn total() {} fn tax() {}'
[IO.File]::WriteAllText((Join-Path $repo 'amount.rs'), $shared)
$doc = @{
    schema = 2; project = 'Shop'; repo = $repo; root = '.'; draft = @{ by = 'code' }
    stages = @(
        @{ id = 'A'; name = 'Shopping'; nodes = $nodes }
        @{ id = 'B'; name = 'Amount'; nodes = @(@{ id = 'total'; title = 'Total'; code = @('amount.rs:total') }) }
        @{ id = 'C'; name = 'Tax'; nodes = @(@{ id = 'tax'; title = 'Tax'; code = @('amount.rs:tax') }) }
    )
}
[IO.File]::WriteAllText($map, (ConvertTo-Json $doc -Depth 8))
# A detected tool profile, without installing or starting an editor.
[void][IO.Directory]::CreateDirectory("$work\codex")
$profileSettings = @{
    CODEX_HOME = "$work\codex"
    ARCHMAP_LANGUAGE = 'zh-CN'; ARCHMAP_SHOT_DELAY = '18000'
    ARCHMAP_DESKTOP_STATE = "$work\state\workspace.json"; ARCHMAP_DATA_DIR = "$work\data"
    ARCHMAP_TASK_ROOT = "$work\tasks"; ARCHMAP_ACTIVITY_ROOT = "$work\activity"
    ARCHMAP_LEGACY_DATA_DIR = "$work\legacy"; ARCHMAP_CLI = $null; ARCHMAP_HOST = $null
    ARCHMAP_CBM = $null; COEVON_CBM = $null; ARCHMAP_EXTENSIONS = $null
}
$ae = [System.Windows.Automation.AutomationElement]
$desc = [System.Windows.Automation.TreeScope]::Descendants
$toggle = [System.Windows.Automation.TogglePattern]::Pattern
$invoke = [System.Windows.Automation.InvokePattern]::Pattern
$until = [DateTime]::UtcNow.AddSeconds(17)
function Wait-GuideElement([string]$Id, [bool]$Enabled = $false) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($ae::AutomationIdProperty, $Id)
    do {
        $element = $window.FindFirst($desc, $condition)
        if ($element -and (!$Enabled -or $element.Current.IsEnabled)) { return $element }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $until)
    throw "Missing control $Id in fixture $work"
}
function Switch-GuideChoice([string]$Id) {
    (Wait-GuideElement $Id $true).GetCurrentPattern($toggle).Toggle()
}
function Invoke-GuideButton([string]$Id, [string]$Label) {
    # The confirmation reuses the previous dialog's button IDs during the transition.
    do {
        $button = Wait-GuideElement $Id $true
        # Kit.Working retains keyboard focus and stays enabled until the CLI returns.
        if ($button.Current.Name -eq $Label -and !$button.Current.ItemStatus) {
            $button.GetCurrentPattern($invoke).Invoke()
            return
        }
        Start-Sleep -Milliseconds 75
    } while ([DateTime]::UtcNow -lt $until)
    throw "Expected $Label in $work"
}
function Wait-GuideSetup([string]$Relative, [bool]$Present) {
    $path = Join-Path $repo $Relative
    do {
        if ((Test-Path -LiteralPath $path) -eq $Present) { return }
        Start-Sleep -Milliseconds 75
    } while ([DateTime]::UtcNow -lt $until)
    throw "Unexpected setup state for $path"
}
function Wait-GuideCheck([string]$Text) {
    do {
        $row = Wait-GuideElement 'GuideDiagnostic-1'
        if ($row.Current.Name.Contains($Text)) { return $row }
        Start-Sleep -Milliseconds 75
    } while ([DateTime]::UtcNow -lt $until)
    throw "Did not find '$Text' in $($row.Current.Name)"
}
function Wait-GuideCards([string[]]$Expected) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($ae::IsTogglePatternAvailableProperty, $true)
    do {
        $visible = @($window.FindAll($desc, $condition) | ForEach-Object { $_.Current.AutomationId } |
            Where-Object { $_ -like 'GuideSelect-*' })
        if (($visible -join '|') -ceq ($Expected -join '|')) { return }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $until)
    throw "Unexpected feature cards $visible, expected $Expected"
}

function Start-GuideWindow([string]$MapPath, [string]$Capture, [switch]$Diagnose) {
    $arguments = @('--map', """$MapPath""", '--repo', """$repo""", '--shot', """$Capture""", '--size', '1440x900')
    if ($Diagnose) { $arguments += '--view', 'diagnose' }
    $app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru -Environment $profileSettings -ArgumentList $arguments
    do {
        $app.Refresh()
        if ($app.MainWindowHandle -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 100
    } while (!$app.HasExited -and [DateTime]::UtcNow -lt $until)
    if ($app.HasExited -or $app.MainWindowHandle -eq [IntPtr]::Zero -or $app.Path -ne $exe) { throw "Missing window for $work" }
    $window = $ae::FromHandle($app.MainWindowHandle)
    if ($window.Current.ProcessId -ne $app.Id) { throw 'Unexpected window owner' }
    return $app, $window
}

# Deliberately omit --view to verify the default. UIA is scoped to our own process.
$app, $window = Start-GuideWindow $map $shot

foreach ($file in $files.Keys) {
    $button = Wait-GuideElement "GuideSelect-file:$file"
    if ($button.GetCurrentPattern($toggle).Current.ToggleState -ne 'Off') { throw "Initially unlocked $file" }
}
if ((Wait-GuideElement 'GuideTry').Current.IsEnabled -or (Wait-GuideElement 'GuideUndo').Current.IsEnabled) {
    throw 'A new project must not offer an unscoped trial or undo'
}
$goal = Wait-GuideElement 'GuideGoal'
$goal.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue('Show a single receipt')
Switch-GuideChoice 'GuideSelect-stage:B'
if ((Wait-GuideElement 'GuideSelect-stage:B').Current.Name -notmatch '仍锁定' -or (Wait-GuideElement 'GuideTry').Current.IsEnabled) {
    throw 'A shared file cannot turn green when a co-owner is locked'
}
Switch-GuideChoice 'GuideSelect-stage:C'
$null = Wait-GuideElement 'GuideTry' $true
if ((Wait-GuideElement 'GuideSelect-stage:B').Current.Name -notmatch '可改') { throw 'Shared owner did not refresh' }
Switch-GuideChoice 'GuideFilterSelected'
Wait-GuideCards @('GuideSelect-stage:B','GuideSelect-stage:C')
Switch-GuideChoice 'GuideSelect-stage:C'
Wait-GuideCards @('GuideSelect-stage:B')
if ((Wait-GuideElement 'GuideTry').Current.IsEnabled) { throw 'Shared file still allowed after revocation' }
Switch-GuideChoice 'GuideSelect-stage:B'
Switch-GuideChoice 'GuideSelect-file:api/orders.py'
$null = Wait-GuideElement 'GuideTry' $true
foreach ($file in $files.Keys) {
    $button = Wait-GuideElement "GuideSelect-file:$file"
    $allowed = $button.GetCurrentPattern($toggle).Current.ToggleState -eq 'On'
    if ($allowed -ne ($file -eq 'api/orders.py')) { throw "Unexpected scope for $file" }
}
$labels = $window.FindAll($desc, [System.Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name }
if (!($labels -match '可能影响.*结账页面.*支付') -or ($labels -match '可能影响.*退款')) { throw 'Wrong impact list' }
Switch-GuideChoice 'GuideFilterImpact'
Wait-GuideCards @('GuideSelect-file:app/checkout/page.tsx','GuideSelect-file:components/Pay.tsx','GuideSelect-file:api/orders.py')
foreach ($file in 'app/checkout/page.tsx','components/Pay.tsx') {
    if ((Wait-GuideElement "GuideSelect-file:$file").GetCurrentPattern($toggle).Current.ToggleState -ne 'Off') {
        throw "Impact view unlocked $file"
    }
}
Switch-GuideChoice 'GuideFilterSelected'
Wait-GuideCards @('GuideSelect-file:api/orders.py')
# Opening the project guide and reading its details grants no permissions.
(Wait-GuideElement 'GuideEditors' $true).GetCurrentPattern($invoke).Invoke()
if ((Wait-GuideElement 'GuideEditorProtect' $true).GetCurrentPattern($toggle).Current.ToggleState -ne 'Off') {
    throw 'Direct edits must be an explicit choice'
}
(Wait-GuideElement 'GuideEditorDetails').GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
if ((Wait-GuideElement 'GuideEditorMcp').GetCurrentPattern($toggle).Current.ToggleState -ne 'Off') {
    throw 'MCP must be an explicit choice'
}
(Wait-GuideElement 'CloseButton' $true).GetCurrentPattern($invoke).Invoke()
$dialog = [System.Windows.Automation.PropertyCondition]::new($ae::AutomationIdProperty, 'GuideEditorProtect')
while ($window.FindFirst($desc, $dialog) -and [DateTime]::UtcNow -lt $until) { Start-Sleep -Milliseconds 75 }
$null = Wait-GuideElement 'GuideEditors' $true
foreach ($path in 'AGENTS.md','CLAUDE.md','.coevon/local/cli.json','.codex/hooks.json','.codex/config.toml') {
    if (Test-Path -LiteralPath (Join-Path $repo $path)) { throw "Cancel created $path" }
}
# Exercise the desktop's actual selection and external map, without opening an editor.
Invoke-GuideButton 'GuideEditors' '连接 AI 工具'
Switch-GuideChoice 'GuideEditorProtect'
Invoke-GuideButton 'PrimaryButton' '配置本项目'
Wait-GuideSetup '.codex/hooks.json' $true
Wait-GuideSetup '.coevon/local/cli.json' $true
$null = Wait-GuideElement 'GuideEditors' $true
foreach ($path in '.codex/config.toml','.mcp.json','.cursor/mcp.json') {
    if (Test-Path -LiteralPath (Join-Path $repo $path)) { throw "Unexpected MCP connection $path" }
}
$cli = Join-Path (Split-Path -Parent $exe) 'coevon.exe'
$guard = @('--repo',$repo,'--map',$map,'guard','--activity-root',$profileSettings.ARCHMAP_ACTIVITY_ROOT,'--file')
& {
    $PSNativeCommandUseErrorActionPreference = $false
    $denied = & $cli @guard 'api/refunds.py' 2>&1
    if ($LASTEXITCODE -ne 2 -or $denied.Count -ne 2) { throw 'Unselected file should be blocked' }
    $allowed = & $cli @guard 'api/orders.py' 2>&1
    if ($LASTEXITCODE -ne 0 -or $allowed) { throw 'Selected file should pass silently' }
}
Invoke-GuideButton 'GuideEditors' '连接 AI 工具'
Invoke-GuideButton 'SecondaryButton' '解除保护'
Invoke-GuideButton 'PrimaryButton' '解除保护'
Wait-GuideSetup '.codex/hooks.json' $false
Wait-GuideSetup 'AGENTS.md' $true
Invoke-GuideButton 'GuideEditors' '连接 AI 工具'
Invoke-GuideButton 'SecondaryButton' '移除指引'
Invoke-GuideButton 'PrimaryButton' '移除指引'
Wait-GuideSetup '.coevon/local/cli.json' $false
Wait-GuideSetup 'AGENTS.md' $false
# Only this script changes the isolated endpoint. Re-read the same map twice
# and check that a wrong method is detected, then clears without granting more.
(Wait-GuideElement 'GuideDiagnostics' $true).GetCurrentPattern($invoke).Invoke()
$search = Wait-GuideElement 'GuideDiagnosticSearch' $true
$search.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue('orders')
$null = Wait-GuideCheck '请求能对上'
$endpoint = Join-Path $repo 'api/orders.py'
try {
    [IO.File]::WriteAllText($endpoint, $files['api/orders.py'].Replace('@app.post', '@app.get'))
    (Wait-GuideElement 'GuideDiagnosticRefresh' $true).GetCurrentPattern($invoke).Invoke()
    $mismatch = Wait-GuideCheck 'GET'
    if (!$mismatch.Current.Name.Contains('POST /api/orders')) { throw 'Lost the original HTTP method' }
    $mismatch.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
} finally {
    [IO.File]::WriteAllText($endpoint, $files['api/orders.py'])
}
(Wait-GuideElement 'GuideDiagnosticRefresh' $true).GetCurrentPattern($invoke).Invoke()
$null = Wait-GuideCheck '请求能对上'
(Wait-GuideElement 'CloseButton' $true).GetCurrentPattern($invoke).Invoke()
Wait-GuideCards @('GuideSelect-file:api/orders.py')
if ((Wait-GuideElement 'GuideSelect-file:api/orders.py').GetCurrentPattern($toggle).Current.ToggleState -ne 'On') {
    throw 'Refreshing diagnostics changed the selection'
}
if ($goal.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value -ne 'Show a single receipt') {
    throw 'Changing filters lost the goal'
}
$inspect = Wait-GuideElement 'GuideDetails-file:api/orders.py'
$inspect.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
$homeTab = Wait-GuideElement 'GuideHome'
$selection = $homeTab.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern)
while ($selection.Current.IsSelected -and [DateTime]::UtcNow -lt $until) { Start-Sleep -Milliseconds 100 }
if ($selection.Current.IsSelected) { throw 'Details did not enter the expert view' }
if (!$app.WaitForExit(25000) -or $app.ExitCode -ne 0 -or !(Test-Path -LiteralPath $shot)) { throw "Preview failed in $work" }

# With only two file anchors the check can finish before Root.Loaded.
# Its dialog must appear without a click.
$quick = Join-Path $work 'quick.json'
$direct = Join-Path $work 'check.png'
$doc.stages = @($doc.stages[0])
$doc.stages[0].nodes = @($nodes[1], $nodes[2])
[IO.File]::WriteAllText($quick, (ConvertTo-Json $doc -Depth 8))
$profileSettings.ARCHMAP_SHOT_DELAY = '8000'
$until = [DateTime]::UtcNow.AddSeconds(9)
$app, $window = Start-GuideWindow $quick $direct -Diagnose
$null = Wait-GuideElement 'GuideDiagnosticSearch' $true
$null = Wait-GuideCheck 'POST /api/orders'
(Wait-GuideElement 'GuideTraceOpen' $true).GetCurrentPattern($invoke).Invoke()
$text = (Wait-GuideElement 'GuideTraceInput').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
$text.SetValue("File ""api/orders.py"", line 2, in order" + [Environment]::NewLine + "at Pay (components/Pay.tsx:1:9)")
(Wait-GuideElement 'GuideTraceFind' $true).GetCurrentPattern($invoke).Invoke()
$null = Wait-GuideElement 'GuideTraceLocation-2' $true
if ($text.Current.Value.Length -ne 0) { throw 'Trace text was not cleared' }
if ((Wait-GuideElement 'GuideTraceLocation-1').Current.Name -notmatch 'api/orders\.py · 2') { throw 'Wrong project location' }
(Wait-GuideElement 'GuideTraceBack' $true).GetCurrentPattern($invoke).Invoke()
$null = Wait-GuideCheck 'POST /api/orders'
if (!$app.WaitForExit(18000) -or $app.ExitCode -ne 0 -or !(Test-Path -LiteralPath $direct)) { throw "Startup check failed in $work" }
foreach ($file in $files.Keys) {
    if ([IO.File]::ReadAllText((Join-Path $repo $file)) -cne $files[$file]) { throw "Source changed: $file" }
}
if ([IO.File]::ReadAllText((Join-Path $repo 'amount.rs')) -cne $shared) { throw 'Shared source changed' }
Write-Output "PASS feature map, shared locks, scope, impact, filters, setup defaults, cancellation, protected edits, removal, diagnosis, recheck, details, direct startup and error locations. Screenshots $shot $direct"
