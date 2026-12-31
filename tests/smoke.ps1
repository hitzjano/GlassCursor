# For Windows PowerShell 5.1. Runs the real program on a Windows desktop, looks at the cursor on the screen and saves pictures.
param([Parameter(Mandatory)][string]$Exe, [string]$Pictures = 'pictures')
$ErrorActionPreference = 'Stop'
New-Item $Pictures -ItemType Directory -Force | Out-Null
$Exe = (Resolve-Path $Exe).Path
$Pictures = (Resolve-Path $Pictures).Path
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Drawing; using System.Runtime.InteropServices;
public static class Look {
  [StructLayout(LayoutKind.Sequential)] public struct Info { public int Size, Flags; public IntPtr Cursor; public int X, Y; }
  [StructLayout(LayoutKind.Sequential)] public struct Icon { public int IsIcon, HotX, HotY; public IntPtr Mask, Colour; }
  [StructLayout(LayoutKind.Sequential)] public struct Bits { public int Type, Width, Height, Stride; public short Planes, Depth; public IntPtr Data; }
  [DllImport("user32")] public static extern bool GetCursorInfo(ref Info i);
  [DllImport("user32")] public static extern bool GetIconInfo(IntPtr c, out Icon i);
  [DllImport("user32")] public static extern bool DrawIconEx(IntPtr dc, int x, int y, IntPtr c, int w, int h, int step, IntPtr brush, int flags);
  [DllImport("user32")] public static extern IntPtr LoadCursor(IntPtr module, IntPtr id);
  [DllImport("user32")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32")] public static extern void mouse_event(int flags, int x, int y, int data, IntPtr extra);
  [DllImport("gdi32")] public static extern int GetObject(IntPtr o, int size, out Bits b);
  [DllImport("gdi32")] public static extern bool DeleteObject(IntPtr o);
  public static Info Now() { var i = new Info(); i.Size = Marshal.SizeOf(i); GetCursorInfo(ref i); return i; }
  public static int Width() {
    Icon n; if (!GetIconInfo(Now().Cursor, out n)) return 0;
    Bits b; GetObject(n.Colour != IntPtr.Zero ? n.Colour : n.Mask, Marshal.SizeOf(typeof(Bits)), out b);
    DeleteObject(n.Mask); if (n.Colour != IntPtr.Zero) DeleteObject(n.Colour); return b.Width; }
  [StructLayout(LayoutKind.Sequential)] public struct Header { public int Size, Width, Height; public short Planes, Depth; public int Compression, Image, XPer, YPer, Used, Important, Pad; }
  [DllImport("gdi32")] public static extern int GetDIBits(IntPtr dc, IntPtr bitmap, int start, int lines, int[] bits, ref Header h, int usage);
  [DllImport("user32")] public static extern IntPtr GetDC(IntPtr w);
  static readonly IntPtr Screen = GetDC(IntPtr.Zero);
  public static int[] Pixels() {
    Icon n; GetIconInfo(Now().Cursor, out n); if (n.Colour == IntPtr.Zero) return new int[0]; int w = Width();
    var h = new Header(); h.Size = 40; h.Width = w; h.Height = -w; h.Planes = 1; h.Depth = 32; var p = new int[w * w];
    GetDIBits(Screen, n.Colour, 0, w, p, ref h, 0); DeleteObject(n.Mask); DeleteObject(n.Colour); return p; }
  public static string Alpha() { int none = 0, part = 0, full = 0; foreach (var v in Pixels()) { int a = (v >> 24) & 255; if (a == 0) none++; else if (a == 255) full++; else part++; }
    return "transparent " + none + ", partly " + part + ", opaque " + full; }
  // How many different glass pictures appear while the pointer glides
  public static string Pace(int x, int y) { var w = System.Diagnostics.Stopwatch.StartNew(); int last = 0, n = 0;
    while (w.ElapsedMilliseconds < 2000) { Move(x + (int)(w.ElapsedMilliseconds / 8), y); int h = 17; foreach (var v in Pixels()) h = h * 31 + v; if (h != last) { n++; last = h; } System.Threading.Thread.Sleep(1); }
    return (n / 2) + " new pictures per second"; }
  public static void Move(int x, int y) { SetCursorPos(x - 3, y); mouse_event(1, 3, 0, 0, IntPtr.Zero); SetCursorPos(x, y); }
  public static Bitmap Picture(int size) {
    var i = Now(); Icon n; GetIconInfo(i.Cursor, out n); DeleteObject(n.Mask); if (n.Colour != IntPtr.Zero) DeleteObject(n.Colour);
    var p = new Bitmap(size, size, System.Drawing.Imaging.PixelFormat.Format24bppRgb); using (var g = Graphics.FromImage(p)) {
      g.CopyFromScreen(i.X - size / 2, i.Y - size / 2, 0, 0, p.Size);
      var c = Pixels(); int w = Width();
      if (c.Length == 0) { var dc = g.GetHdc(); DrawIconEx(dc, size / 2 - n.HotX, size / 2 - n.HotY, i.Cursor, 0, 0, 0, IntPtr.Zero, 3); g.ReleaseHdc(dc); return p; }
      // DrawIconEx loses soft edges here, so blend by hand
      for (int k = 0; k < c.Length; k++) { int x = size / 2 - n.HotX + k % w, y = size / 2 - n.HotY + k / w, a = (c[k] >> 24) & 255;
        if (a == 0 || x < 0 || y < 0 || x >= size || y >= size) continue;
        var o = p.GetPixel(x, y); var t = Color.FromArgb(c[k]);
        p.SetPixel(x, y, Color.FromArgb((t.R * a + o.R * (255 - a)) / 255, (t.G * a + o.G * (255 - a)) / 255, (t.B * a + o.B * (255 - a)) / 255)); } }
    return p; }
}
'@

# The first-login screen of a fresh Windows 11 would cover everything
Get-Process WWAHost, CloudExperienceHost*, WebExperienceHostApp, UserOOBEBroker, StartMenuExperienceHost, SearchHost -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 2
(New-Object -ComObject Shell.Application).MinimizeAll()
$form = New-Object Windows.Forms.Form -Property @{ Text = 'Glass'; StartPosition = 'Manual'; Location = '40,40'; Size = '700,520'; TopMost = $true; BackColor = 'White' }
$text = New-Object Windows.Forms.TextBox -Property @{ Multiline = $true; Dock = 'Top'; Height = 230; Font = 'Consolas,12' }
$text.Text = (1..12 | ForEach-Object { 'The quick brown fox jumps over the lazy dog 0123456789' }) -join "`r`n"
$lines = New-Object Windows.Forms.Panel -Property @{ Dock = 'Fill' }
$lines.add_Paint({ param($s, $e)
        $e.Graphics.Clear('MidnightBlue')
        for ($i = 0; $i -lt 700; $i += 9) { $e.Graphics.DrawLine([Drawing.Pens]::Cyan, $i, 0, $i, 300) }
        for ($i = 0; $i -lt 300; $i += 9) { $e.Graphics.DrawLine([Drawing.Pens]::HotPink, 0, $i, 700, $i) } })
$form.Controls.AddRange(@($lines, $text))
$form.Show(); $form.Activate(); [Windows.Forms.SendKeys]::SendWait('{ESC}')

function Pause-For([int]$ms) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 5 } }
$failed = 0
function Check([string]$what, [bool]$ok) { if ($ok) { "OK      $what" } else { "FAILED  $what"; $script:failed++ } }
function Save([string]$name) {
    $p = [Look]::Picture(90); $big = New-Object Drawing.Bitmap 540, 540, ([Drawing.Imaging.PixelFormat]::Format24bppRgb); $g = [Drawing.Graphics]::FromImage($big)
    $g.InterpolationMode = 'NearestNeighbor'; $g.PixelOffsetMode = 'Half'; $g.DrawImage($p, 0, 0, 540, 540); $g.Dispose()
    $big.Save((Join-Path $Pictures "$name.png")); $p }
