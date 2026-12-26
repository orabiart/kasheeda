# KASHEEDA: a real mouse on a kashida handle, in the shipped program.
#
# The program is started with KASHEEDA_KASHIDA_PROBE set: it opens a document, places one Arabic word
# and writes kashida-probe.txt with the window size, the joins it holds and where each handle sits.
# This script puts the cursor on a handle through the operating system, presses, pulls left in steps
# and lets go, and photographs the screen before and after. What the pictures show is the OS's own
# input reaching the program, which is the one thing a test's injected events cannot show.
#
# A handle can sit under a floating card, so the script tries the handles in turn and keeps the first
# one whose pull the program records.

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
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bmp.Save("$PWD/dist/kashida-mouse-noprobe.png", [System.Drawing.Imaging.ImageFormat]::Png)
    "no probe line" | Out-File -FilePath dist/kashida-probe-none.txt -Encoding utf8
    Stop-Process -Id $p.Id -Force
    exit 1
}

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

$text = Get-Content kashida-probe.txt -Raw
Write-Output "probe: $($text -replace "`r?`n", ' | ')"
$head = [regex]::Match($text, 'inner_w=([0-9.]+) inner_h=([0-9.]+) kashidas=\[([^\]]*)\]')
if (-not $head.Success) {
    Write-Output "the probe line did not parse"
    Stop-Process -Id $p.Id -Force
    exit 1
}
$iw = [double]$head.Groups[1].Value
$ih = [double]$head.Groups[2].Value
$handles = [regex]::Matches($text, 'handle=(\d+) x=([0-9.]+) y=([0-9.]+)')
Write-Output "window $iw x $ih in points; $($handles.Count) handles"
if ($handles.Count -eq 0) {
    Write-Output "the word drew no handles"
    Copy-Item kashida-probe.txt dist/kashida-probe-before.txt -Force
    Stop-Process -Id $p.Id -Force
    exit 1
}

$h = $p.MainWindowHandle
[KasheedaMouse]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 900
$rc = [KasheedaMouse+RECT]::new()
[KasheedaMouse]::GetClientRect($h, [ref]$rc) | Out-Null
$cw = $rc.Right
$ch = $rc.Bottom
Write-Output "client $cw x $ch"

function Screen-Point([double]$x, [double]$y) {
    $pt = [KasheedaMouse+POINT]::new()
    $pt.X = [int]($x / $iw * $cw)
    $pt.Y = [int]($y / $ih * $ch)
    [KasheedaMouse]::ClientToScreen($h, [ref]$pt) | Out-Null
    return $pt
}

Copy-Item kashida-probe.txt dist/kashida-probe-before.txt -Force
Shot "kashida-mouse-before.png"

$won = $false
foreach ($m in $handles) {
    $after = $m.Groups[1].Value
    $pt = Screen-Point ([double]$m.Groups[2].Value) ([double]$m.Groups[3].Value)
    Write-Output "handle $after at $($pt.X),$($pt.Y) on screen"
    [KasheedaMouse]::SetCursorPos($pt.X, $pt.Y) | Out-Null
    Start-Sleep -Milliseconds 300
    [KasheedaMouse]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
    for ($i = 1; $i -le 10; $i++) {
        [KasheedaMouse]::SetCursorPos(($pt.X - $i * 8), $pt.Y) | Out-Null
        Start-Sleep -Milliseconds 90
        if ($i -eq 6) { Shot "kashida-mouse-dragging.png" }
    }
    Start-Sleep -Milliseconds 200
    [KasheedaMouse]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 700
    $now = Get-Content kashida-probe.txt -Raw
    Write-Output "after handle $after: $($now -replace "`r?`n", ' | ')"
    if ($now -notmatch 'kashidas=\[\]') {
        $won = $true
        break
    }
}

Start-Sleep -Milliseconds 400
Shot "kashida-mouse-after.png"
Copy-Item kashida-probe.txt dist/kashida-probe-after.txt -Force
Write-Output "after: $(Get-Content dist/kashida-probe-after.txt -Raw -replace "`r?`n", ' | ')"
Write-Output "a join stretched: $won"
Write-Output "alive: $(-not $p.HasExited)"
Stop-Process -Id $p.Id -Force
if (-not $won) { exit 1 }
