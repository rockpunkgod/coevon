#Requires -Version 7.4
# Private test profile, temporary Git repository, no model or user project.
param([Parameter(Mandatory)][string]$Desktop, [switch]$Probe, [switch]$Trace, [switch]$Boundary, [switch]$Native, [string]$IioSource)
$ErrorActionPreference = 'Stop'
if ($IioSource) { $Native = $true }
if ($Native) { $Boundary = $true }
$exe = (Resolve-Path -LiteralPath $Desktop).Path
$cli = Join-Path (Split-Path -Parent $exe) 'coevon.exe'
$work = [IO.Directory]::CreateTempSubdirectory('coevon-signals-').FullName
$repo = Join-Path $work 'shop'
$map = Join-Path $repo 'map.json'
$shot = Join-Path $work 'overlay.png'
[void][IO.Directory]::CreateDirectory($repo)
$code = @{
    'shop.tsx' = "function Buy(){return <button onClick={pay}>立即支付</button>}" + [Environment]::NewLine + "function pay(){return fetch('/api/checkout',{method:'POST'})}"
    'api.py' = @'
import asyncio
class App:
    def post(self, path):
        return lambda fn: fn
app = App()
@app.post("/api/checkout")
async def checkout(value):
    await asyncio.sleep(0)
    return save(value)
def save(amount):
    import sqlite3
    db = sqlite3.connect(":memory:")
    try:
        db.execute("CREATE TABLE orders (amount INTEGER)")
        db.execute("INSERT INTO orders VALUES (?)", (-amount,))
        return db.execute("SELECT amount FROM orders").fetchone()[0]
    finally:
        db.close()
'@
    'test_run.py' = "from api import checkout, asyncio" + [Environment]::NewLine + "for n in [-7, 0, 99999, None]: asyncio.run(checkout(n))"
    'repro.js' = @'
const flip = n => n == null ? undefined : -n;
async function total(value) { return flip(value); }
total(-7);
total(null);
'@
}
if ($Boundary) {
    if ($Probe -or $Trace) { throw 'Run -Boundary without manual probe switches' }
    $code.Remove('test_run.py')
    $code.Remove('repro.js')
    $changed = $code['api.py']
    $code['api.py'] = $changed.Replace('(-amount,)', '(amount,)')
}
if ($Native) {
    # Standalone arithmetic regression or an explicitly supplied old Linux driver.
    $arithmetic = @'
int rescale_process_offset(struct rescale *rescale, int scale_type,
    int scale, int scale2, int schan_off, int *val, int *val2) {
    long long unit = (scale_type == IIO_VAL_INT_PLUS_MICRO) ? MICRO : NANO;
    if (scale_type != IIO_VAL_INT_PLUS_MICRO && scale_type != IIO_VAL_INT_PLUS_NANO)
        unit = 1;
    *val = (rescale->offset * unit) / (scale * unit + scale2) + schan_off;
    return IIO_VAL_INT;
}
'@
    if ($IioSource) { $arithmetic = Get-Content -LiteralPath $IioSource -Raw }
    $code = @{
        'iio-rescale.c' = $arithmetic
        'gain.cpp' = 'static int ratio(int n,int d) { return n/d; }'
        'convert.rs' = 'fn amplify(x: i32, gain: i32) -> i32 { x*gain }'
    }
}
foreach ($f in $code.Keys) { [IO.File]::WriteAllText((Join-Path $repo $f), $code[$f]) }
$steps = [ordered]@{
    'shop.tsx:Buy' = '点击「立即支付」'
    'shop.tsx:pay' = '发送支付请求'
    'api.py:checkout' = '接收订单金额'
    'api.py:save' = '写入订单表'
}
if ($Native) {
    $steps = [ordered]@{
        'iio-rescale.c:rescale_process_offset' = '换算传感器偏移'
        'gain.cpp:ratio' = '计算增益比'
        'convert.rs:amplify' = '放大读数'
    }
}
$index = 0
$nodes = foreach ($item in $steps.Keys) {
    $index++
    @{id="A$index";title=$steps[$item];what=$item;code=@($item)}
}
$doc = @{schema=2;project='订单结算示例';repo=$repo;root='.';stages=@(@{id='A';name='支付';nodes=$nodes})}
if ($Native) { $doc.project = 'IIO 边界测试示例'; $doc.stages[0].name = '传感器换算' }
[IO.File]::WriteAllText($map, (ConvertTo-Json $doc -Depth 8))
git -C $repo init -q
git -C $repo -c core.autocrlf=false add .
git -C $repo -c user.name=fixture -c user.email=fixture@example.invalid -c commit.gpgSign=false commit -qm fixture
if ($LASTEXITCODE) { throw "Cannot prepare $work" }
if ($Boundary -and !$Native) {
    [IO.File]::WriteAllText("$repo/api.py", $changed)
    git -C $repo -c core.autocrlf=false add -- api.py
    git -C $repo -c user.name=fixture -c user.email=fixture@example.invalid -c commit.gpgSign=false commit -qm regression
    if ($LASTEXITCODE) { throw "Cannot commit regression in $work" }
}
& $cli --map $map --repo $repo check | Out-Null
if ($LASTEXITCODE) { throw "Invalid fixture map in $work" }
if ($Native) {
    $selected = '' | & $cli --map $map --repo $repo signals --step A1 --step A2 --step A3 | ConvertFrom-Json
    $watch = @($selected.nodes | Where-Object { $_.symbol -in 'rescale_process_offset','ratio','amplify' })
    $site = $watch | Where-Object symbol -eq 'rescale_process_offset' | Select-Object -First 1
    if ($watch.Count -ne 3 -or $site.steps -notcontains 'A1') { throw "Missing native steps in $work" }
} elseif ($Boundary) {
    $selected = '' | & $cli --map $map --repo $repo signals --step A3 --step A4 | ConvertFrom-Json
    $site = $selected.nodes | Where-Object symbol -eq 'checkout' | Select-Object -First 1
    if ($site.steps -notcontains 'A3') { throw "Missing checkout step in $work" }
}
if ($Probe) {
    foreach ($runtime in @('python','node')) {
        $entry, $query, $file = if ($runtime -eq 'python') { 'test_run.py','立即支付','api.py' } else { 'repro.js','flip','repro.js' }
        $result = $query | & $cli --map $map --repo $repo signals | ConvertFrom-Json
        $req = @{program=(Get-Command "$runtime.exe").Source; entry=$entry; targets=@($result.nodes | Where-Object { $_.file -eq $file -and $_.symbol } | Select-Object file,symbol,line)}
        $run = ($req | ConvertTo-Json -Depth 6 -Compress) | & $cli --map $map --repo $repo signal-probe --confirm --expected $result.revision | ConvertFrom-Json
        if (!$run.cleaned -or $run.limited -or $run.samples[0].output -ne 7) { throw "Missing $runtime probe results" }
        if ($runtime -eq 'python' -and ($run.success -or $run.samples.Count -ne 8 -or $run.samples[-1].exception -ne 'TypeError')) { throw 'Missing Python exception' }
        if ($runtime -eq 'node' -and (!$run.success -or $run.samples.Count -ne 4 -or $run.samples[-1].output.'$type' -ne 'undefined')) { throw 'Missing undefined' }
        if ((git -C $repo status --porcelain) -or @(git -C $repo worktree list).Count -ne 1) { throw 'Probe did not clean up' }
    }
}
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, WindowsBase
$seconds = if ($Native) { 35 } elseif ($Boundary) { 24 } elseif ($Probe) { 23 } else { 12 }
$settings = @{
    ARCHMAP_LANGUAGE='zh-CN'; ARCHMAP_SHOT_DELAY=($seconds * 1000).ToString()
    ARCHMAP_DESKTOP_STATE="$work\state\workspace.json"; ARCHMAP_DATA_DIR="$work\data"
    ARCHMAP_TASK_ROOT="$work\tasks"; ARCHMAP_ACTIVITY_ROOT="$work\activity"
    ARCHMAP_LEGACY_DATA_DIR="$work\legacy"; ARCHMAP_CLI=$null; ARCHMAP_HOST=$null
}
$argsList = @('--map', """$map""", '--repo', """$repo""", '--shot', """$shot""", '--size', '1440x900','--view','graph')
if ($Native) { $argsList += @('--select','A1,A2,A3') }
elseif ($Boundary) { $argsList += @('--select','A3,A4') }
$app = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru -Environment $settings -ArgumentList $argsList
$until = [DateTime]::UtcNow.AddSeconds($seconds)
do {
    $app.Refresh()
    if ($app.MainWindowHandle -ne [IntPtr]::Zero) { break }
    Start-Sleep -Milliseconds 100
} while (!$app.HasExited -and [DateTime]::UtcNow -lt $until)
if ($app.HasExited -or $app.MainWindowHandle -eq [IntPtr]::Zero -or $app.Path -ne $exe) { throw "Missing window for $work" }
$ae = [System.Windows.Automation.AutomationElement]
$window = $ae::FromHandle($app.MainWindowHandle)
if ($window.Current.ProcessId -ne $app.Id) { throw 'Unexpected window owner' }
function Wait-SignalControl([string]$Id, [switch]$AllowDisabled) {
    $condition = [System.Windows.Automation.PropertyCondition]::new($ae::AutomationIdProperty, $Id)
    do {
        $element = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
        if ($element -and ($AllowDisabled -or $element.Current.IsEnabled)) { return $element }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $until)
    throw "Missing $Id in $work"
}
$invoke = [System.Windows.Automation.InvokePattern]::Pattern
if ($Boundary) {
    (Wait-SignalControl 'SelectionBoundary').GetCurrentPattern($invoke).Invoke()
    $toggle = [System.Windows.Automation.TogglePattern]::Pattern
    $ids = if ($Native) { $watch | ForEach-Object { "BoundaryWatch-$($_.file)-$($_.line)" } }
        else { "BoundaryWatch-api.py-6","BoundaryWatch-api.py-10" }
    foreach ($controlId in $ids) {
        $control = Wait-SignalControl $controlId
        if ($control.GetCurrentPattern($toggle).Current.ToggleState -ne 'On') { throw 'Missing selection' }
    }
    # Exercise the offline generator. Never use the operator's model account.
    $agent = (Wait-SignalControl 'BoundaryAgent' -AllowDisabled).GetCurrentPattern($toggle)
    if ($agent.Current.ToggleState -eq 'On') { $agent.Toggle() }
    if ($agent.Current.ToggleState -ne 'Off') { throw 'Agent was not disabled' }
    (Wait-SignalControl 'BoundaryRun').GetCurrentPattern($invoke).Invoke()
    $summary = (Wait-SignalControl 'BoundaryOutcome').Current.Name
    $detail = (Wait-SignalControl "BoundaryFirst-$($site.id)").Current.Name
    if ($Native) {
        if ($summary -notmatch '失败 [1-9]\d* .*未运行 0' -or $summary -match '跳过函数' -or
            $detail -notmatch 'IIO\s+-1\.5\s+预期\s+-3\s+实际\s+-11') { throw "Unexpected native outcomes $summary $detail in $work" }
    } else {
        if ($summary -notmatch '通过 2 .*失败 12 .*待核对 0 .*未运行 0') { throw "Unexpected results $summary in $work" }
        if ($detail -notmatch '输入\s+\{\s*"value"\s*:\s*-1\s*\}\s+预期\s+-1\s+实际\s+1') { throw "Unexpected node outcome $detail in $work" }
    }
    if ((git -C $repo status --porcelain) -or @(git -C $repo worktree list).Count -ne 1) { throw 'Boundary worktree left behind' }
} else {
    (Wait-SignalControl 'SignalsBtn').GetCurrentPattern($invoke).Invoke()
    $field = (Wait-SignalControl 'SignalsInput').GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
    if ($Trace) {
        $field.SetValue(@'
    Traceback (most recent call last):
      File "api.py", line 9, in checkout
      File "site-packages/framework.py", line 21, in run
      File "api.py", line 15, in save
    TypeError: bad operand type for unary -
'@)
    } else { $field.SetValue('立即支付') }
    (Wait-SignalControl 'SignalsFind').GetCurrentPattern($invoke).Invoke()
    $pin = Wait-SignalControl 'SignalsPin'
    if ($pin.Current.Name -notmatch '4' -or $field.Current.Value.Length -ne 0) { throw "Unexpected path in $work" }
    if ($Probe) {
        (Wait-SignalControl 'SignalsProbe').GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
        foreach ($line in 6,10) {
            (Wait-SignalControl "SignalsWatch-api.py-$line").GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
        }
        $value = [System.Windows.Automation.ValuePattern]::Pattern
        (Wait-SignalControl 'SignalsProgram').GetCurrentPattern($value).SetValue((Get-Command python.exe).Source)
        (Wait-SignalControl 'SignalsEntry').GetCurrentPattern($value).SetValue('test_run.py')
        (Wait-SignalControl 'SignalsRun').GetCurrentPattern($invoke).Invoke()
        if ((Wait-SignalControl 'SignalsOutcome').Current.Name -notmatch '8') { throw "Unexpected runtime sample count in $work" }
        $pin = Wait-SignalControl 'SignalsPin'
    }
    $pin.GetCurrentPattern($invoke).Invoke()
}
# The desktop may minimize the test window while running a sandboxed child.
# A minimized WinUI window produces a tiny blank PNG with a successful exit.
$pattern = $window.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern)
if ($pattern.Current.WindowVisualState -eq [System.Windows.Automation.WindowVisualState]::Minimized) {
    $pattern.SetWindowVisualState([System.Windows.Automation.WindowVisualState]::Normal)
}
if (!$app.WaitForExit(43000) -or $app.ExitCode -ne 0 -or !(Test-Path -LiteralPath $shot)) { throw "Missing screenshot in $work" }
if ((Get-Item -LiteralPath $shot).Length -lt 4096) { throw "Blank or minimized screenshot in $work" }
Write-Output $shot