function Same($a, $b) { for ($y = 0; $y -lt 90; $y++) { for ($x = 0; $x -lt 90; $x++) { if ($a.GetPixel($x, $y) -ne $b.GetPixel($x, $y)) { return $false } } }; $true }

$corner = $form.PointToScreen([Drawing.Point]::Empty)
[Look]::Move($corner.X + 200, $corner.Y + 100); Pause-For 1000
$screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $all = New-Object Drawing.Bitmap $screen.Width, $screen.Height
[Drawing.Graphics]::FromImage($all).CopyFromScreen(0, 0, 0, 0, $all.Size); $all.Save((Join-Path $Pictures 'screen.png'))
Get-Process | Where-Object MainWindowTitle | ForEach-Object { "        window: $($_.Name) '$($_.MainWindowTitle)'" }
$before = [Look]::Width(); $handle = [Look]::Now().Cursor
"Windows $([Environment]::OSVersion.Version), cursor flags $([Look]::Now().Flags), width before: $before"
$null = Save 'before'
"        original: $([Look]::Alpha())"

$p = Start-Process $Exe '--size 40 --strength 120' -PassThru; Pause-For 1500
Check 'program is running' (-not $p.HasExited)
Check 'text cursor is replaced' ([Look]::Width() -eq 40)
Check 'handle of the system cursor stays the same' ([Look]::Now().Cursor -eq $handle)
$a = Save 'text'
"        glass: $([Look]::Alpha())"
[Look]::Pixels() | ForEach-Object { '{0:x8}' -f $_ } | Set-Content (Join-Path $Pictures 'text.txt')
[Look]::Move($corner.X + 205, $corner.Y + 109); Pause-For 300; $null = Save 'text-moved'
$text.Text = $text.Text.ToUpper(); [Look]::Move($corner.X + 200, $corner.Y + 100); Pause-For 500
Check 'follows changes below the pointer' (-not (Same $a (Save 'text-changed')))
$form.Cursor = 'Default'; $lines.Cursor = 'Default'
# The real system cursors: Windows Forms brings its own copy of some
$system = [ordered]@{ Arrow = 32512; Hand = 32649; SizeWE = 32644; SizeAll = 32646; Wait = 32514; AppStarting = 32650; Help = 32651; No = 32648; Cross = 32515 }
foreach ($c in $system.Keys) {
    $lines.Cursor = New-Object Windows.Forms.Cursor ([Look]::LoadCursor([IntPtr]::Zero, [IntPtr]$system[$c]))
    [Look]::Move($corner.X + 300, $corner.Y + 350); Pause-For 400
    Check "$c is replaced" ([Look]::Width() -eq 40); $null = Save $c
}

