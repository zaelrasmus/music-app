param([string]$Process, [string]$Out)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class W2 {
  [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Rt, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
}
"@
[W2]::SetProcessDPIAware() | Out-Null
$p = Get-Process $Process -ErrorAction Stop | Select-Object -First 1
$h = $p.MainWindowHandle
$r = New-Object W2+R; [W2]::GetWindowRect($h, [ref]$r) | Out-Null
"rect L=$($r.L) T=$($r.T) R=$($r.Rt) B=$($r.B) iconic=$([W2]::IsIconic($h)) visible=$([W2]::IsWindowVisible($h)) title='$($p.MainWindowTitle)'"
$bmp = New-Object System.Drawing.Bitmap ($r.Rt-$r.L), ($r.B-$r.T)
$g = [System.Drawing.Graphics]::FromImage($bmp); $hdc = $g.GetHdc()
"printwindow=" + [W2]::PrintWindow($h, $hdc, 2)
$g.ReleaseHdc($hdc)
$c = $bmp.GetPixel([int]($bmp.Width/2), 40); "pixel mid-top: $($c.R),$($c.G),$($c.B)"
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
