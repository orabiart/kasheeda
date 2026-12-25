# KASHEEDA: a real mouse resting on a Properties glyph, in the shipped program.
#
# The Transform section's captions are one letter each in Arabic (س ع ص ط), and each says which
# field it is on hover. A test can prove the text a tooltip holds; only the program running can show
# the tooltip appear. This script starts the program on the floating-cards page (the Properties card
# is on screen), puts the cursor on each caption in turn through the operating system, waits past the
# hover delay and photographs the screen. The picture that shows a tooltip is the proof.
#
# The caption's place is read as a fraction of the window, so the pictures hold on any runner size.

$ErrorActionPreference = "Stop"
$exe = "target/x86_64-pc-windows-msvc/release/kasheeda.exe"
New-Item -ItemType Directory -Force -Path dist | Out-Null

$env:KASHEEDA_CARDS_DEMO = "1"
$p = Start-Process -FilePath $exe -PassThru
Start-Sleep -Seconds 25

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class KasheedaHover {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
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

$h = $p.MainWindowHandle
[KasheedaHover]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 900
$rc = [KasheedaHover+RECT]::new()
[KasheedaHover]::GetClientRect($h, [ref]$rc) | Out-Null
$cw = $rc.Right
$ch = $rc.Bottom
Write-Output "client $cw x $ch"

$origin = [KasheedaHover+POINT]::new()
[KasheedaHover]::ClientToScreen($h, [ref]$origin) | Out-Null

# The Transform card's four captions, as fractions of the window, top to bottom: س ع ص ط.
# Two points per field: the caption beside it and the box itself, since the tooltip answers for
# whichever of them the pointer is really over.
$spots = @(
    @{ name = "x-caption"; fx = 0.400; fy = 0.472 },
    @{ name = "x-box"; fx = 0.330; fy = 0.472 },
    @{ name = "w-caption"; fx = 0.400; fy = 0.515 },
    @{ name = "w-box"; fx = 0.330; fy = 0.515 },
    @{ name = "y-caption"; fx = 0.400; fy = 0.557 },
    @{ name = "y-box"; fx = 0.330; fy = 0.557 },
    @{ name = "h-caption"; fx = 0.400; fy = 0.601 },
    @{ name = "h-box"; fx = 0.330; fy = 0.601 }
)
foreach ($s in $spots) {
    $x = $origin.X + [int]($s.fx * $cw)
    $y = $origin.Y + [int]($s.fy * $ch)
    [KasheedaHover]::SetCursorPos($x, $y) | Out-Null
    Write-Output "hover $($s.name) at $x,$y"
    # Past the tooltip's hover delay, then long enough for it to draw.
    Start-Sleep -Milliseconds 1600
    Shot "kasheeda-hover-$($s.name).png"
}

Stop-Process -Id $p.Id -Force
Write-Output "done"
