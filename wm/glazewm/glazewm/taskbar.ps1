# Keeps the Windows taskbar (explorer's Shell_TrayWnd windows) hidden while
# GlazeWM runs. GlazeWM starts it from startup_commands, and it then stays in
# the background, because explorer shows the taskbar again on its own now and
# then (and makes a new one whenever it restarts). It shows the taskbar again
# and exits when GlazeWM exits, or when `taskbar.ps1 -Show` runs
# (shutdown_commands, or by hand).
# Keep the taskbar on auto-hide: a hidden taskbar that is not auto-hide still
# reserves its strip of the screen.
param([switch]$Show)

Add-Type @'
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;

public static class Taskbar {
    const string StopEventName = @"Local\HideWindowsTaskbar.Stop";

    delegate void WinEventProc(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time);

    [StructLayout(LayoutKind.Sequential)]
    struct MSG { public IntPtr hwnd; public uint message; public IntPtr wParam, lParam; public uint time; public int x, y; }

    [StructLayout(LayoutKind.Sequential)]
    struct SECURITY_ATTRIBUTES { public int nLength; public IntPtr lpSecurityDescriptor; public bool bInheritHandle; }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int GetClassName(IntPtr hwnd, StringBuilder name, int size);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd, int cmd);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")]
    static extern IntPtr SetWinEventHook(uint min, uint max, IntPtr module, WinEventProc proc, uint pid, uint thread, uint flags);
    [DllImport("user32.dll")] static extern bool UnhookWinEvent(IntPtr hook);
    [DllImport("user32.dll")]
    static extern uint MsgWaitForMultipleObjects(uint count, IntPtr[] handles, bool waitAll, uint ms, uint wakeMask);
    [DllImport("user32.dll")] static extern bool PeekMessage(out MSG msg, IntPtr hwnd, uint min, uint max, uint remove);
    [DllImport("user32.dll")] static extern bool TranslateMessage(ref MSG msg);
    [DllImport("user32.dll")] static extern IntPtr DispatchMessage(ref MSG msg);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateEvent(ref SECURITY_ATTRIBUTES sa, bool manualReset, bool initialState, string name);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr OpenEvent(uint access, bool inherit, string name);
    [DllImport("kernel32.dll")] static extern bool SetEvent(IntPtr handle);
    [DllImport("kernel32.dll")] static extern bool ResetEvent(IntPtr handle);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr mem);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool ConvertStringSecurityDescriptorToSecurityDescriptor(string sddl, uint revision, out IntPtr sd, IntPtr size);

    // A field, so the garbage collector keeps the callback alive.
    static readonly WinEventProc onShow = OnShow;

    // yasb also owns a hidden Shell_TrayWnd for its tray, hence the explorer check.
    static bool IsExplorerTaskbar(IntPtr hwnd) {
        var name = new StringBuilder(32);
        GetClassName(hwnd, name, name.Capacity);
        string cls = name.ToString();
        if (cls != "Shell_TrayWnd" && cls != "Shell_SecondaryTrayWnd") return false;
        uint pid;
        GetWindowThreadProcessId(hwnd, out pid);
        try {
            return string.Equals(Process.GetProcessById((int)pid).ProcessName, "explorer", StringComparison.OrdinalIgnoreCase);
        } catch {
            return false;
        }
    }

    static void SetVisible(bool show) {
        foreach (string cls in new[] { "Shell_TrayWnd", "Shell_SecondaryTrayWnd" }) {
            IntPtr w = IntPtr.Zero;
            while ((w = FindWindowEx(IntPtr.Zero, w, cls, null)) != IntPtr.Zero)
                if (IsWindowVisible(w) != show && IsExplorerTaskbar(w)) ShowWindow(w, show ? 8 : 0);  // SW_SHOWNA / SW_HIDE
        }
    }

    static void OnShow(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time) {
        if (idObject == 0 && idChild == 0 && IsExplorerTaskbar(hwnd)) ShowWindow(hwnd, 0);  // OBJID_WINDOW, CHILDID_SELF
    }

    // The current user may signal it from medium integrity too, so an unelevated
    // `-Show` still stops a watch that an elevated GlazeWM started.
    static IntPtr StopEvent() {
        IntPtr sd;
        string sddl = "D:(A;;0x1F0003;;;" + WindowsIdentity.GetCurrent().User.Value + ")S:(ML;;NW;;;ME)";
        if (!ConvertStringSecurityDescriptorToSecurityDescriptor(sddl, 1, out sd, IntPtr.Zero)) throw new Win32Exception();
        try {
            var sa = new SECURITY_ATTRIBUTES();
            sa.nLength = Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES));
            sa.lpSecurityDescriptor = sd;
            IntPtr stop = CreateEvent(ref sa, true, false, StopEventName);
            if (stop == IntPtr.Zero) throw new Win32Exception();
            return stop;
        } finally {
            LocalFree(sd);
        }
    }

    // Hides the taskbars and keeps them hidden until `-Show` runs or process
    // `ownerPid` (GlazeWM; 0 for none) exits, then shows them again.
    public static void Watch(int ownerPid) {
        IntPtr stop = StopEvent();
        ResetEvent(stop);  // a `-Show` from before this run does not count
        IntPtr owner = ownerPid == 0 ? IntPtr.Zero : OpenProcess(0x00100000, false, (uint)ownerPid);  // SYNCHRONIZE
        IntPtr[] handles = owner == IntPtr.Zero ? new[] { stop } : new[] { stop, owner };
        // EVENT_OBJECT_SHOW from every process but this one, delivered through this thread's message queue.
        IntPtr hook = SetWinEventHook(0x8002, 0x8002, IntPtr.Zero, onShow, 0, 0, 2);
        try {
            SetVisible(false);
            while (true) {
                uint r = MsgWaitForMultipleObjects((uint)handles.Length, handles, false, 1000, 0x04FF);  // QS_ALLINPUT
                if (r < (uint)handles.Length || r == 0xFFFFFFFF) break;  // stopped, owner gone, or WAIT_FAILED
                if (r == 0x102) {  // WAIT_TIMEOUT: once a second, in case a show slipped past the hook
                    SetVisible(false);
                    continue;
                }
                MSG msg;
                while (PeekMessage(out msg, IntPtr.Zero, 0, 0, 1)) {  // PM_REMOVE; runs the WinEvent callbacks
                    TranslateMessage(ref msg);
                    DispatchMessage(ref msg);
                }
            }
        } finally {
            if (hook != IntPtr.Zero) UnhookWinEvent(hook);
            SetVisible(true);
            if (owner != IntPtr.Zero) CloseHandle(owner);
            CloseHandle(stop);
        }
    }

    // Ends a running watch and shows the taskbars. False when a watch is
    // running but could not be told to stop.
    public static bool Restore() {
        IntPtr stop = OpenEvent(0x0002, false, StopEventName);  // EVENT_MODIFY_STATE
        bool stopped = stop != IntPtr.Zero || Marshal.GetLastWin32Error() == 2;  // ERROR_FILE_NOT_FOUND: no watch
        if (stop != IntPtr.Zero) {
            SetEvent(stop);
            CloseHandle(stop);
        }
        SetVisible(true);
        return stopped;
    }
}
'@

if ($Show) {
    if (-not [Taskbar]::Restore()) {
        Write-Warning 'A taskbar watch is running but could not be stopped; quit GlazeWM to get the taskbar back.'
    }
} else {
    $owner = Get-Process -Name glazewm -ErrorAction SilentlyContinue | Select-Object -First 1
    $ownerId = if ($owner) { $owner.Id } else { 0 }
    [Taskbar]::Watch($ownerId)
}