$second = Start-Process $Exe -PassThru; Check 'second start ends itself' ($second.WaitForExit(3000))
$p.Refresh(); $t = $p.TotalProcessorTime.TotalMilliseconds; $w = [Diagnostics.Stopwatch]::StartNew(); $steps = 0
while ($w.ElapsedMilliseconds -lt 5000) { [Look]::Move($corner.X + 100 + $steps % 400, $corner.Y + 300 + $steps % 90); $steps++; Pause-For 8 }
$p.Refresh(); $moving = ($p.TotalProcessorTime.TotalMilliseconds - $t) / $w.ElapsedMilliseconds * 100
"        pace: $([Look]::Pace($corner.X + 100, $corner.Y + 100))"
Pause-For 600; $p.Refresh(); $t = $p.TotalProcessorTime.TotalMilliseconds; $w.Restart(); Pause-For 5000
$p.Refresh(); $resting = ($p.TotalProcessorTime.TotalMilliseconds - $t) / $w.ElapsedMilliseconds * 100
'        CPU of one core: {0:n1} % moving, {1:n1} % resting; private memory {2:n1} MB; GDI+user handles {3}; file {4:n0} KB' -f $moving, $resting, ($p.PrivateMemorySize64 / 1MB), $p.HandleCount, ((Get-Item $Exe).Length / 1KB)

Start-Process $Exe '--stop' -Wait
Check 'stops when asked' ($p.WaitForExit(3000))
[Look]::Move($corner.X + 200, $corner.Y + 100); Pause-For 500
Check 'original cursors are back' ([Look]::Width() -eq $before)
$null = Save 'after'
$form.Close()
exit $failed
