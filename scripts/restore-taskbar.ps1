# Brings back a taskbar that a run left hidden (a crashed run does not get to its own restore).
# Windows' own taskbars: Shell_TrayWnd for the primary display, Shell_SecondaryTrayWnd for each
# other one. Takes no arguments and touches nothing of the title's.
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class VictoryTray {
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);
    public static List<string> Show() {
        var shown = new List<string>();
        EnumWindows((h, l) => {
            var name = new StringBuilder(256);
            GetClassName(h, name, 256);
            var cls = name.ToString();
            if (cls == "Shell_TrayWnd" || cls == "Shell_SecondaryTrayWnd") {
                bool visible = IsWindowVisible(h);
                ShowWindow(h, 5);
                if (!visible) { shown.Add(cls); }
            }
            return true;
        }, IntPtr.Zero);
        return shown;
    }
}
"@
$shown = [VictoryTray]::Show()
if ($shown.Count -eq 0) { "every taskbar was already showing" } else { "shown again: " + ($shown -join ", ") }
