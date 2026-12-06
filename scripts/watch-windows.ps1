<#
.SYNOPSIS
Lists the console windows shown while a script block runs, to prove a program opens no window.

.DESCRIPTION
Dot-source it. Watch-NewWindows hooks EVENT_OBJECT_SHOW for the whole desktop, so even a console
that flashes for a few milliseconds is caught. Only console windows count (by class or by the
process that owns them), plus any window already gone when the event arrives, so a tooltip or a
notification elsewhere on the desktop is not a failure. Test-WindowProbe opens a console in a new window and
says whether the hook saw it: on a desktop that shows no windows, an empty list proves nothing.
#>

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class AgsyncWindowWatch
{
    delegate void WinEventProc(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time);

    [StructLayout(LayoutKind.Sequential)]
    struct Msg { public IntPtr hwnd; public uint message; public IntPtr wParam; public IntPtr lParam; public uint time; public int x; public int y; }

    [DllImport("user32.dll")] static extern IntPtr SetWinEventHook(uint min, uint max, IntPtr module, WinEventProc proc, uint pid, uint tid, uint flags);
    [DllImport("user32.dll")] static extern bool UnhookWinEvent(IntPtr hook);
    [DllImport("user32.dll")] static extern int GetMessage(out Msg msg, IntPtr hwnd, uint min, uint max);
    [DllImport("user32.dll")] static extern bool PostThreadMessage(uint tid, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd, StringBuilder name, int max);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();

    const uint EventObjectShow = 0x8002;
    const uint OutOfContext = 0;
    const uint RootAncestor = 2;
    const uint Quit = 0x0012;

    static readonly List<string> seen = new List<string>();
    static WinEventProc proc;
    static Thread thread;
    static uint threadId;

    public static void Start()
    {
        seen.Clear();
        var ready = new ManualResetEvent(false);
        thread = new Thread(() =>
        {
            threadId = GetCurrentThreadId();
            proc = OnShow;
            IntPtr hook = SetWinEventHook(EventObjectShow, EventObjectShow, IntPtr.Zero, proc, 0, 0, OutOfContext);
            ready.Set();
            Msg msg;
            while (GetMessage(out msg, IntPtr.Zero, 0, 0) > 0) { }
            UnhookWinEvent(hook);
        });
        thread.IsBackground = true;
        thread.Start();
        ready.WaitOne();
    }

    public static string[] Stop()
    {
        Thread.Sleep(300);
        PostThreadMessage(threadId, Quit, IntPtr.Zero, IntPtr.Zero);
        thread.Join();
        lock (seen) { return seen.ToArray(); }
    }

    static void OnShow(IntPtr hook, uint ev, IntPtr hwnd, int idObject, int idChild, uint thread, uint time)
    {
        if (idObject != 0 || hwnd == IntPtr.Zero) return;
        IntPtr root = GetAncestor(hwnd, RootAncestor);
        bool gone = root == IntPtr.Zero;
        if (!gone && root != hwnd) return;
        uint pid;
        GetWindowThreadProcessId(hwnd, out pid);
        var name = new StringBuilder(256);
        GetClassName(hwnd, name, name.Capacity);
        string process = "?";
        try { process = System.Diagnostics.Process.GetProcessById((int)pid).ProcessName; } catch (Exception) { }
        if (!gone && !IsConsole(name.ToString(), process)) return;
        lock (seen) { seen.Add(process + " (pid " + pid + ", class " + name + ")"); }
    }

    static readonly string[] consoleClasses = { "ConsoleWindowClass", "PseudoConsoleWindow", "CASCADIA_HOSTING_WINDOW_CLASS" };
    static readonly string[] consoleProcesses = { "conhost", "OpenConsole", "WindowsTerminal", "agsync", "agsync-desktop", "git" };

    static bool IsConsole(string className, string process)
    {
        return Array.IndexOf(consoleClasses, className) >= 0
            || Array.Exists(consoleProcesses, p => string.Equals(p, process, StringComparison.OrdinalIgnoreCase));
    }
}
'@

function Watch-NewWindows([scriptblock]$Action) {
    [AgsyncWindowWatch]::Start()
    try {
        & $Action | Out-Null
    } finally {
        $shown = [AgsyncWindowWatch]::Stop()
    }
    , $shown
}

function Test-WindowProbe {
    $ping = Join-Path $env:SystemRoot 'System32\PING.EXE'
    $cmd = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $shown = Watch-NewWindows { Start-Process -FilePath $cmd -ArgumentList '/c', "`"$ping`" -n 3 127.0.0.1 >nul" -Wait }
    @($shown).Count -gt 0
}
