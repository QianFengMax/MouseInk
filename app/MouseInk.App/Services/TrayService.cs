using System;
using System.Runtime.InteropServices;
using System.Text;

namespace MouseInk.App.Services;

/// <summary>系统托盘：纯 Win32 Shell_NotifyIcon 实现，避免第三方托盘库 API 版本耦合。</summary>
public sealed class TrayService : IDisposable
{
    private const uint WM_USER = 0x0400;
    private const int WM_RBUTTONUP = 0x0205;
    private const int WM_LBUTTONDBLCLK = 0x0203;
    private const int WM_COMMAND = 0x0111;
    private const uint NIF_MESSAGE = 0x01, NIF_ICON = 0x02, NIF_TIP = 0x04;
    private const uint NIM_ADD = 0x00, NIM_MODIFY = 0x01, NIM_DELETE = 0x02;
    private const uint IMAGE_ICON = 1, LR_LOADFROMFILE = 0x8;

    private IntPtr _hwnd;
    private IntPtr _icon;
    private readonly WndProcDelegate _wndProc;
    private const string ClassName = "MouseInkTrayClass";
    private const int ID_OPEN = 1001, ID_PAUSE = 1002, ID_RELOAD = 1003, ID_AUTOSTART = 1004, ID_EXIT = 1005;
    private bool _shown;

