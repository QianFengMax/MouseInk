using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using MouseInk.App.Native;
using System;

namespace MouseInk.App;

public sealed partial class MainWindow : Window
{
    public MainWindow()
    {
        InitializeComponent();
        VersionText.Text = "MouseInk · 核心 " + CoreApi.Version;
        AppWindow.Resize(new Windows.Graphics.SizeInt32(900, 600));
    }

    public void BringToFront()
    {
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(this);
        NativeMethods.SetForegroundWindow(hwnd);
    }
}

internal static class NativeMethods
{
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    internal static extern bool SetForegroundWindow(IntPtr hWnd);
}
