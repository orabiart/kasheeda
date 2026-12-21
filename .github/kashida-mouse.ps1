# KASHEEDA: a real mouse on a kashida handle, in the shipped program.
#
# The program is started with KASHEEDA_KASHIDA_PROBE set: it places one Arabic word and writes
# kashida-probe.txt with the handle's position inside the window. This script reads that, puts the
# cursor on the handle through the operating system, presses, pulls left in steps and lets go, and
# photographs the screen before, during and after. What the pictures show is the OS's own input
# reaching the program, which is the one thing a test's injected events cannot show.

$ErrorActionPreference = "Stop"
$exe = "target/x86_64-pc-windows-msvc/release/kasheeda.exe"
New-Item -ItemType Directory -Force -Path dist | Out-Null
Remove-Item kashida-probe.txt -ErrorAction SilentlyContinue

$env:KASHEEDA_KASHIDA_PROBE = "1"
$p = Start-Process -FilePath $exe -PassThru
for ($i = 0; $i -lt 90; $i++) {
    Start-Sleep -Seconds 1
    if (Test-Path kashida-probe.txt) { break }
}
if (-not (Test-Path kashida-probe.txt)) {
    Write-Output "no probe line: the program did not place a word"
    Stop-Process -Id $p.Id -Force
    exit 1
}
$line = Get-Content kashida-probe.txt -Raw
Write-Output "probe: $line"
$m = [regex]::Match($line, 'x=([0-9.]+) y=([0-9.]+) inner_w=([0-9.]+) inner_h=([0-9.]+)')
if (-not $m.Success) {
    Write-Output "the probe line did not parse"
    Stop-Process -Id $p.Id -Force
    exit 1
}
$x = [double]$m.Groups[1].Value
$y = [double]$m.Groups[2].Value
$iw = [double]$m.Groups[3].Value
$ih = [double]$m.Groups[4].Value

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class KasheedaMouse {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
}
"@

function Shot([string]$name) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bmp.Save("$PWD/dist/$name", [System.Drawing.Imaging.ImageFormat]::Png)
    Write-Output "saved $name"
}

Copy-Item kashida-probe.txt dist/kashida-probe-before.txt -Force
Write-Output "before: $(Get-Content dist/kashida-probe-before.txt -Raw)"

$h = $p.MainWindowHandle
[KasheedaMouse]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 900
$rc = [KasheedaMouse+RECT]::new()
[KasheedaMouse]::GetClientRect($h, [ref]$rc) | Out-Null
$pt = [KasheedaMouse+POINT]::new()
$pt.X = [int]($x / $iw * $rc.Right)
$pt.Y = [int]($y / $ih * $rc.Bottom)
[KasheedaMouse]::ClientToScreen($h, [ref]$pt) | Out-Null
$sx = $pt.X
$sy = $pt.Y
Write-Output "client $($rc.Right)x$($rc.Bottom); the handle is at $sx,$sy on screen"

Shot "kashida-mouse-before.png"
[KasheedaMouse]::SetCursorPos($sx, $sy) | Out-Null
Start-Sleep -Milliseconds 300
[KasheedaMouse]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
for ($i = 1; $i -le 10; $i++) {
    [KasheedaMouse]::SetCursorPos(($sx - $i * 8), $sy) | Out-Null
    Start-Sleep -Milliseconds 90
}
Start-Sleep -Milliseconds 300
Shot "kashida-mouse-dragging.png"
[KasheedaMouse]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 600
Shot "kashida-mouse-after.png"
Copy-Item kashida-probe.txt dist/kashida-probe-after.txt -Force
Write-Output "after: $(Get-Content dist/kashida-probe-after.txt -Raw)"
Copy-Item kashida-probe.txt dist/kashida-probe.txt -Force
Write-Output "alive: $(-not $p.HasExited)"
Stop-Process -Id $p.Id -Force
