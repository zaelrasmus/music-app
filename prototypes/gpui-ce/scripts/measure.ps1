# Measures one running app for T4 (odd/tasks/gpui-ce-prototype.md).
#
#   measure.ps1 -Process gpui-ce-prototype [-IdleSeconds 10] [-ScrollSeconds 10]
#
# Memory is summed over the whole process tree, because the Tauri app draws
# its UI in WebView2 child processes (msedgewebview2.exe); counting only the
# main process would flatter it. CPU is the tree's processor time, sampled
# across an idle window and across a scroll driven by synthetic mouse-wheel
# input over the window's centre, the same input for both apps.
param(
    [Parameter(Mandatory)] [string]$Process,
    [int]$IdleSeconds = 10,
    [int]$ScrollSeconds = 10,
    [int]$WheelEveryMs = 16,
    # 'both' scrolls down then back up; 'down' only, to check that input lands.
    [ValidateSet('both', 'down')] [string]$Direction = 'both'
)

Add-Type @"
using System; using System.Runtime.InteropServices;
public class M {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rt, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, int d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; }
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(P p);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint f);
}
"@
[M]::SetProcessDPIAware() | Out-Null

$root = Get-Process $Process -ErrorAction Stop | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $root) { throw "no window for $Process" }

function Get-Tree([int]$id) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
    $ids = [System.Collections.Generic.List[int]]::new(); $ids.Add($id)
    for ($i = 0; $i -lt $ids.Count; $i++) {
        foreach ($p in $all) { if ($p.ParentProcessId -eq $ids[$i] -and -not $ids.Contains([int]$p.ProcessId)) { $ids.Add([int]$p.ProcessId) } }
    }
    $ids | ForEach-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }
}

function Sample {
    $tree = @(Get-Tree $root.Id)
    [pscustomobject]@{
        Processes = $tree.Count
        WorkingSetMB = [math]::Round(($tree | Measure-Object WorkingSet64 -Sum).Sum / 1MB, 1)
        PrivateMB = [math]::Round(($tree | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB, 1)
        CpuSeconds = ($tree | ForEach-Object { $_.TotalProcessorTime.TotalSeconds } | Measure-Object -Sum).Sum
    }
}

function CpuPercent($before, $after, $seconds) {
    [math]::Round(100 * ($after.CpuSeconds - $before.CpuSeconds) / $seconds / [Environment]::ProcessorCount, 2)
}

$h = $root.MainWindowHandle
# Windows may refuse to hand the foreground to another process, so the window
# is made topmost for the run instead: the wheel goes to the window under the
# cursor, and topmost guarantees that is this one.
$TOPMOST = [IntPtr]::new(-1); $NOTOPMOST = [IntPtr]::new(-2); $FLAGS = 0x0003 -bor 0x0040
[M]::SetWindowPos($h, $TOPMOST, 0, 0, 0, 0, $FLAGS) | Out-Null
[M]::SetForegroundWindow($h) | Out-Null
$r = New-Object M+R; [M]::GetWindowRect($h, [ref]$r) | Out-Null
# Over the list: centre horizontally, a little above the middle vertically.
$point = New-Object M+P
$point.X = [int](($r.L + $r.Rt) / 2); $point.Y = [int]($r.T + ($r.B - $r.T) * 0.45)
[M]::SetCursorPos($point.X, $point.Y) | Out-Null
Start-Sleep -Seconds 1

# Never send input anywhere else: stop unless the cursor is over this window.
function Assert-OverWindow {
    $under = [M]::GetAncestor([M]::WindowFromPoint($point), 2)
    if ($under -ne $h) {
        [M]::SetWindowPos($h, $NOTOPMOST, 0, 0, 0, 0, $FLAGS) | Out-Null
        throw "the cursor is over window $under, not $Process ($h); no input was sent"
    }
}
Assert-OverWindow

$idle0 = Sample
Start-Sleep -Seconds $IdleSeconds
$idle1 = Sample

# Down for half the time, then back up, so the run ends where it started.
$scroll0 = Sample
$stop = [DateTime]::UtcNow.AddSeconds($ScrollSeconds)
$half = if ($Direction -eq 'down') { $stop } else { [DateTime]::UtcNow.AddSeconds($ScrollSeconds / 2) }
while ([DateTime]::UtcNow -lt $stop) {
    Assert-OverWindow
    $delta = if ([DateTime]::UtcNow -lt $half) { -120 } else { 120 }
    [M]::mouse_event(0x0800, 0, 0, $delta, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds $WheelEveryMs
}
$scroll1 = Sample
[M]::SetWindowPos($h, $NOTOPMOST, 0, 0, 0, 0, $FLAGS) | Out-Null

[pscustomobject]@{
    App = $Process
    Processes = $idle1.Processes
    IdleWorkingSetMB = $idle1.WorkingSetMB
    IdlePrivateMB = $idle1.PrivateMB
    IdleCpuPercent = CpuPercent $idle0 $idle1 $IdleSeconds
    ScrollCpuPercent = CpuPercent $scroll0 $scroll1 $ScrollSeconds
    AfterScrollWorkingSetMB = $scroll1.WorkingSetMB
    AfterScrollPrivateMB = $scroll1.PrivateMB
    LogicalCpus = [Environment]::ProcessorCount
} | Format-List
