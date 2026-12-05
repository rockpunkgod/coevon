param([Parameter(Mandatory)][string]$Manager,
      [Parameter(Mandatory)][string]$ExpectedExecutable,
      [Parameter(Mandatory)][string]$FixtureMap)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes,WindowsBase
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class FixtureWindow {
 [DllImport("kernel32",SetLastError=true)] public static extern IntPtr OpenProcess(uint access,bool inherit,uint pid);
 [DllImport("kernel32",SetLastError=true)] public static extern bool GetExitCodeProcess(IntPtr proc,out uint code);
 [DllImport("kernel32")] public static extern bool CloseHandle(IntPtr proc);
 public delegate bool Visitor(IntPtr h, IntPtr l);
 [DllImport("user32")] static extern bool EnumWindows(Visitor cb,IntPtr l);
 [DllImport("user32")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);
 [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h,StringBuilder text,int n);
 [DllImport("user32",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder text,int n);
 [DllImport("user32",CharSet=CharSet.Unicode)] public static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
 public static IntPtr Find(uint processId) {
  IntPtr found=IntPtr.Zero;
  EnumWindows((h,l)=>{ uint p; GetWindowThreadProcessId(h,out p);
   if(p!=processId || !IsWindowVisible(h)) return true;
   var cls=new StringBuilder(128);var text=new StringBuilder(512);
   GetClassName(h,cls,cls.Capacity);GetWindowText(h,text,text.Capacity);
   if(cls.ToString()!="WinUIDesktopWin32WindowClass" || !text.ToString().Contains("\u67b6\u6784\u5730\u56fe"))return true;
   found=h;return false;
  },IntPtr.Zero);return found;
 }

}
"@
$fixture=Get-Content -LiteralPath $FixtureMap -Raw -Encoding UTF8 | ConvertFrom-Json
$selected=[string]($fixture.stages | ForEach-Object { $_.nodes } | Select-Object -First 1).id
if([string]::IsNullOrWhiteSpace($selected)){throw 'Fixture requires one business ID'}
if([string]::IsNullOrWhiteSpace($env:ARCHMAP_DESKTOP_STATE) -or (Test-Path -LiteralPath $env:ARCHMAP_DESKTOP_STATE)){throw 'A fresh private workspace state path is required by this rehearsal'}
$windowData=Join-Path (Split-Path -Parent $env:ARCHMAP_DESKTOP_STATE) 'window'
if(Test-Path -LiteralPath $windowData){throw 'A fresh private window data path is required by this rehearsal'}
$windowTitle=-join([char[]](0x67b6,0x6784,0x5730,0x56fe))
$expected=(Get-Item -LiteralPath $ExpectedExecutable).FullName
$priorIds=@(Get-Process -Name archmap-desktop -ErrorAction SilentlyContinue | Where-Object Path -eq $expected | Select-Object -ExpandProperty Id)
$owned=$null
$nativeProcess=[intptr]::Zero
try {
 & $Manager launch -- --map $FixtureMap --select $selected
 if ($LASTEXITCODE -ne 0) { throw "Installed launcher exited with $LASTEXITCODE" }
 $deadline=[DateTime]::UtcNow.AddSeconds(16)
 $handle=[intptr]::Zero
 do {
  $owned=Get-Process -Name archmap-desktop -ErrorAction SilentlyContinue |
   Where-Object {$_.Path -eq $expected -and $_.Id -notin $priorIds} | Select-Object -First 1
  if($owned) { $handle=[FixtureWindow]::Find($owned.Id) }
  if($handle -ne [intptr]::Zero){break}
  Start-Sleep -Milliseconds 100
 } while([DateTime]::UtcNow -lt $deadline)
 if(!$owned -or $handle -eq [intptr]::Zero){throw 'Owned top-level window absent'}
 $nativeProcess=[FixtureWindow]::OpenProcess(0x101000,$false,$owned.Id)
 if($nativeProcess -eq [intptr]::Zero){throw 'Cannot retain query handle to owned process'}
 $ae=[System.Windows.Automation.AutomationElement]
 $scope=[System.Windows.Automation.TreeScope]::Descendants
 $cond=[System.Windows.Automation.Condition]::TrueCondition
 $flowName=[string][char]0x6d41+[string][char]0x7a0b
 $items=$null; $option=$null; $lastName=$null
 $deadline=[DateTime]::UtcNow.AddSeconds(10)
 do {
  $root=$ae::FromHandle($handle)
  $rootPid=$root.Current.ProcessId; $rootHwnd=[int64]$root.Current.NativeWindowHandle; $rootName=[string]$root.Current.Name
  if($rootPid -ne $owned.Id -or $rootHwnd -ne $handle.ToInt64()){throw ("UIA root did not match owned HWND/PID: pid {0}/{1} hwnd {2}/{3}" -f $rootPid,$owned.Id,$rootHwnd,$handle.ToInt64())}
  # The title changes once the map is read ("架构地图" to "<project> — 架构地图"). A name read across that change comes back
  # cut to the old length ("Arch"), so a name that does not match yet is read again until the deadline.
  if($rootName -notlike "*$windowTitle*"){$lastName=$rootName; Start-Sleep -Milliseconds 140; continue}
  $lastName=$null
  $items=$root.FindAll($scope,$cond)
  $option=$items | Where-Object { $_.Current.Name -eq $flowName -and !$_.Current.BoundingRectangle.IsEmpty } | Select-Object -First 1
  if($option){break}
  Start-Sleep -Milliseconds 140
 } while([DateTime]::UtcNow -lt $deadline)
 if($lastName -ne $null){throw "UIA root name never matched the window title: '$lastName'"}
 if(!$option){throw "Flow navigation UIA element absent ($($items.Count) elements)"}
 $deadline=[DateTime]::UtcNow.AddSeconds(5)
 $saved=$false
 do {
  $file=Get-ChildItem -LiteralPath (Join-Path $windowData 'maps') -Filter *.json -ErrorAction SilentlyContinue | Select-Object -First 1
  if($file){
   $state=Get-Content -LiteralPath $file.FullName -Raw -Encoding UTF8 | ConvertFrom-Json
   if($state.view -eq 'graph' -and $selected -in $state.sel){$saved=$true;break}
  }
  Start-Sleep -Milliseconds 100
 } while([DateTime]::UtcNow -lt $deadline)
 if(!$saved){throw 'The native --select business ID was not persisted under the private window data path'}
 $hostExe=Join-Path (Split-Path -Parent $expected) 'archmap-host.exe'
 $taskHost=@(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($owned.Id)" | Where-Object {$_.ExecutablePath -eq $hostExe})
 if($taskHost.Count -ne 1){throw "Expected one installed task host under the window, found $($taskHost.Count)"}
 [uint32]$ownerId=0
 [void][FixtureWindow]::GetWindowThreadProcessId($handle,[ref]$ownerId)
 if($ownerId -ne $owned.Id -or $owned.HasExited -or $owned.Path -ne $expected){throw 'Owned window changed before close'}
 $elapsed=[Diagnostics.Stopwatch]::StartNew()
 if(![FixtureWindow]::PostMessage($handle,16,[intptr]::Zero,[intptr]::Zero) -or !$owned.WaitForExit(6000)){throw 'Owned window did not close'}
 $elapsed.Stop()
 [uint32]$exitCode=259
 if(![FixtureWindow]::GetExitCodeProcess($nativeProcess,[ref]$exitCode) -or $exitCode -ne 0){throw "Desktop process exit $exitCode"}
 $state=Get-Content -LiteralPath $file.FullName -Raw -Encoding UTF8 | ConvertFrom-Json
 if($state.view -ne 'graph' -or $selected -notin $state.sel){throw 'Saved selection lost after close'}
 $left=[DateTime]::UtcNow.AddSeconds(15)
 while((Get-Process -Id $taskHost[0].ProcessId -ErrorAction SilentlyContinue) -and [DateTime]::UtcNow -lt $left){Start-Sleep -Milliseconds 100}
 if(Get-Process -Id $taskHost[0].ProcessId -ErrorAction SilentlyContinue){throw 'The task host outlived its window'}
 [ordered]@{responsive_window=$true;executable_matched_release=$true;pid_hwnd_and_readonly_uia_root_match=$true;
   only_wm_close_posted=$true;one_installed_task_host=$true;task_host_left_with_window=$true;closed_cleanly=$true;exit_code=$exitCode;wm_close_ms=$elapsed.ElapsedMilliseconds;
   desktop_state_written_by_app=$true;persisted_view_after_exit='graph';persisted_business_id_after_exit=$selected} | ConvertTo-Json -Compress
} finally {
 if($nativeProcess -ne [intptr]::Zero){[void][FixtureWindow]::CloseHandle($nativeProcess)}
 if($owned -and !$owned.HasExited -and $owned.Path -eq $expected -and $owned.Id -notin $priorIds){
  $owned.Kill();$owned.WaitForExit()
 }
}
