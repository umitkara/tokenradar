# Win32 helper of scripts/audit-layout.mjs: sizes and captures the app's windows without
# activating them. Reads one command per line from stdin and answers with one JSON line.
#
#   list <pid>                 visible top-level windows of the process
#   client <hwnd> <w> <h>      resizes so the client area is w x h physical pixels
#   workarea <hwnd>            fills the monitor's work area (stands in for "maximized")
#   shot <hwnd> <path>         PrintWindow(PW_RENDERFULLCONTENT) to a PNG
#
# No keystrokes, no focus changes: SetWindowPos runs with SWP_NOACTIVATE.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class AuditWin {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct MONITORINFO { public int Size; public RECT Monitor; public RECT Work; public uint Flags; }
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr p);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
  [DllImport("user32.dll")] public static extern IntPtr MonitorFromWindow(IntPtr h, uint f);
  [DllImport("user32.dll")] public static extern bool GetMonitorInfo(IntPtr m, ref MONITORINFO i);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  public static List<IntPtr> Windows(uint pid) {
    var found = new List<IntPtr>();
    EnumWindows((h, p) => {
      uint owner; GetWindowThreadProcessId(h, out owner);
      if (owner == pid && IsWindowVisible(h)) found.Add(h);
      return true;
    }, IntPtr.Zero);
    return found;
  }
  public static string Title(IntPtr h) { var s = new StringBuilder(256); GetWindowText(h, s, 256); return s.ToString(); }
  public static string Class(IntPtr h) { var s = new StringBuilder(256); GetClassName(h, s, 256); return s.ToString(); }
}
"@
[void][AuditWin]::SetProcessDPIAware()

# SWP_NOZORDER | SWP_NOACTIVATE
$Flags = 0x0004 -bor 0x0010

function Get-Info([IntPtr]$h) {
  $w = New-Object AuditWin+RECT; $c = New-Object AuditWin+RECT
  [void][AuditWin]::GetWindowRect($h, [ref]$w); [void][AuditWin]::GetClientRect($h, [ref]$c)
  @{ hwnd = $h.ToInt64(); title = [AuditWin]::Title($h); class = [AuditWin]::Class($h)
     x = $w.L; y = $w.T; width = $w.R - $w.L; height = $w.B - $w.T; clientWidth = $c.R; clientHeight = $c.B }
}

function Invoke-Line([string]$line) {
  $a = $line.Trim() -split ' ', 4
  switch ($a[0]) {
    'list' {
      return @{ windows = @([AuditWin]::Windows([uint32]$a[1]) | ForEach-Object { Get-Info $_ }) }
    }
    'client' {
      $h = [IntPtr][int64]$a[1]; $i = Get-Info $h
      $cx = [int]$a[2] + ($i.width - $i.clientWidth); $cy = [int]$a[3] + ($i.height - $i.clientHeight)
      $mon = New-Object AuditWin+MONITORINFO; $mon.Size = 40
      [void][AuditWin]::GetMonitorInfo([AuditWin]::MonitorFromWindow($h, 2), [ref]$mon)
      # Keep the whole window on the work area, so nothing is laid out off screen.
      $x = [Math]::Max($mon.Work.L, [Math]::Min($i.x, $mon.Work.R - $cx))
      $y = [Math]::Max($mon.Work.T, [Math]::Min($i.y, $mon.Work.B - $cy))
      [void][AuditWin]::SetWindowPos($h, [IntPtr]::Zero, $x, $y, $cx, $cy, $Flags)
      return Get-Info $h
    }
    'workarea' {
      $h = [IntPtr][int64]$a[1]
      $mon = New-Object AuditWin+MONITORINFO; $mon.Size = 40
      [void][AuditWin]::GetMonitorInfo([AuditWin]::MonitorFromWindow($h, 2), [ref]$mon)
      $r = $mon.Work
      [void][AuditWin]::SetWindowPos($h, [IntPtr]::Zero, $r.L, $r.T, $r.R - $r.L, $r.B - $r.T, $Flags)
      return Get-Info $h
    }
    'shot' {
      $h = [IntPtr][int64]$a[1]; $i = Get-Info $h
      $bmp = New-Object System.Drawing.Bitmap($i.width, $i.height)
      $g = [System.Drawing.Graphics]::FromImage($bmp)
      $dc = $g.GetHdc()
      $ok = [AuditWin]::PrintWindow($h, $dc, 2)
      $g.ReleaseHdc($dc); $g.Dispose()
      # The path is the rest of the line, so it may contain spaces.
      $bmp.Save(($line.Trim() -split ' ', 3)[2], [System.Drawing.Imaging.ImageFormat]::Png)
      $bmp.Dispose()
      return @{ ok = $ok; width = $i.width; height = $i.height }
    }
    default { return @{ error = "unknown command '$($a[0])'" } }
  }
}

while ($null -ne ($line = [Console]::In.ReadLine())) {
  if ($line.Trim() -eq '') { continue }
  try { $out = Invoke-Line $line } catch { $out = @{ error = "$_" } }
  [Console]::Out.WriteLine(($out | ConvertTo-Json -Compress -Depth 5))
  [Console]::Out.Flush()
}