    [UnmanagedFunctionPointer(CallingConvention.Winapi)] private delegate IntPtr WndProcDelegate(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct NOTIFYICONDATA
    {
        public uint cbSize; public IntPtr hWnd; public uint uID; public uint uFlags; public uint uCallbackMessage;
        public IntPtr hIcon; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string szTip;
        public uint dwState, dwStateMask; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 256)] public string szInfo;
        public uint uVersion; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)] public string szInfoTitle; public uint dwInfoFlags;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern ushort RegisterClassW(ref WNDCLASSEX wc);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr CreateWindowExW(uint ex, string cls, string name, uint style, int x, int y, int w, int h, IntPtr parent, IntPtr menu, IntPtr inst, IntPtr param);
    [DllImport("user32.dll")] private static extern IntPtr DefWindowProcW(IntPtr hWnd, uint msg, IntPtr wp, IntPtr lp);
    [DllImport("user32.dll")] private static extern bool DestroyWindow(IntPtr hWnd);
    [DllImport("user32.dll")] private static extern IntPtr LoadImageW(IntPtr inst, string name, uint type, int cx, int cy, uint load);
    [DllImport("user32.dll")] private static extern bool DestroyIcon(IntPtr hIcon);
    [DllImport("user32.dll")] private static extern IntPtr CreatePopupMenu();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] private static extern bool AppendMenuW(IntPtr hMenu, uint flags, uint id, string text);
    [DllImport("user32.dll")] private static extern IntPtr TrackPopupMenu(IntPtr hMenu, uint flags, int x, int y, int reserved, IntPtr hwnd, IntPtr rect);
    [DllImport("user32.dll")] private static extern bool DestroyMenu(IntPtr hMenu);
    [DllImport("user32.dll")] private static extern bool GetCursorPos(out POINT pt);
    [DllImport("user32.dll")] private static extern int SetForegroundWindow(IntPtr hwnd);
    [DllImport("shell32.dll")] private static extern bool Shell_NotifyIconW(uint msg, ref NOTIFYICONDATA data);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] private static extern IntPtr GetModuleHandleW(string name);
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct WNDCLASSEX { public uint cbSize; public uint style; public WndProcDelegate lpfnWndProc; public int cbClsExtra, cbWndExtra; public IntPtr hInstance, hIcon, hCursor, hbrBackground; public string lpszMenuName, lpszClassName; public IntPtr hIconSm; }
    [StructLayout(LayoutKind.Sequential)] private struct POINT { public int X, Y; }

    public void Create()
    {
        _wndProc = WndProc;
        var wc = new WNDCLASSEX { cbSize = (uint)Marshal.SizeOf<WNDCLASSEX>(), lpfnWndProc = _wndProc, hInstance = GetModuleHandleW(null!), lpszClassName = ClassName };
        RegisterClassW(ref wc);
        _hwnd = CreateWindowExW(0, ClassName, "MouseInkTray", 0, 0, 0, 0, 0, IntPtr.Zero, IntPtr.Zero, GetModuleHandleW(null!), IntPtr.Zero);
        var iconPath = System.IO.Path.Combine(AppContext.BaseDirectory, "Assets", "AppIcon.ico");
        _icon = LoadImageW(IntPtr.Zero, iconPath, IMAGE_ICON, 0, 0, LR_LOADFROMFILE);
        UpdateIcon(true);
    }

    private void UpdateIcon(bool show)
    {
        _shown = show;
        var nid = new NOTIFYICONDATA {
            cbSize = (uint)Marshal.SizeOf<NOTIFYICONDATA>(), hWnd = _hwnd, uID = 1,
            uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP, uCallbackMessage = WM_USER,
            hIcon = _icon, szTip = "MouseInk - 鼠标手势增强", szInfo = "", szInfoTitle = ""
        };
        Shell_NotifyIconW(show ? NIM_ADD : NIM_DELETE, ref nid);
    }

    private IntPtr WndProc(IntPtr hWnd, uint msg, IntPtr wp, IntPtr lp)
    {
        if (msg == WM_USER)
        {
            switch ((int)lp & 0xFFFF)
            {
                case WM_RBUTTONUP: ShowMenu(); break;
                case WM_LBUTTONDBLCLK: App.MainWindow?.DispatcherQueue.TryEnqueue(() => App.OpenSettings()); break;
            }
            return IntPtr.Zero;
        }
        if (msg == WM_COMMAND)
        {
            switch ((int)wp & 0xFFFF)
            {
                case ID_OPEN: App.MainWindow?.DispatcherQueue.TryEnqueue(() => App.OpenSettings()); break;
                case ID_PAUSE: Native.CoreApi.SetPause(!Native.CoreApi.IsPaused); break;
                case ID_RELOAD: App.Config.Load(); break;
                case ID_AUTOSTART: ToggleAutostart(); break;
                case ID_EXIT: Environment.Exit(0); break;
            }
            return IntPtr.Zero;
        }
        return DefWindowProcW(hWnd, msg, wp, lp);
    }

    private void ShowMenu()
    {
        var menu = CreatePopupMenu();
        AppendMenuW(menu, 0, ID_OPEN, "设置(&S)...");
        AppendMenuW(menu, 0, ID_PAUSE, "暂停/恢复(&P)");
        AppendMenuW(menu, 0, ID_RELOAD, "重新加载(&R)");
        AppendMenuW(menu, 0, ID_AUTOSTART, "开机启动(&A)");
        AppendMenuW(menu, 0, ID_EXIT, "退出(&X)");
        GetCursorPos(out var pt);
        SetForegroundWindow(_hwnd);
        TrackPopupMenu(menu, 0, pt.X, pt.Y, 0, _hwnd, IntPtr.Zero);
        DestroyMenu(menu);
    }

    private static void ToggleAutostart()
    {
        try
        {
            using var key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run", true);
            if (key is null) return;
            var exe = Environment.ProcessPath ?? "";
            if (key.GetValue("MouseInk") is null) key.SetValue("MouseInk", $"\"{exe}\"");
            else key.DeleteValue("MouseInk", false);
        }
        catch { }
    }

    public void ToggleIcon() => UpdateIcon(!_shown);

    public void ShowNotice(string title, string message)
    {
        var nid = new NOTIFYICONDATA {
            cbSize = (uint)Marshal.SizeOf<NOTIFYICONDATA>(), hWnd = _hwnd, uID = 1,
            uFlags = 0x10, szInfo = message, szInfoTitle = title, dwInfoFlags = 0
        };
        Shell_NotifyIconW(NIM_MODIFY, ref nid);
    }

    public void Dispose()
    {
        UpdateIcon(false);
        if (_icon != IntPtr.Zero) DestroyIcon(_icon);
        if (_hwnd != IntPtr.Zero) DestroyWindow(_hwnd);
    }
}
