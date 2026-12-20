#Requires -Version 7.4
# Exercise a published, unpackaged WinUI build. No installation, editor configuration,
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
$doc = @{
    schema = 2; project = 'Shop'; repo = $repo; root = '.'; draft = @{ by = 'code' }
    stages = @(@{ id = 'A'; name = 'Shopping'; nodes = $nodes })
}
[IO.File]::WriteAllText($map, (ConvertTo-Json $doc -Depth 8))
$profileSettings = @{
    ARCHMAP_LANGUAGE = 'zh-CN'; ARCHMAP_SHOT_DELAY = '14000'
    ARCHMAP_DESKTOP_STATE = "$work\state\workspace.json"; ARCHMAP_DATA_DIR = "$work\data"
    ARCHMAP_TASK_ROOT = "$work\tasks"; ARCHMAP_ACTIVITY_ROOT = "$work\activity"
    ARCHMAP_LEGACY_DATA_DIR = "$work\legacy"; ARCHMAP_CLI = $null; ARCHMAP_HOST = $null
    ARCHMAP_CBM = $null; COEVON_CBM = $null; ARCHMAP_EXTENSIONS = $null
}
$ae = [System.Windows.Automation.AutomationElement]
$desc = [System.Windows.Automation.TreeScope]::Descendants
$toggle = [System.Windows.Automation.TogglePattern]::Pattern
$until = [DateTime]::UtcNow.AddSeconds(13)
function Wait-GuideElement([string]$Id, [bool]$Enabled = $false) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($ae::AutomationIdProperty, $Id)
    do {
        $element = $window.FindFirst($desc, $condition)
        if ($element -and (!$Enabled -or $element.Current.IsEnabled)) { return $element }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $until)
    throw "Missing control $Id in fixture $work"
}

# Deliberately omit --view to verify the default. UIA is scoped to our own process.
$app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru -Environment $profileSettings -ArgumentList @(
    '--map', """$map""", '--repo', """$repo""", '--shot', """$shot""", '--size', '1440x900'
)
do {
    $app.Refresh()
    if ($app.MainWindowHandle -ne [IntPtr]::Zero) { break }
    Start-Sleep -Milliseconds 100
} while (!$app.HasExited -and [DateTime]::UtcNow -lt $until)
if ($app.HasExited -or $app.MainWindowHandle -eq [IntPtr]::Zero -or $app.Path -ne $exe) { throw "Missing window for $work" }
$window = $ae::FromHandle($app.MainWindowHandle)
if ($window.Current.ProcessId -ne $app.Id) { throw 'Unexpected window owner' }

foreach ($file in $files.Keys) {
    $button = Wait-GuideElement "GuideSelect-file:$file"
    if ($button.GetCurrentPattern($toggle).Current.ToggleState -ne 'Off') { throw "Initially unlocked $file" }
}
if ((Wait-GuideElement 'GuideTry').Current.IsEnabled -or (Wait-GuideElement 'GuideUndo').Current.IsEnabled) {
    throw 'A new project must not offer an unscoped trial or undo'
}
$order = Wait-GuideElement 'GuideSelect-file:api/orders.py'
$order.GetCurrentPattern($toggle).Toggle()
$goal = Wait-GuideElement 'GuideGoal'
$goal.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).SetValue('Show a single receipt')
$null = Wait-GuideElement 'GuideTry' $true
foreach ($file in $files.Keys) {
    $button = Wait-GuideElement "GuideSelect-file:$file"
    $allowed = $button.GetCurrentPattern($toggle).Current.ToggleState -eq 'On'
    if ($allowed -ne ($file -eq 'api/orders.py')) { throw "Unexpected scope for $file" }
}
$labels = $window.FindAll($desc, [System.Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name }
if (!($labels -match '可能影响.*结账页面.*支付') -or ($labels -match '可能影响.*退款')) { throw 'Wrong impact list' }
$inspect = Wait-GuideElement 'GuideDetails-file:api/orders.py'
$inspect.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
$homeTab = Wait-GuideElement 'GuideHome'
$selection = $homeTab.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern)
while ($selection.Current.IsSelected -and [DateTime]::UtcNow -lt $until) { Start-Sleep -Milliseconds 100 }
if ($selection.Current.IsSelected) { throw 'Details did not enter the expert view' }
if (!$app.WaitForExit(25000) -or $app.ExitCode -ne 0 -or !(Test-Path -LiteralPath $shot)) { throw "Preview failed in $work" }
foreach ($file in $files.Keys) {
    if ([IO.File]::ReadAllText((Join-Path $repo $file)) -cne $files[$file]) { throw "Source changed: $file" }
}
Write-Output "PASS feature map, locked scope, impact, details. Screenshot $shot"
